//! The exports with uncertainty: the table against the public functions of the crate, each warning, each
//! error status, the correlation matrix, and an exact input.
#![expect(
    clippy::unwrap_used,
    clippy::undocumented_unsafe_blocks,
    clippy::float_cmp_const,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]
#![expect(
    clippy::many_single_char_names,
    unsafe_code,
    clippy::borrow_as_ptr,
    reason = "numeric code: the form of the formula"
)]
mod common;
use core::ptr;
use std::collections::BTreeSet;
use std::fs;

use common::*;
use ricemath_agn::{
    Measured, Settings, Unavailable, UncertainError, diagnostics, eddington, virial,
};
use ricemath_agn_capi::calls::rm_agn_eddington_luminosity_erg_s_with;
use ricemath_agn_capi::calls_u::*;
use ricemath_agn_capi::status::*;
use ricemath_agn_capi::types::*;

/// Public functions of the crate that this version does not export: they return a struct of results.
const OPEN: [&str; 3] = [
    "profile_velocities_u",
    "gaussian_sum_velocities_u",
    "double_power_law_mag_parameters_u",
];

/// The names of the public functions of `src/` that end in a form suffix.
fn crate_functions() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in fs::read_dir(format!("{}/../src", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        for line in fs::read_to_string(&p).unwrap().lines() {
            let Some(t) = line.trim_start().strip_prefix("pub fn ") else {
                continue;
            };
            let end = t
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(t.len());
            let n = &t[..end];
            if ["_u", "_propagate", "_budget"]
                .iter()
                .any(|s| n.ends_with(s))
            {
                out.insert(n.to_string());
            }
        }
    }
    out
}

