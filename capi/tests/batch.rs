//! The batch exports give the bits of the plain Rust calls for each element, a bad length or pointer gives
//! its status and leaves the outputs unchanged, a bad element gives NaN and the index of the first one, and
//! four threads with a settings block each give the result of one thread.
#![expect(
    unsafe_code,
    reason = "These tests exercise the C batch interface through raw pointers to caller-owned arrays."
)]

use core::ffi::c_void;
use core::ptr;

use ricemath_agn::bolometric::{self as bol, ContinuumBand};
use ricemath_agn::diagnostics as dg;
use ricemath_agn::virial::{self as vi, BroadLine};
use ricemath_agn::{Settings, VirialCalibration, eddington as ed, lf};
use ricemath_agn_capi::batch::*;
use ricemath_agn_capi::calls::{RM_AGN_BAND_3000, RM_AGN_LINE_MGII};
use ricemath_agn_capi::settings::{rm_agn_settings_apply_yaml, rm_agn_settings_default};
use ricemath_agn_capi::status::{
    RM_AGN_LENGTH, RM_AGN_NULL_POINTER, RM_AGN_OK, RM_AGN_OUT_OF_RANGE,
};
use ricemath_agn_capi::types::rm_agn_detail;

type Call = unsafe extern "C" fn(
    *const c_void,
    *const f64,
    *const f64,
    usize,
    *mut i32,
    *mut usize,
    *mut rm_agn_detail,
) -> i32;
type Plain = fn(&Settings, f64, f64) -> Result<dg::EmissionLineClass, ricemath_agn::Error>;

/// More than two passes of 64 elements.
const N: usize = 150;

fn ramp(from: f64, to: f64) -> Vec<f64> {
    (0..N)
        .scan(0.0, |index, _| {
            let denominator = (1..N).fold(0.0, |count, _| count + 1.0);
            let value = from + (to - from) * *index / denominator;
            *index += 1.0;
            Some(value)
        })
        .collect()
}

fn sp(s: &Settings) -> *const c_void {
    ptr::from_ref(s).cast()
}

fn same(c: &[f64], rust: impl Fn(usize) -> f64) {
    for (i, v) in c.iter().enumerate() {
        assert_eq!(v.to_bits(), rust(i).to_bits(), "element {i}");
    }
}

fn code(c: dg::EmissionLineClass) -> i32 {
    match c {
        dg::EmissionLineClass::StarForming => 0,
        dg::EmissionLineClass::Composite => 1,
        dg::EmissionLineClass::Seyfert => 2,
        dg::EmissionLineClass::Liner => 3,
        _ => 4,
    }
}

#[test]
fn batch_exports_give_the_bits_of_the_plain_calls() {
    let s = Settings::DEFAULT;
    let mut d = rm_agn_detail::new(-1);
    let (width, lum) = (ramp(2000.0, 6000.0), ramp(1.0e44, 1.0e46));
    let mass = ramp(1.0e7, 1.0e9);
    let mut o = vec![0.0; N];
    let p = o.as_mut_ptr();
    let nul = ptr::null_mut();

    let key = "vp06_hbeta_fwhm_l5100";
    let set = VirialCalibration::by_key(key).unwrap();
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_virial_log_mass_msun_batch(
            key.as_ptr().cast(),
            key.len(),
            width.as_ptr(),
            lum.as_ptr(),
            N,
            p,
            nul,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_OK);
    same(&o, |i| {
        vi::virial_log_mass_msun(&set, width[i], lum[i]).unwrap()
    });

    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_single_epoch_log_mass_msun_batch(
            sp(&s),
            RM_AGN_LINE_MGII,
            width.as_ptr(),
            lum.as_ptr(),
            N,
            p,
            nul,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_OK);
    same(&o, |i| {
        vi::single_epoch_log_mass_msun_with(&s, BroadLine::MgII, width[i], lum[i]).unwrap()
    });

    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_eddington_ratio_batch(sp(&s), lum.as_ptr(), mass.as_ptr(), N, p, nul, &raw mut d)
    };
    assert_eq!(st, RM_AGN_OK);
    same(&o, |i| {
        ed::eddington_ratio_with(&s, lum[i], mass[i]).unwrap()
    });

    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_bolometric_luminosity_continuum_erg_s_batch(
            sp(&s),
            RM_AGN_BAND_3000,
            lum.as_ptr(),
            N,
            p,
            nul,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_OK);
    same(&o, |i| {
        bol::bolometric_luminosity_continuum_erg_s_with(&s, ContinuumBand::Angstrom3000, lum[i])
            .unwrap()
    });
}

