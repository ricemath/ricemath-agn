//! Checked conversions shared by the generated C number forms.

use ricemath_agn::{ExactNumber, Fraction};

use crate::status::{Failure, RM_AGN_OUT_OF_RANGE};

/// An exact ratio of signed 64-bit integers. A zero denominator is refused.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct rm_ratio {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}

pub(crate) fn checked_real(num: i64, den: i64) -> Result<f64, Failure> {
    let value = Fraction::new(i128::from(num), i128::from(den))
        .ok_or(Failure::code(RM_AGN_OUT_OF_RANGE))?;
    if value.denom() == 1 {
        let integer = i64::try_from(value.numer())
            .map_err(|_| Failure::code(RM_AGN_OUT_OF_RANGE))?;
        integer.to_f64().ok_or(Failure::code(RM_AGN_OUT_OF_RANGE))
    } else {
        value.to_f64().ok_or(Failure::code(RM_AGN_OUT_OF_RANGE))
    }
}
