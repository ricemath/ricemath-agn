//! Helpers of the tests of the calls with uncertainty: reference rows, the C calls and the comparison with
//! the Rust results (bits of the values, the standard deviations, the gradients and the warnings).
#![expect(
    clippy::unwrap_used,
    reason = "Reference-data helpers must fail the test immediately when a fixture or calibration key cannot be read."
)]
#![expect(
    dead_code,
    reason = "This shared module is compiled separately by test binaries that use different subsets of its helpers."
)]
#![expect(
    unsafe_code,
    reason = "Testing C warning text requires reading the returned raw pointer for its documented length."
)]

use core::ffi::c_void;
use core::ptr;
use std::fs;

use ricemath_agn::diagnostics::Demarcation;
use ricemath_agn::settings::{DemarcationHyperbola, DemarcationLine};
use ricemath_agn::{
    Budget, Measured, Propagated, Settings, Uncertain, UncertainError, WarningKind,
};
use ricemath_agn_capi::status::{RM_AGN_OK, RM_AGN_UNAVAILABLE};
use ricemath_agn_capi::types::{
    RM_AGN_WARNING_NEAR_LIMIT, RM_AGN_WARNING_NONE, RM_AGN_WARNING_OUTSIDE_CALIBRATION,
    rm_agn_budget, rm_agn_detail, rm_agn_measured, rm_agn_uncertain,
};

pub(super) const SENTINEL: f64 = 12345.678;

pub(super) fn sp(s: &Settings) -> *const c_void {
    ptr::from_ref(s).cast()
}

pub(super) fn nums(t: &str) -> Vec<f64> {
    t.split(';').map(|v| v.parse().unwrap()).collect()
}

pub(super) fn meas(value: f64, std_dev: f64) -> rm_agn_measured {
    rm_agn_measured { value, std_dev }
}

pub(super) fn curve(key: &str) -> Demarcation {
    DemarcationHyperbola::by_key(key).map_or_else(
        || Demarcation::Line(DemarcationLine::by_key(key).unwrap()),
        Demarcation::Hyperbola,
    )
}

/// The rows of the reference files for one function: `[function, key, inputs]`. A function with no row
/// there (the outflow scalars are named by case) gets fixed inputs of the right size on first use.
pub(super) fn rows_of(function: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let dir = format!("{}/../tests/data", env!("CARGO_MANIFEST_DIR"));
    for file in [
        "bolometric",
        "diagnostics",
        "eddington",
        "lf",
        "scaling",
        "thin_disc",
        "thin_disc_dimensionless",
        "virial",
        "xray_radio",
    ] {
        let text = fs::read_to_string(format!("{dir}/{file}.tsv")).unwrap();
        for l in text.lines().skip(1) {
            let c: Vec<&str> = l.split('\t').collect();
            let joined = if let [_, first, second, third, ..] = c.as_slice() {
                format!("{first};{second};{third}")
            } else {
                String::new()
            };
            let column = |index| *c.get(index).unwrap();
            let row = match file {
                "eddington" => vec![column(1), column(2), column(3)],
                "lf" => vec![column(0), "-", column(1)],
                "thin_disc" if function == "accretion_rate_thin_disc_msun_yr" => {
                    vec![function, "-", joined.as_str()]
                }
                "thin_disc_dimensionless"
                    if function == "dimensionless_accretion_rate_thin_disc" =>
                {
                    vec![function, "-", joined.as_str()]
                }
                "thin_disc" | "thin_disc_dimensionless" => continue,
                _ => vec![column(0), column(1), column(2)],
            };
            if row.first() == Some(&function) {
                rows.push(row.into_iter().map(str::to_string).collect());
            }
        }
    }
    if rows.is_empty() {
        for v in ["0.5", "2.0", "20.0", "400.0", "1e9"] {
            let a = (0..8).map(|_| v).collect::<Vec<_>>().join(";");
            rows.push(vec![function.to_string(), "-".into(), a]);
        }
    }
    rows
}

pub(super) fn run_f(f: impl FnOnce(*mut f64, *mut rm_agn_detail) -> i32) -> (i32, f64) {
    let mut o = SENTINEL;
    let mut d = rm_agn_detail::new(-1);
    let st = f(&raw mut o, &raw mut d);
    if st != RM_AGN_OK {
        assert_eq!(
            o.to_bits(),
            SENTINEL.to_bits(),
            "an error leaves the output unchanged"
        );
    }
    (st, o)
}

pub(super) fn run_u(
    f: impl FnOnce(*mut rm_agn_uncertain, *mut rm_agn_detail) -> i32,
) -> (i32, rm_agn_uncertain, rm_agn_detail) {
    let mut o = Uncertain {
        value: SENTINEL,
        std_dev: SENTINEL,
        warning: None,
    }
    .into();
    let mut d = rm_agn_detail::new(-1);
    let st = f(&raw mut o, &raw mut d);
    (st, o, d)
}