#[test]
fn class_batches_give_the_plain_classes() {
    let s = Settings::DEFAULT;
    let mut d = rm_agn_detail::new(-1);
    let nul = ptr::null_mut();
    let (x, y) = (ramp(-1.2, 0.4), ramp(-0.8, 1.0));
    let mut c = vec![0_i32; N];
    let diagrams: [(Call, Plain); 3] = [
        (rm_agn_nii_class_batch, dg::nii_class_with),
        (rm_agn_sii_class_batch, dg::sii_class_with),
        (rm_agn_oi_class_batch, dg::oi_class_with),
    ];
    for (call, plain) in diagrams {
        // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
        let st = unsafe {
            call(
                sp(&s),
                x.as_ptr(),
                y.as_ptr(),
                N,
                c.as_mut_ptr(),
                nul,
                &raw mut d,
            )
        };
        assert_eq!(st, RM_AGN_OK);
        for i in 0..N {
            assert_eq!(c[i], code(plain(&s, x[i], y[i]).unwrap()), "element {i}");
        }
    }
}

#[test]
fn luminosity_function_batches_give_the_bits_of_the_plain_calls() {
    let s = Settings::DEFAULT;
    let mut d = rm_agn_detail::new(-1);
    let mut o = vec![0.0; N];
    let p = o.as_mut_ptr();
    let nul = ptr::null_mut();
    let ll = ramp(43.0, 47.0);
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_double_power_law_per_dex_batch(
            ll.as_ptr(),
            44.5,
            1.0e-6,
            0.5,
            2.5,
            N,
            p,
            nul,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_OK);
    same(&o, |i| {
        lf::double_power_law_per_dex(ll[i], 44.5, 1.0e-6, 0.5, 2.5).unwrap()
    });

    let mag = ramp(-28.0, -22.0);
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_double_power_law_per_mag_batch(
            mag.as_ptr(),
            -26.0,
            2.0e-6,
            -1.5,
            -3.5,
            N,
            p,
            nul,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_OK);
    same(&o, |i| {
        lf::double_power_law_per_mag(mag[i], -26.0, 2.0e-6, -1.5, -3.5).unwrap()
    });

    let z = ramp(0.5, 3.0);
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_bolometric_lf_per_dex_mpc3_batch(
            sp(&s),
            ll.as_ptr(),
            z.as_ptr(),
            N,
            p,
            nul,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_OK);
    same(&o, |i| {
        lf::bolometric_lf_per_dex_mpc3_with(&s, ll[i], z[i]).unwrap()
    });
}

#[test]
fn a_bad_length_or_pointer_gives_a_status_and_leaves_the_outputs() {
    let s = Settings::DEFAULT;
    let mut d = rm_agn_detail::new(-1);
    let (lum, mass) = (ramp(1.0e44, 1.0e46), ramp(1.0e7, 1.0e9));
    let mut o = vec![12345.678; N];
    let nul = ptr::null_mut();
    // A length that no array can have.
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_eddington_ratio_batch(
            sp(&s),
            lum.as_ptr(),
            mass.as_ptr(),
            usize::MAX,
            o.as_mut_ptr(),
            nul,
            &raw mut d,
        )
    };
    assert_eq!((st, d.kind), (RM_AGN_LENGTH, RM_AGN_LENGTH));
    // A null input with a length above 0.
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_eddington_ratio_batch(
            sp(&s),
            lum.as_ptr(),
            ptr::null(),
            N,
            o.as_mut_ptr(),
            nul,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_NULL_POINTER);
    assert!(o.iter().all(|v| v.to_bits() == 12345.678_f64.to_bits()));
    // An empty call with null pointers is fine and writes nothing.
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_eddington_ratio_batch(
            ptr::null(),
            ptr::null(),
            ptr::null(),
            0,
            ptr::null_mut(),
            nul,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_OK);
}

