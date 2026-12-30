//! The structs of the C interface. Text fields are a pointer to static UTF-8 text and a length; the text
//! has no terminating zero.

use core::ffi::c_char;
use core::ptr;

use ricemath_agn::{Budget, Measured, Uncertain, Warning, WarningKind};

/// What is wrong, after a call that returned a status other than 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct rm_agn_detail {
    /// The status code of the call.
    pub kind: i32,
    /// The name of the argument or input (static text; null when there is none).
    pub argument: *const c_char,
    /// The length of `argument` in bytes.
    pub argument_len: usize,
    /// The reason (static text; null when there is none).
    pub reason: *const c_char,
    /// The length of `reason` in bytes.
    pub reason_len: usize,
    /// The line of a config error (0 when there is none).
    pub line: u32,
    /// The start of the wrong key or value in bytes (config errors).
    pub start: u32,
    /// The end of the wrong key or value in bytes (config errors).
    pub end: u32,
}

impl rm_agn_detail {
    /// A detail with only the code.
    #[must_use]
    pub const fn new(kind: i32) -> Self {
        Self {
            kind,
            argument: ptr::null(),
            argument_len: 0,
            reason: ptr::null(),
            reason_len: 0,
            line: 0,
            start: 0,
            end: 0,
        }
    }
}

/// A measured number.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_agn_measured {
    /// The nominal value.
    pub value: f64,
    /// The standard deviation (0 for an exact number).
    pub std_dev: f64,
}

impl From<Measured<f64>> for rm_agn_measured {
    fn from(m: Measured<f64>) -> Self {
        Self {
            value: m.value(),
            std_dev: m.std_dev(),
        }
    }
}

/// The warning kind of a result: 0 none, 1 near limit, 2 outside calibration.
pub const RM_AGN_WARNING_NONE: i32 = 0;
/// The warning kind `NearLimit`.
pub const RM_AGN_WARNING_NEAR_LIMIT: i32 = 1;
/// The warning kind `OutsideCalibration`.
pub const RM_AGN_WARNING_OUTSIDE_CALIBRATION: i32 = 2;

fn warning_parts(w: Option<Warning>) -> (i32, *const c_char, usize) {
    match w {
        None => (RM_AGN_WARNING_NONE, ptr::null(), 0),
        Some(w) => {
            let kind = match w.kind {
                WarningKind::NearLimit => RM_AGN_WARNING_NEAR_LIMIT,
                _ => RM_AGN_WARNING_OUTSIDE_CALIBRATION,
            };
            (kind, w.input.as_ptr().cast(), w.input.len())
        }
    }
}

/// An uncertain result.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_agn_uncertain {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
    /// The warning kind (`RM_AGN_WARNING_*`).
    pub warning_kind: i32,
    /// The name of the input that caused the warning (static text; null when none).
    pub warning_input: *const c_char,
    /// The length of `warning_input` in bytes.
    pub warning_input_len: usize,
}

impl From<Uncertain<f64>> for rm_agn_uncertain {
    fn from(u: Uncertain<f64>) -> Self {
        let (warning_kind, warning_input, warning_input_len) = warning_parts(u.warning);
        Self {
            value: u.value,
            std_dev: u.std_dev,
            warning_kind,
            warning_input,
            warning_input_len,
        }
    }
}

/// The result of a `_budget` call: the three sources of uncertainty and their total.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_agn_budget {
    /// The value.
    pub value: f64,
    /// The part from the inputs of the caller.
    pub from_inputs: f64,
    /// The part from the coefficients and other settings.
    pub from_settings: f64,
    /// The part from the intrinsic scatter of the relation.
    pub scatter: f64,
    /// The square root of the sum of the squares of the three parts.
    pub total: f64,
    /// The warning kind (`RM_AGN_WARNING_*`).
    pub warning_kind: i32,
    /// The name of the input that caused the warning (static text; null when none).
    pub warning_input: *const c_char,
    /// The length of `warning_input` in bytes.
    pub warning_input_len: usize,
}

impl From<Budget<f64>> for rm_agn_budget {
    fn from(b: Budget<f64>) -> Self {
        let (warning_kind, warning_input, warning_input_len) = warning_parts(b.warning);
        Self {
            value: b.value,
            from_inputs: b.from_inputs,
            from_settings: b.from_settings,
            scatter: b.scatter,
            total: b.total,
            warning_kind,
            warning_input,
            warning_input_len,
        }
    }
}

/// The description of one setting (text is static UTF-8 without terminating zero).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct rm_agn_setting_info {
    /// The key.
    pub key: *const c_char,
    /// The length of `key`.
    pub key_len: usize,
    /// The unit, or `-`.
    pub unit: *const c_char,
    /// The length of `unit`.
    pub unit_len: usize,
    /// The citation of the default.
    pub citation: *const c_char,
    /// The length of `citation`.
    pub citation_len: usize,
    /// The locator in the citation, or `-`.
    pub locator: *const c_char,
    /// The length of `locator`.
    pub locator_len: usize,
    /// A short description.
    pub text: *const c_char,
    /// The length of `text`.
    pub text_len: usize,
    /// 1 when the default is exact, else 0.
    pub exact: i32,
}
