//! The AVX2 kernels: four elements of `f64` in one register. The processor is checked at run time.

#![expect(
    clippy::indexing_slicing,
    clippy::multiple_unsafe_ops_per_block,
    reason = "SIMD kernels: lane loads and stores of one register form one step, indexes are in range by the chunk length"
)]

use crate::batch::kernel::{self, FirstError};
use crate::bolometric::{ContinuumBand, bolometric_luminosity_continuum_erg_s_with};
use crate::calibration_diagnostics::{DemarcationHyperbola, DemarcationLine};
use crate::diagnostics::{EmissionLineClass, nii_class_with, oi_class_with, sii_class_with};
use crate::eddington::{ERG_PER_JOULE, PI4, eddington_ratio_with};
use crate::settings::Settings;
use core::arch::x86_64::{
    _CMP_GE_OQ, _mm256_add_pd, _mm256_cmp_pd, _mm256_div_pd, _mm256_loadu_pd, _mm256_movemask_pd,
    _mm256_mul_pd, _mm256_or_pd, _mm256_set1_pd, _mm256_storeu_pd,
};
use core::ops::Range;

/// The proof that the processor has AVX2: only [`avx2`] makes one.
#[derive(Clone, Copy)]
pub(crate) struct Avx2(());

/// `Some` when the build may use the AVX2 kernels now: the processor has AVX2 and the test hook does not
/// force the scalar kernel.
pub(crate) fn avx2() -> Option<Avx2> {
    if crate::batch::scalar_forced() || !std::is_x86_feature_detected!("avx2") {
        None
    } else {
        Some(Avx2(()))
    }
}

/// Runs `step` on each group of four elements (the last group can be shorter) and keeps the first error.
fn each_group(n: usize, mut step: impl FnMut(Range<usize>) -> FirstError) -> FirstError {
    let mut first = None;
    let mut start = 0;
    while start < n {
        let end = (start + 4).min(n);
        let failed = step(start..end);
        if first.is_none() {
            first = failed.map(|(i, error)| (start + i, error));
        }
        start = end;
    }
    first
}

/// The four elements as an array, when the range is a whole group and each element is finite and above
/// `lowest` (an ordinary case of the plain function).
fn group(values: &[f64], range: &Range<usize>, positive: bool) -> Option<[f64; 4]> {
    let four: [f64; 4] = values[range.clone()].try_into().ok()?;
    let good = |x: f64| x.is_finite() && (!positive || x > 0.0);
    four.iter().all(|&x| good(x)).then_some(four)
}

/// Loads two groups, applies `op` per lane, stores. `op` is one of the operations below.
#[target_feature(enable = "avx2")]
unsafe fn product_group(factor: f64, luminosity: &[f64; 4], out: &mut [f64; 4]) {
    // SAFETY: the pointers come from arrays of four `f64`, which is what the load and the store use; they
    // have no alignment need. The caller proved AVX2 with `Avx2`.
    unsafe {
        let l = _mm256_loadu_pd(luminosity.as_ptr());
        _mm256_storeu_pd(out.as_mut_ptr(), _mm256_mul_pd(_mm256_set1_pd(factor), l));
    }
}

/// The factors of `eddington_luminosity_erg_s_with` before the mass, in the order of the plain function.
struct Ratio {
    head: f64,
    proton_mass: f64,
    speed_of_light: f64,
    mu_e: f64,
    thomson: f64,
}

#[target_feature(enable = "avx2")]
unsafe fn ratio_group(k: &Ratio, luminosity: &[f64; 4], mass: &[f64; 4], out: &mut [f64; 4]) {
    // SAFETY: as in `product_group`: unaligned loads and a store of four `f64` from arrays of four.
    unsafe {
        let l = _mm256_loadu_pd(luminosity.as_ptr());
        let m = _mm256_loadu_pd(mass.as_ptr());
        // ERG_PER_JOULE * PI4 * gm * m * mp * c * mu / sigma_T, from left to right, as the plain function.
        let mut a = _mm256_mul_pd(_mm256_set1_pd(k.head), m);
        a = _mm256_mul_pd(a, _mm256_set1_pd(k.proton_mass));
        a = _mm256_mul_pd(a, _mm256_set1_pd(k.speed_of_light));
        a = _mm256_mul_pd(a, _mm256_set1_pd(k.mu_e));
        a = _mm256_div_pd(a, _mm256_set1_pd(k.thomson));
        _mm256_storeu_pd(out.as_mut_ptr(), _mm256_div_pd(l, a));
    }
}

