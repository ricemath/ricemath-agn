//! Tests of the types of spec/uncertainty.md.

use ricemath_agn::uncertain::{Budget, Unavailable, linear_from_log10, log10_from_linear};
use ricemath_agn::{Error, Measured, Uncertain, UncertainError, Warning, WarningKind};

#[test]
fn measured_checks_the_standard_deviation() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let e: UncertainError = Measured::new(1.0, bad).unwrap_err().into();
        assert_eq!(e, UncertainError::BadStdDev { input: "" });
    }
    assert_eq!(Measured::exact(2.0).std_dev(), 0.0);
}

#[test]
fn display_forms() {
    let w = Warning {
        kind: WarningKind::OutsideCalibration,
        input: "lum",
    };
    assert_eq!(w.to_string(), "outside_calibration: lum");
    let u = Uncertain {
        value: 1.5,
        std_dev: 0.5,
        warning: Some(w),
    };
    assert_eq!(
        u.to_string(),
        "1.5 +/- 0.5 (warning: outside_calibration: lum)"
    );
    assert_eq!(
        UncertainError::BadStdDev { input: "x" }.to_string(),
        "std_dev of input `x` is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadCorrelation {
            reason: "is not symmetric"
        }
        .to_string(),
        "correlation matrix is not symmetric"
    );
    assert_eq!(
        UncertainError::Unavailable(Unavailable { reason: "seam" }).to_string(),
        "unavailable: seam"
    );
    let e: UncertainError = Error::NotFinite { argument: "m" }.into();
    assert_eq!(e.to_string(), "the result is not finite for argument `m`");
}

#[test]
fn log_forms_and_budget() {
    let (v, lo, hi) = linear_from_log10(Measured::new(1.0, 0.3).unwrap());
    assert!((v - 10.0).abs() < 1e-12 && lo < v && v < hi);
    let m = log10_from_linear(Measured::new(10.0, 1.0).unwrap()).unwrap();
    assert!(
        (m.value() - 1.0).abs() < 1e-15 && (m.std_dev() - 1.0 / 10f64.ln() / 10.0).abs() < 1e-15
    );
    assert!(log10_from_linear(Measured::exact(0.0)).is_err());
    let b = Budget {
        value: 1.0,
        from_inputs: 3.0,
        from_settings: 0.0,
        scatter: 4.0,
        total: 5.0,
        warning: None,
    };
    assert_eq!(b.total, 5.0);
}
