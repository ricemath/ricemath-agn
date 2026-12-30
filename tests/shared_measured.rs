//! The measured-value types are the shared ones of `ricemath-core`.

use ricemath_agn::Settings;
use ricemath_agn::eddington::{eddington_luminosity_erg_s, eddington_luminosity_erg_s_u};
use ricemath_agn::uncertain::{Fraction, UncertainError};

#[test]
fn shared_value_goes_into_u_function_with_no_conversion() {
    let m: num_core::measured::Measured<f64> =
        num_core::measured::Measured::new(1.0e8, 1.0e7).unwrap();
    let r = eddington_luminosity_erg_s_u(&Settings::DEFAULT, m).unwrap();
    let plain = eddington_luminosity_erg_s(1.0e8).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
}

#[test]
fn from_fraction_gives_exact_input() {
    let f = Fraction::new(3, 2).unwrap();
    let m = num_core::measured::Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!((m.value(), m.std_dev()), (1.5, 0.0));
}

#[test]
fn shared_error_changes_into_local_error_with_same_text() {
    fn make() -> Result<(), UncertainError> {
        num_core::measured::Measured::new(1.0, -1.0)?;
        Ok(())
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
