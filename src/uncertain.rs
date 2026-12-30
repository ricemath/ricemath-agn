//! Measured and exact numbers, and the results that carry a standard deviation
//! (the rules of `spec/uncertainty.md`). The types `Measured`, `Warning`, `WarningKind`,
//! `Uncertain`, `Unavailable` and `Field` are shared by the ricemath libraries: they come from
//! `ricemath-core` (alias `num_core`).

use crate::error::Error;
use core::fmt;
use num_core::measured::UncertainError as SharedError;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// The error of the forms with uncertainty.
///
/// ```
/// use ricemath_agn::uncertain::UncertainError;
/// let e = UncertainError::BadStdDev { input: "" };
/// assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or an empty text.
        input: &'static str,
    },
    /// The correlation matrix is refused.
    BadCorrelation {
        /// What is wrong with it.
        reason: &'static str,
    },
    /// The result is not available.
    Unavailable(Unavailable),
    /// The plain error.
    Plain(Error),
}

impl From<Error> for UncertainError {
    fn from(error: Error) -> Self {
        Self::Plain(error)
    }
}

impl From<SharedError> for UncertainError {
    fn from(error: SharedError) -> Self {
        match error {
            SharedError::BadStdDev { input } => Self::BadStdDev { input },
            SharedError::BadCorrelation { reason } => Self::BadCorrelation { reason },
            SharedError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for UncertainError {}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The value, the standard deviation and a warning.
    pub output: Uncertain<T>,
    /// The partial derivative of the output for each input (also of an exact input).
    pub gradient: [T; N],
}

/// The result of a `_budget` form: the three sources of uncertainty and their total.
///
/// ```
/// use ricemath_agn::uncertain::Budget;
/// let b = Budget { value: 1.0, from_inputs: 3.0, from_settings: 0.0, scatter: 4.0, total: 5.0, warning: None };
/// assert_eq!(b.total, 5.0);
/// ```
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budget<T> {
    /// The value.
    pub value: T,
    /// The part from the inputs of the caller.
    pub from_inputs: T,
    /// The part from the coefficients and other settings.
    pub from_settings: T,
    /// The part from the intrinsic scatter of the relation.
    pub scatter: T,
    /// The square root of the sum of the squares of the three parts.
    pub total: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

/// Square root of the sum of the squares of `parts`.
pub(crate) fn quadrature(parts: &[f64]) -> f64 {
    let mut sum = 0.0;
    for p in parts {
        sum += p * p;
    }
    libm::sqrt(sum)
}

impl Budget<f64> {
    /// Builds a budget from its three parts; `total` is their quadrature sum.
    pub(crate) fn from_parts(
        value: f64,
        from_inputs: f64,
        from_settings: f64,
        scatter: f64,
        warning: Option<Warning>,
    ) -> Self {
        Self {
            value,
            from_inputs,
            from_settings,
            scatter,
            total: quadrature(&[from_inputs, from_settings, scatter]),
            warning,
        }
    }
}

/// Scatter part of a budget for a linear result (first order): `ln(10) * value * scatter_dex`.
pub(crate) fn linear_scatter(value: f64, scatter_dex: f64) -> f64 {
    core::f64::consts::LN_10 * value * scatter_dex
}

/// Changes a log10 value with a standard deviation in dex into
/// `(value, lower bound, upper bound)` at one standard deviation.
///
/// ```
/// use ricemath_agn::uncertain::{linear_from_log10, Measured};
/// let (v, lo, hi) = linear_from_log10(Measured::new(2.0, 0.1).unwrap());
/// assert!((v - 100.0).abs() < 1e-9 && lo < v && v < hi);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain.md#linear_from_log10`.
/// - No published source: derived.
#[must_use]
pub fn linear_from_log10(value_dex: Measured<f64>) -> (f64, f64, f64) {
    let v = value_dex.value();
    let s = value_dex.std_dev();
    (libm::exp10(v), libm::exp10(v - s), libm::exp10(v + s))
}

/// Changes a linear value with a standard deviation into log10 with a standard deviation in dex
/// (first order).
///
/// # Errors
/// `Plain(Error::OutOfRange)` when the value is not finite or not above 0.
///
/// ```
/// use ricemath_agn::uncertain::{log10_from_linear, Measured};
/// let m = log10_from_linear(Measured::new(100.0, 10.0).unwrap()).unwrap();
/// assert!((m.value() - 2.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/uncertain.md#log10_from_linear`.
/// - No published source: derived.
pub fn log10_from_linear(value: Measured<f64>) -> Result<Measured<f64>, UncertainError> {
    let v = value.value();
    if !(v.is_finite() && v > 0.0) {
        return Err(Error::OutOfRange { argument: "value" }.into());
    }
    Ok(Measured::new(
        libm::log10(v),
        value.std_dev() / (v * core::f64::consts::LN_10),
    )?)
}