#[test]
fn a_bad_element_gives_nan_and_the_index_of_the_first() {
    let s = Settings::DEFAULT;
    let mut d = rm_agn_detail::new(-1);
    let lum = ramp(1.0e44, 1.0e46);
    let mut mass = ramp(1.0e7, 1.0e9);
    mass[70] = -1.0;
    mass[100] = -1.0;
    let mut o = vec![0.0; N];
    let mut index = usize::MAX;
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_eddington_ratio_batch(
            sp(&s),
            lum.as_ptr(),
            mass.as_ptr(),
            N,
            o.as_mut_ptr(),
            &raw mut index,
            &raw mut d,
        )
    };
    assert_eq!((st, index), (RM_AGN_OUT_OF_RANGE, 70));
    assert!(o[70].is_nan() && o[100].is_nan());
    same(&o[..70], |i| {
        ed::eddington_ratio_with(&s, lum[i], mass[i]).unwrap()
    });
    // A class call: the element gets -1 and the first index is across the passes of 64.
    let (x, mut y) = (ramp(-1.2, 0.4), ramp(-0.8, 1.0));
    y[90] = f64::NAN;
    let mut c = vec![9_i32; N];
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_nii_class_batch(
            sp(&s),
            x.as_ptr(),
            y.as_ptr(),
            N,
            c.as_mut_ptr(),
            &raw mut index,
            &raw mut d,
        )
    };
    assert_eq!(
        (st, index, c[90]),
        (RM_AGN_OUT_OF_RANGE, 90, RM_AGN_CLASS_NONE)
    );
    assert!(c[..90].iter().all(|v| (0..5).contains(v)));
}

/// Eddington ratios of one thread with its own settings block (a speed of light of its own).
fn one_thread(speed: f64) -> Vec<f64> {
    let mut s = Settings::DEFAULT;
    let mut d = rm_agn_detail::new(-1);
    let block: *mut c_void = ptr::from_mut(&mut s).cast();
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    assert_eq!(
        // SAFETY: block is aligned live storage for Settings and d is a writable detail record.
        unsafe { rm_agn_settings_default(block, &raw mut d) },
        RM_AGN_OK
    );
    let yaml = format!("agn:\n  constants.speed_of_light: {speed}\n");
    let mut applied = 0;
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_settings_apply_yaml(
            block,
            yaml.as_ptr().cast(),
            yaml.len(),
            &raw mut applied,
            &raw mut d,
        )
    };
    assert_eq!((st, applied), (RM_AGN_OK, 1));
    let (lum, mass) = (ramp(1.0e44, 1.0e46), ramp(1.0e7, 1.0e9));
    let mut o = vec![0.0; N];
    // SAFETY: buffers and settings live through the call; null or oversized inputs must be rejected before access.
    let st = unsafe {
        rm_agn_eddington_ratio_batch(
            block,
            lum.as_ptr(),
            mass.as_ptr(),
            N,
            o.as_mut_ptr(),
            ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_AGN_OK);
    o
}

#[test]
fn four_threads_with_their_own_settings_give_the_single_thread_result() {
    let speeds = [2.9e8, 2.95e8, 3.0e8, 3.05e8];
    let single: Vec<Vec<f64>> = speeds.iter().map(|v| one_thread(*v)).collect();
    let threaded: Vec<Vec<f64>> = std::thread::scope(|scope| {
        let handles: Vec<_> = speeds
            .iter()
            .map(|v| scope.spawn(|| one_thread(*v)))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (a, b) in single.iter().zip(&threaded) {
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b) {
            assert_eq!(x.to_bits(), y.to_bits());
        }
    }
    assert_ne!(
        single[0][0].to_bits(),
        single[3][0].to_bits(),
        "the settings differ"
    );
}