/// `x >= -b || y >= a / (x + b) + c` for four points: a bit mask, bit i for lane i.
#[target_feature(enable = "avx2")]
unsafe fn above_hyperbola(h: &DemarcationHyperbola, x: &[f64; 4], y: &[f64; 4]) -> i32 {
    let (num, pole_shift, offset) = (h.a.value(), h.b.value(), h.c.value());
    // SAFETY: unaligned loads from arrays of four `f64`; the caller proved AVX2 with `Avx2`.
    unsafe {
        let (x, y) = (_mm256_loadu_pd(x.as_ptr()), _mm256_loadu_pd(y.as_ptr()));
        let right_of_pole = _mm256_cmp_pd::<_CMP_GE_OQ>(x, _mm256_set1_pd(-pole_shift));
        let curve = _mm256_add_pd(
            _mm256_div_pd(
                _mm256_set1_pd(num),
                _mm256_add_pd(x, _mm256_set1_pd(pole_shift)),
            ),
            _mm256_set1_pd(offset),
        );
        let above = _mm256_cmp_pd::<_CMP_GE_OQ>(y, curve);
        _mm256_movemask_pd(_mm256_or_pd(right_of_pole, above))
    }
}

/// `y >= slope * x + intercept` for four points: a bit mask, bit i for lane i.
#[target_feature(enable = "avx2")]
unsafe fn above_line(l: &DemarcationLine, x: &[f64; 4], y: &[f64; 4]) -> i32 {
    // SAFETY: unaligned loads from arrays of four `f64`; the caller proved AVX2 with `Avx2`.
    unsafe {
        let (x, y) = (_mm256_loadu_pd(x.as_ptr()), _mm256_loadu_pd(y.as_ptr()));
        let line = _mm256_add_pd(
            _mm256_mul_pd(_mm256_set1_pd(l.slope.value()), x),
            _mm256_set1_pd(l.intercept.value()),
        );
        _mm256_movemask_pd(_mm256_cmp_pd::<_CMP_GE_OQ>(y, line))
    }
}

pub(crate) fn eddington_ratio_chunk(
    _proof: Avx2,
    settings: &Settings,
    luminosity_bol_erg_s: &[f64],
    mass_msun: &[f64],
    out: &mut [f64],
) -> FirstError {
    // A bad setting is the error of each element: the scalar kernel gives it.
    let settings_ok = eddington_ratio_with(settings, 1.0e45, 1.0e8).is_ok();
    let c = &settings.constants;
    let k = Ratio {
        head: ERG_PER_JOULE * PI4 * c.solar_mass_parameter.value(),
        proton_mass: c.proton_mass.value(),
        speed_of_light: c.speed_of_light.value(),
        mu_e: settings.electron_mean_molecular_weight.value(),
        thomson: c.thomson_cross_section.value(),
    };
    each_group(out.len(), |r| {
        let fast = settings_ok
            .then(|| group(luminosity_bol_erg_s, &r, true).zip(group(mass_msun, &r, true)))
            .flatten();
        if let Some((l, m)) = fast {
            let mut v = [0.0; 4];
            // SAFETY: `_proof` exists only when the processor has AVX2.
            unsafe { ratio_group(&k, &l, &m, &mut v) };
            if v.iter().all(|x| x.is_finite()) {
                out[r].copy_from_slice(&v);
                return None;
            }
        }
        kernel::eddington_ratio_scalar(
            settings,
            &luminosity_bol_erg_s[r.clone()],
            &mass_msun[r.clone()],
            &mut out[r],
        )
    })
}

pub(crate) fn bolometric_luminosity_continuum_erg_s_chunk(
    _proof: Avx2,
    settings: &Settings,
    band: ContinuumBand,
    luminosity_erg_s: &[f64],
    out: &mut [f64],
) -> FirstError {
    let settings_ok = bolometric_luminosity_continuum_erg_s_with(settings, band, 1.0).is_ok();
    let corrections = &settings.continuum_corrections;
    let factor = match band {
        ContinuumBand::Angstrom5100 => corrections.factor_5100,
        ContinuumBand::Angstrom3000 => corrections.factor_3000,
        ContinuumBand::Angstrom1350 => corrections.factor_1350,
    }
    .value();
    each_group(out.len(), |r| {
        let fast = settings_ok
            .then(|| group(luminosity_erg_s, &r, true))
            .flatten();
        if let Some(l) = fast {
            let mut v = [0.0; 4];
            // SAFETY: `_proof` exists only when the processor has AVX2.
            unsafe { product_group(factor, &l, &mut v) };
            if v.iter().all(|x| x.is_finite()) {
                out[r].copy_from_slice(&v);
                return None;
            }
        }
        kernel::bolometric_luminosity_continuum_erg_s_scalar(
            settings,
            band,
            &luminosity_erg_s[r.clone()],
            &mut out[r],
        )
    })
}

