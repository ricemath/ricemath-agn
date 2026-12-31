//! Number-form contracts for virial and X-ray calls.
use ricemath_agn::{Fraction, virial, xray};

#[test]
fn rest_frame_exact_ratio_and_integer_widths() {
    // Given exact lags, when converted to the rest frame, then fractions stay exact.
    assert_eq!(
        virial::rest_frame_lag_days_ratio(30_i32, (1_i64, 2_i64)),
        Ok(Fraction::new(20, 1).unwrap())
    );
    assert_eq!(
        virial::rest_frame_lag_days_ratio(30_i64, 0_i32),
        Ok(Fraction::new(30, 1).unwrap())
    );
    assert!(virial::rest_frame_lag_days_ratio(0_i32, 0_i32).is_err());
    assert!(virial::rest_frame_lag_days_ratio(30_i32, (1_i32, 0_i32)).is_err());
}

#[test]
fn rounded_forms_keep_plain_errors() {
    // Given invalid inputs, when a generated form runs, then plain validation still applies.
    assert_eq!(
        xray::power_law_band_ratio_ratio(2_i32, -1_i32, 10_i64, (1_i32, 2_i32), 2_i64),
        xray::power_law_band_ratio(2.0, -1.0, 10.0, 0.5, 2.0)
    );
    assert!(virial::rest_frame_lag_days_f32(f32::NAN, 0.0).is_err());
    assert!(xray::power_law_band_ratio_f32(2.0, -1.0, 10.0, 0.5, 2.0).is_err());
}
