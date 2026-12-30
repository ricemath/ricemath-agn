//! Status codes: one for each kind of `Error`, `UncertainError` and `ConfigError`.

use ricemath_agn::{ConfigError, ConfigErrorKind, Error, UncertainError};

use crate::types::rm_agn_detail;

/// Success.
pub const RM_AGN_OK: i32 = 0;
/// A pointer argument is null.
pub const RM_AGN_NULL_POINTER: i32 = 1;
/// An internal error (a panic that the boundary caught, or an error kind that this version does not know).
pub const RM_AGN_INTERNAL: i32 = 2;
/// A text argument is not valid UTF-8.
pub const RM_AGN_BAD_UTF8: i32 = 3;
/// The settings block is not aligned as `rm_agn_settings_align` says.
pub const RM_AGN_MISALIGNED: i32 = 4;
/// The buffer of the caller is too small; the needed size is given.
pub const RM_AGN_BUFFER_TOO_SMALL: i32 = 5;
/// The length `n` of a batch call is too large for an array (more than `isize::MAX` bytes); the outputs are unchanged.
pub const RM_AGN_LENGTH: i32 = 6;
/// `Error::OutOfRange`: an argument is outside the range where the function is defined.
pub const RM_AGN_OUT_OF_RANGE: i32 = 10;
/// `Error::NotFinite`: a result is not finite.
pub const RM_AGN_NOT_FINITE: i32 = 11;
/// `UncertainError::BadStdDev`: a standard deviation is negative, infinite or NaN.
pub const RM_AGN_BAD_STD_DEV: i32 = 20;
/// `UncertainError::BadCorrelation`: the correlation matrix is refused.
pub const RM_AGN_BAD_CORRELATION: i32 = 21;
/// `UncertainError::Unavailable`: the result is not available.
pub const RM_AGN_UNAVAILABLE: i32 = 22;
/// `ConfigErrorKind::UnknownKey`.
pub const RM_AGN_CONFIG_UNKNOWN_KEY: i32 = 30;
/// `ConfigErrorKind::UnknownSet`.
pub const RM_AGN_CONFIG_UNKNOWN_SET: i32 = 31;
/// `ConfigErrorKind::BadNumber`.
pub const RM_AGN_CONFIG_BAD_NUMBER: i32 = 32;
/// `ConfigErrorKind::OutOfRange`.
pub const RM_AGN_CONFIG_OUT_OF_RANGE: i32 = 33;
/// `ConfigErrorKind::NegativeStdDev`.
pub const RM_AGN_CONFIG_NEGATIVE_STD_DEV: i32 = 34;
/// `ConfigErrorKind::BadSyntax`.
pub const RM_AGN_CONFIG_BAD_SYNTAX: i32 = 35;
/// `ConfigErrorKind::TooDeep`.
pub const RM_AGN_CONFIG_TOO_DEEP: i32 = 36;
/// `ConfigErrorKind::DuplicateKey`.
pub const RM_AGN_CONFIG_DUPLICATE_KEY: i32 = 37;
/// `ConfigErrorKind::DuplicateSection`.
pub const RM_AGN_CONFIG_DUPLICATE_SECTION: i32 = 38;
/// `ConfigErrorKind::NotSupported`.
pub const RM_AGN_CONFIG_NOT_SUPPORTED: i32 = 39;

/// A status with its detail.
#[derive(Debug, Clone, Copy)]
pub struct Failure {
    /// The status code.
    pub status: i32,
    /// The detail for the caller.
    pub detail: rm_agn_detail,
}

impl Failure {
    /// A failure with no detail besides the code.
    #[must_use]
    pub const fn code(status: i32) -> Self {
        Self {
            status,
            detail: rm_agn_detail::new(status),
        }
    }
}

fn text_parts(s: &'static str) -> (*const core::ffi::c_char, usize) {
    (s.as_ptr().cast(), s.len())
}

/// The status of a plain error, with the argument name.
#[must_use]
pub fn failure_of_error(e: &Error) -> Failure {
    let (status, argument) = match e {
        Error::OutOfRange { argument } => (RM_AGN_OUT_OF_RANGE, *argument),
        Error::NotFinite { argument } => (RM_AGN_NOT_FINITE, *argument),
        _ => return Failure::code(RM_AGN_INTERNAL),
    };
    let mut f = Failure::code(status);
    (f.detail.argument, f.detail.argument_len) = text_parts(argument);
    f
}

/// The status of an error of an uncertain call, with the argument name or reason.
#[must_use]
pub fn failure_of_uncertain(e: &UncertainError) -> Failure {
    let (status, argument, reason) = match e {
        UncertainError::BadStdDev { input } => (RM_AGN_BAD_STD_DEV, *input, ""),
        UncertainError::BadCorrelation { reason } => (RM_AGN_BAD_CORRELATION, "", *reason),
        UncertainError::Unavailable(u) => (RM_AGN_UNAVAILABLE, "", u.reason),
        UncertainError::Plain(p) => return failure_of_error(p),
        _ => return Failure::code(RM_AGN_INTERNAL),
    };
    let mut f = Failure::code(status);
    (f.detail.argument, f.detail.argument_len) = text_parts(argument);
    (f.detail.reason, f.detail.reason_len) = text_parts(reason);
    f
}

/// The status of a config error, with the line and the byte range.
#[must_use]
pub fn failure_of_config(e: &ConfigError) -> Failure {
    let status = match e.kind {
        ConfigErrorKind::UnknownKey => RM_AGN_CONFIG_UNKNOWN_KEY,
        ConfigErrorKind::UnknownSet => RM_AGN_CONFIG_UNKNOWN_SET,
        ConfigErrorKind::BadNumber => RM_AGN_CONFIG_BAD_NUMBER,
        ConfigErrorKind::OutOfRange => RM_AGN_CONFIG_OUT_OF_RANGE,
        ConfigErrorKind::NegativeStdDev => RM_AGN_CONFIG_NEGATIVE_STD_DEV,
        ConfigErrorKind::BadSyntax => RM_AGN_CONFIG_BAD_SYNTAX,
        ConfigErrorKind::TooDeep => RM_AGN_CONFIG_TOO_DEEP,
        ConfigErrorKind::DuplicateKey => RM_AGN_CONFIG_DUPLICATE_KEY,
        ConfigErrorKind::DuplicateSection => RM_AGN_CONFIG_DUPLICATE_SECTION,
        ConfigErrorKind::NotSupported => RM_AGN_CONFIG_NOT_SUPPORTED,
        _ => return Failure::code(RM_AGN_INTERNAL),
    };
    let mut f = Failure::code(status);
    f.detail.line = e.line;
    f.detail.start = e.start;
    f.detail.end = e.end;
    f
}

impl From<ConfigError> for Failure {
    fn from(e: ConfigError) -> Self {
        failure_of_config(&e)
    }
}