pub(super) fn run_b(
    f: impl FnOnce(*mut rm_agn_budget, *mut rm_agn_detail) -> i32,
) -> (i32, rm_agn_budget, rm_agn_detail) {
    let mut o: rm_agn_budget = Budget {
        value: SENTINEL,
        from_inputs: SENTINEL,
        from_settings: SENTINEL,
        scatter: SENTINEL,
        total: SENTINEL,
        warning: None,
    }
    .into();
    let mut d = rm_agn_detail::new(-1);
    let st = f(&raw mut o, &raw mut d);
    (st, o, d)
}

pub(super) fn run_p<const N: usize>(
    f: impl FnOnce(*mut rm_agn_uncertain, *mut f64, *mut rm_agn_detail) -> i32,
) -> (i32, rm_agn_uncertain, [f64; N], rm_agn_detail) {
    let mut o = Uncertain {
        value: SENTINEL,
        std_dev: SENTINEL,
        warning: None,
    }
    .into();
    let mut g = [SENTINEL; N];
    let mut d = rm_agn_detail::new(-1);
    let st = f(&raw mut o, g.as_mut_ptr(), &raw mut d);
    (st, o, g, d)
}

fn kind_of(w: Option<ricemath_agn::Warning>) -> i32 {
    match w.map(|w| w.kind) {
        None => RM_AGN_WARNING_NONE,
        Some(WarningKind::NearLimit) => RM_AGN_WARNING_NEAR_LIMIT,
        Some(_) => RM_AGN_WARNING_OUTSIDE_CALIBRATION,
    }
}

fn failed(e: &UncertainError, st: i32, d: &rm_agn_detail, what: &str) {
    assert_ne!(st, RM_AGN_OK, "{what}: Rust gives {e}");
    assert_eq!(d.kind, st, "{what}: detail code");
    if matches!(e, UncertainError::Unavailable(_)) {
        assert_eq!(st, RM_AGN_UNAVAILABLE, "{what}");
        assert!(d.reason_len > 0, "{what}: the reason is in the detail");
    }
}

/// Compares a `_u` result; returns true when Rust gave a value.
pub(super) fn cmp_u(
    r: Result<Uncertain<f64>, UncertainError>,
    st: i32,
    o: &rm_agn_uncertain,
    d: &rm_agn_detail,
    what: &str,
) -> bool {
    match r {
        Ok(u) => {
            assert_eq!(st, RM_AGN_OK, "{what}: status");
            assert_eq!(o.value.to_bits(), u.value.to_bits(), "{what}: value");
            assert_eq!(o.std_dev.to_bits(), u.std_dev.to_bits(), "{what}: std_dev");
            assert_eq!(o.warning_kind, kind_of(u.warning), "{what}: warning");
            if let Some(w) = u.warning {
                // SAFETY: the text is static UTF-8 of the stated length.
                let t = unsafe {
                    core::slice::from_raw_parts(o.warning_input.cast::<u8>(), o.warning_input_len)
                };
                assert_eq!(t, w.input.as_bytes(), "{what}: warning input");
            }
            true
        }
        Err(e) => {
            failed(&e, st, d, what);
            false
        }
    }
}

pub(super) fn cmp_p<const N: usize>(
    r: Result<Propagated<f64, N>, UncertainError>,
    st: i32,
    o: &rm_agn_uncertain,
    g: &[f64; N],
    d: &rm_agn_detail,
    what: &str,
) -> bool {
    match r {
        Ok(p) => {
            assert_eq!(st, RM_AGN_OK, "{what}: status");
            assert_eq!(o.value.to_bits(), p.output.value.to_bits(), "{what}: value");
            assert_eq!(
                o.std_dev.to_bits(),
                p.output.std_dev.to_bits(),
                "{what}: std_dev"
            );
            assert_eq!(o.warning_kind, kind_of(p.output.warning), "{what}: warning");
            for (x, y) in g.iter().zip(&p.gradient) {
                assert_eq!(x.to_bits(), y.to_bits(), "{what}: gradient");
            }
            true
        }
        Err(e) => {
            failed(&e, st, d, what);
            assert!(
                g.iter().all(|x| x.to_bits() == SENTINEL.to_bits()),
                "{what}: gradient untouched on error"
            );
            false
        }
    }
}

pub(super) fn cmp_b(
    r: Result<Budget<f64>, UncertainError>,
    st: i32,
    o: &rm_agn_budget,
    d: &rm_agn_detail,
    what: &str,
) -> bool {
    match r {
        Ok(b) => {
            assert_eq!(st, RM_AGN_OK, "{what}: status");
            let pairs = [
                (o.value, b.value),
                (o.from_inputs, b.from_inputs),
                (o.from_settings, b.from_settings),
                (o.scatter, b.scatter),
                (o.total, b.total),
            ];
            for (x, y) in pairs {
                assert_eq!(x.to_bits(), y.to_bits(), "{what}: budget");
            }
            assert_eq!(o.warning_kind, kind_of(b.warning), "{what}: warning");
            true
        }
        Err(e) => {
            failed(&e, st, d, what);
            false
        }
    }
}

pub(super) fn exact(m: f64) -> Measured<f64> {
    Measured::exact(m)
}
