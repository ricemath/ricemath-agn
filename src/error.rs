//! The error type of the library.

use core::fmt;

/// The plain error of a function of this library.
///
/// Each variant names the argument that caused it.
///
/// ```
/// use ricemath_agn::Error;
/// let error = Error::OutOfRange { argument: "mass_msun" };
/// assert_eq!(error.to_string(), "argument `mass_msun` is outside its range");
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// An argument is outside the range where the function is defined.
    OutOfRange {
        /// The name of the argument.
        argument: &'static str,
    },
    /// A result is not finite (infinite or NaN).
    NotFinite {
        /// The name of the argument that led to the result.
        argument: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange { argument } => {
                write!(f, "argument `{argument}` is outside its range")
            }
            Self::NotFinite { argument } => {
                write!(f, "the result is not finite for argument `{argument}`")
            }
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for Error {}
