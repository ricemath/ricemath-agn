//! The NEON kernels: two elements of `f64` in one register. NEON is part of each ARM64 processor, so no
//! run-time check is needed. Multiply and add are separate intrinsics: never a fused multiply-add.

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
use core::arch::aarch64::{
    vaddq_f64, vcgeq_f64, vdivq_f64, vdupq_n_f64, vgetq_lane_u64, vld1q_f64, vmulq_f64, vorrq_u64,
    vst1q_f64,
};
use core::ops::Range;

/// The proof that the NEON kernels may run now: only [`neon`] makes one.
#[derive(Clone, Copy)]
pub(crate) struct Neon(());

/// `Some` when the build may use the NEON kernels now: the test hook does not force the scalar kernel.
pub(crate) fn neon() -> Option<Neon> {
    if crate::batch::scalar_forced() {
        None
    } else {
        Some(Neon(()))
    }
}

/// Runs `step` on each group of two elements (the last group can be shorter) and keeps the first error.
fn each_group(n: usize, mut step: impl FnMut(Range<usize>) -> FirstError) -> FirstError {
    let mut first = None;
    let mut start = 0;
    while start < n {
        let end = (start + 2).min(n);
        let failed = step(start..end);
        if first.is_none() {
            first = failed.map(|(i, error)| (start + i, error));
        }
        start = end;
    }
    first
}

/// The two elements as an array, when the range is a whole group and each element is finite and above
/// `lowest` (an ordinary case of the plain function).
fn group(values: &[f64], range: &Range<usize>, positive: bool) -> Option<[f64; 2]> {
    let pair: [f64; 2] = values[range.clone()].try_into().ok()?;
    let good = |x: f64| x.is_finite() && (!positive || x > 0.0);
    pair.iter().all(|&x| good(x)).then_some(pair)
}

/// Loads two groups, applies `op` per lane, stores. `op` is one of the operations below.
unsafe fn product_group(factor: f64, luminosity: &[f64; 2], out: &mut [f64; 2]) {
    // SAFETY: the pointers come from arrays of two `f64`, which is what the load and the store use; they
    // have no alignment need. The caller proved the build may use NEON with `Neon`.
    unsafe {
        let l = vld1q_f64(luminosity.as_ptr());
        vst1q_f64(out.as_mut_ptr(), vmulq_f64(vdupq_n_f64(factor), l));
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

unsafe fn ratio_group(k: &Ratio, luminosity: &[f64; 2], mass: &[f64; 2], out: &mut [f64; 2]) {
    // SAFETY: as in `product_group`: unaligned loads and a store of two `f64` from arrays of two.
    unsafe {
        let l = vld1q_f64(luminosity.as_ptr());
        let m = vld1q_f64(mass.as_ptr());
        // ERG_PER_JOULE * PI4 * gm * m * mp * c * mu / sigma_T, from left to right, as the plain function.
        let mut a = vmulq_f64(vdupq_n_f64(k.head), m);
        a = vmulq_f64(a, vdupq_n_f64(k.proton_mass));
        a = vmulq_f64(a, vdupq_n_f64(k.speed_of_light));
        a = vmulq_f64(a, vdupq_n_f64(k.mu_e));
        a = vdivq_f64(a, vdupq_n_f64(k.thomson));
        vst1q_f64(out.as_mut_ptr(), vdivq_f64(l, a));
    }
}

/// The bit mask of a comparison: bit i is set when lane i is true.
fn mask(compare: core::arch::aarch64::uint64x2_t) -> u32 {
    // SAFETY: the lane numbers 0 and 1 are in range for a vector of two lanes.
    unsafe {
        u32::from(vgetq_lane_u64::<0>(compare) & 1 == 1)
            | u32::from(vgetq_lane_u64::<1>(compare) & 1 == 1) << 1
    }
}

/// `x >= -b || y >= a / (x + b) + c` for two points: a bit mask, bit i for lane i.
unsafe fn above_hyperbola(h: &DemarcationHyperbola, x: &[f64; 2], y: &[f64; 2]) -> u32 {
    let (num, pole_shift, offset) = (h.a.value(), h.b.value(), h.c.value());
    // SAFETY: unaligned loads from arrays of two `f64`; the caller proved the build may use NEON with `Neon`.
    unsafe {
        let (x, y) = (vld1q_f64(x.as_ptr()), vld1q_f64(y.as_ptr()));
        let right_of_pole = vcgeq_f64(x, vdupq_n_f64(-pole_shift));
        let curve = vaddq_f64(
            vdivq_f64(vdupq_n_f64(num), vaddq_f64(x, vdupq_n_f64(pole_shift))),
            vdupq_n_f64(offset),
        );
        let above = vcgeq_f64(y, curve);
        mask(vorrq_u64(right_of_pole, above))
    }
}

/// `y >= slope * x + intercept` for two points: a bit mask, bit i for lane i.
unsafe fn above_line(l: &DemarcationLine, x: &[f64; 2], y: &[f64; 2]) -> u32 {
    // SAFETY: unaligned loads from arrays of two `f64`; the caller proved the build may use NEON with `Neon`.
    unsafe {
        let (x, y) = (vld1q_f64(x.as_ptr()), vld1q_f64(y.as_ptr()));
        let line = vaddq_f64(
            vmulq_f64(vdupq_n_f64(l.slope.value()), x),
            vdupq_n_f64(l.intercept.value()),
        );
        mask(vcgeq_f64(y, line))
    }
}

pub(crate) fn eddington_ratio_chunk(
    _proof: Neon,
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
            let mut v = [0.0; 2];
            // SAFETY: `_proof` exists only when NEON is part of ARM64.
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
    _proof: Neon,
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
            let mut v = [0.0; 2];
            // SAFETY: `_proof` exists only when NEON is part of ARM64.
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

/// Two points on a diagram with one maximum starburst curve and one line (or with the three curves of
/// [N II]): `classify(lane, bits)` gives the class from the bit masks.
fn class_groups(
    settings_ok: bool,
    xs: &[f64],
    ys: &[f64],
    out: &mut [Option<EmissionLineClass>],
    classify: impl Fn(&[f64; 2], &[f64; 2]) -> [EmissionLineClass; 2],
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
fn pick(i: usize, below_first: u32, below_second: Option<u32>, line: u32) -> EmissionLineClass {
    let bit = |mask: u32| mask >> i & 1 == 1;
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
    _proof: Neon,
    settings: &Settings,
    log_nii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    let settings_ok = nii_class_with(settings, 0.0, 0.0).is_ok();
    let classify = |x: &[f64; 2], y: &[f64; 2]| {
        // SAFETY: `_proof` exists only when NEON is part of ARM64.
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
    let classify = |x: &[f64; 2], y: &[f64; 2]| {
        // SAFETY: the caller of this function holds an `Neon` proof.
        let (first, line) =
            unsafe { (above_hyperbola(curves.0, x, y), above_line(curves.1, x, y)) };
        core::array::from_fn(|i| pick(i, first, None, line))
    };
    class_groups(settings_ok, values.0, values.1, out, classify, scalar)
}

pub(crate) fn sii_class_chunk(
    _proof: Neon,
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
    _proof: Neon,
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