/// Four points on a diagram with one maximum starburst curve and one line (or with the three curves of
/// [N II]): `classify(lane, bits)` gives the class from the bit masks.
fn class_groups(
    settings_ok: bool,
    xs: &[f64],
    ys: &[f64],
    out: &mut [Option<EmissionLineClass>],
    classify: impl Fn(&[f64; 4], &[f64; 4]) -> [EmissionLineClass; 4],
    scalar: impl Fn(Range<usize>, &mut [Option<EmissionLineClass>]) -> FirstError,
) -> FirstError {
    each_group(out.len(), |r| {
        let fast = settings_ok
            .then(|| group(xs, &r, false).zip(group(ys, &r, false)))
            .flatten();
        if let Some((x, y)) = fast {
            for (slot, class) in out[r.clone()].iter_mut().zip(classify(&x, &y)) {
                *slot = Some(class);
            }
            return None;
        }
        scalar(r.clone(), &mut out[r])
    })
}

/// The class of lane `i` from the masks of the tests of the plain function.
fn pick(i: usize, below_first: i32, below_second: Option<i32>, line: i32) -> EmissionLineClass {
    let bit = |mask: i32| mask >> i & 1 == 1;
    if !bit(below_first) {
        EmissionLineClass::StarForming
    } else if below_second.is_some_and(|mask| !bit(mask)) {
        EmissionLineClass::Composite
    } else if bit(line) {
        EmissionLineClass::Seyfert
    } else {
        EmissionLineClass::Liner
    }
}

pub(crate) fn nii_class_chunk(
    _proof: Avx2,
    settings: &Settings,
    log_nii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    let settings_ok = nii_class_with(settings, 0.0, 0.0).is_ok();
    let classify = |x: &[f64; 4], y: &[f64; 4]| {
        // SAFETY: `_proof` exists only when the processor has AVX2.
        let (first, second, line) = unsafe {
            (
                above_hyperbola(&settings.nii_star_forming_limit, x, y),
                above_hyperbola(&settings.nii_maximum_starburst, x, y),
                above_line(&settings.nii_seyfert_liner, x, y),
            )
        };
        core::array::from_fn(|i| pick(i, first, Some(second), line))
    };
    class_groups(
        settings_ok,
        log_nii_ha,
        log_oiii_hb,
        out,
        classify,
        |r, o| kernel::nii_class_scalar(settings, &log_nii_ha[r.clone()], &log_oiii_hb[r], o),
    )
}

/// The classes of the two-branch diagrams ([S II] and [O I]).
fn two_branch_chunk(
    settings_ok: bool,
    curves: (&DemarcationHyperbola, &DemarcationLine),
    values: (&[f64], &[f64]),
    out: &mut [Option<EmissionLineClass>],
    scalar: impl Fn(Range<usize>, &mut [Option<EmissionLineClass>]) -> FirstError,
) -> FirstError {
    let classify = |x: &[f64; 4], y: &[f64; 4]| {
        // SAFETY: the caller of this function holds an `Avx2` proof.
        let (first, line) =
            unsafe { (above_hyperbola(curves.0, x, y), above_line(curves.1, x, y)) };
        core::array::from_fn(|i| pick(i, first, None, line))
    };
    class_groups(settings_ok, values.0, values.1, out, classify, scalar)
}

pub(crate) fn sii_class_chunk(
    _proof: Avx2,
    settings: &Settings,
    log_sii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    let curves = (&settings.sii_maximum_starburst, &settings.sii_seyfert_liner);
    two_branch_chunk(
        sii_class_with(settings, 0.0, 0.0).is_ok(),
        curves,
        (log_sii_ha, log_oiii_hb),
        out,
        |r, o| kernel::sii_class_scalar(settings, &log_sii_ha[r.clone()], &log_oiii_hb[r], o),
    )
}

pub(crate) fn oi_class_chunk(
    _proof: Avx2,
    settings: &Settings,
    log_oi_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    let curves = (&settings.oi_maximum_starburst, &settings.oi_seyfert_liner);
    two_branch_chunk(
        oi_class_with(settings, 0.0, 0.0).is_ok(),
        curves,
        (log_oi_ha, log_oiii_hb),
        out,
        |r, o| kernel::oi_class_scalar(settings, &log_oi_ha[r.clone()], &log_oiii_hb[r], o),
    )
}