#[test]
fn exports_equal_the_public_uncertain_functions_of_the_crate() {
    let crate_fns: BTreeSet<String> = crate_functions()
        .into_iter()
        .filter(|n| !OPEN.contains(&n.as_str()))
        .collect();
    let text =
        fs::read_to_string(format!("{}/src/calls_u.rs", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("export_")).collect();
    let exported: BTreeSet<String> = lines
        .iter()
        .filter_map(|l| {
            l.split("rm_agn_")
                .nth(1)?
                .split('(')
                .next()
                .map(str::to_string)
        })
        .collect();
    assert_eq!(exported.len(), lines.len(), "no name twice");
    let missing: Vec<_> = crate_fns.difference(&exported).collect();
    assert!(
        missing.is_empty(),
        "a public function with no export: {missing:?}"
    );
    let extra: Vec<_> = exported.difference(&crate_fns).collect();
    assert!(
        extra.is_empty(),
        "an export with no public function: {extra:?}"
    );
    assert!(exported.len() >= 100);
}

fn ed_u(mass: f64, sd: f64) -> (i32, rm_agn_uncertain, rm_agn_detail) {
    let s = Settings::DEFAULT;
    run_u(|o, d| unsafe { rm_agn_eddington_luminosity_erg_s_u(sp(&s), meas(mass, sd), o, d) })
}

#[test]
fn near_limit_warning_is_a_field_and_not_an_error() {
    let (st, o, d) = ed_u(1.0, 0.6);
    assert_eq!(st, RM_AGN_OK);
    assert_eq!(o.warning_kind, RM_AGN_WARNING_NEAR_LIMIT);
    let t =
        unsafe { core::slice::from_raw_parts(o.warning_input.cast::<u8>(), o.warning_input_len) };
    assert_eq!(t, b"mass_msun");
    assert_eq!(d.kind, -1, "no detail written on success");
    let s = Settings::DEFAULT;
    let rust =
        eddington::eddington_luminosity_erg_s_u(&s, Measured::new(1.0, 0.6).unwrap()).unwrap();
    assert_eq!(
        (o.value.to_bits(), o.std_dev.to_bits()),
        (rust.value.to_bits(), rust.std_dev.to_bits())
    );
    let (st, o, _) = ed_u(1.0, 0.0);
    assert_eq!((st, o.warning_kind), (RM_AGN_OK, RM_AGN_WARNING_NONE));
}

#[test]
fn outside_calibration_warning_is_a_field() {
    let s = Settings::DEFAULT;
    let (st, o, d) = run_u(|o, d| unsafe {
        rm_agn_electron_temperature_oiii_k_u(sp(&s), meas(10.0, 0.0), o, d)
    });
    assert_eq!(
        (st, o.warning_kind),
        (RM_AGN_OK, RM_AGN_WARNING_OUTSIDE_CALIBRATION)
    );
    let r = diagnostics::electron_temperature_oiii_k_u(&s, Measured::exact(10.0));
    assert!(cmp_u(r, st, &o, &d, "oiii"));
}

#[test]
fn exact_input_gives_the_value_of_the_plain_call() {
    let s = Settings::DEFAULT;
    let (st, o, _) = ed_u(1.0e8, 0.0);
    let (pst, v) =
        run_f(|v, d| unsafe { rm_agn_eddington_luminosity_erg_s_with(sp(&s), 1.0e8, v, d) });
    assert_eq!((st, pst), (RM_AGN_OK, RM_AGN_OK));
    assert_eq!(o.value.to_bits(), v.to_bits());
}

#[test]
fn bad_inputs_give_their_own_status_and_leave_the_output() {
    let (st, o, d) = ed_u(1.0e8, -1.0);
    assert_eq!((st, d.kind), (RM_AGN_BAD_STD_DEV, RM_AGN_BAD_STD_DEV));
    let t = unsafe { core::slice::from_raw_parts(d.argument.cast::<u8>(), d.argument_len) };
    assert_eq!(t, b"mass_msun");
    assert_eq!(o.value, SENTINEL);
    let (st, ..) = ed_u(-5.0, 0.0);
    assert_eq!(st, RM_AGN_OUT_OF_RANGE);
    let (st, ..) = run_u(|o, d| unsafe {
        rm_agn_eddington_luminosity_erg_s_u(ptr::null(), meas(1.0, 0.0), o, d)
    });
    assert_eq!(st, RM_AGN_NULL_POINTER);
    let s = Settings::DEFAULT;
    let mut d = rm_agn_detail::new(-1);
    let st = unsafe {
        rm_agn_eddington_luminosity_erg_s_u(sp(&s), meas(1.0, 0.0), ptr::null_mut(), &mut d)
    };
    assert_eq!(st, RM_AGN_NULL_POINTER);
}

#[test]
fn unavailable_status_carries_the_reason() {
    let e = UncertainError::Unavailable(Unavailable { reason: "seam" });
    let f = failure_of_uncertain(&e);
    assert_eq!(
        (f.status, f.detail.kind),
        (RM_AGN_UNAVAILABLE, RM_AGN_UNAVAILABLE)
    );
    let t =
        unsafe { core::slice::from_raw_parts(f.detail.reason.cast::<u8>(), f.detail.reason_len) };
    assert_eq!(t, b"seam");
}

#[test]
fn correlation_matrix_goes_row_by_row_and_a_bad_one_is_refused() {
    let s = Settings::DEFAULT;
    let v = [1.0e45, 1.0e8];
    let u = [1.0e44, 1.0e7];
    let good = [1.0, 0.5, 0.5, 1.0];
    let (st, o, g, d) = run_p::<2>(|o, g, d| unsafe {
        rm_agn_eddington_ratio_propagate(sp(&s), v.as_ptr(), u.as_ptr(), good.as_ptr(), o, g, d)
    });
    let m = [[1.0, 0.5], [0.5, 1.0]];
    let r = eddington::eddington_ratio_propagate(&s, &v, &u, Some(&m));
    assert!(cmp_p(r, st, &o, &g, &d, "correlated"));
    let bad = [1.0, 2.0, 2.0, 1.0];
    let (st, _, g, d) = run_p::<2>(|o, g, d| unsafe {
        rm_agn_eddington_ratio_propagate(sp(&s), v.as_ptr(), u.as_ptr(), bad.as_ptr(), o, g, d)
    });
    assert_eq!(
        (st, d.kind),
        (RM_AGN_BAD_CORRELATION, RM_AGN_BAD_CORRELATION)
    );
    assert!(g.iter().all(|x| *x == SENTINEL));
    let (st, ..) = run_p::<2>(|o, g, d| unsafe {
        rm_agn_eddington_ratio_propagate(sp(&s), ptr::null(), u.as_ptr(), ptr::null(), o, g, d)
    });
    assert_eq!(st, RM_AGN_NULL_POINTER);
}

#[test]
fn budget_has_the_parts_of_the_rust_call() {
    let s = Settings::DEFAULT;
    let (st, o, d) = run_b(|o, d| unsafe {
        rm_agn_hbeta_log_radius_light_days_budget(sp(&s), meas(1.0e44, 1.0e43), o, d)
    });
    let r = virial::hbeta_log_radius_light_days_budget(&s, Measured::new(1.0e44, 1.0e43).unwrap());
    assert!(cmp_b(r, st, &o, &d, "hbeta budget"));
}
