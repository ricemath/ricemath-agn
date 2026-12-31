//! Formulas for active galactic nuclei with cited, settable constants and uncertainty.
//!
//! This library holds the short formulas that a paper about active galactic nuclei (AGN) needs:
//! Eddington quantities, black hole masses from line widths, bolometric corrections, X-ray and radio
//! relations, scaling relations with the host galaxy, emission-line classification, outflow energetics and
//! luminosity functions.
//!
//! Three rules make it different from code that is written again for each paper:
//!
//! 1. A function holds only the form of a formula. Each number that a paper measured, fitted or chose is a
//!    setting with a citation, and the caller can change it.
//! 2. Each number is measured (a value and a standard deviation) or exact, and each result can carry its
//!    standard deviation.
//! 3. The library is `no_std`, does not allocate memory and has two dependencies: `libm`, for the elementary
//!    functions, and `ricemath-core` (imported as `num_core`), for the fraction and measured-value types.
//!
//! For a system without the standard library, use this dependency in `Cargo.toml`:
//!
//! ```toml
//! ricemath-agn = { version = "0.1", default-features = false }
//! ```
//!
//! The default `std` feature adds `std::error::Error` implementations for the error types; the mathematics is
//! unchanged. The optional `simd` feature enables SIMD kernels for five batch calls.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Status: in development. The first functions are not yet in this version.
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

// All transcendental mathematics of this library goes through `libm`.
use libm as _;

pub mod batch;
pub mod bolometric;
mod calibration;
mod calibration_bolometric;
mod calibration_diagnostics;
mod calibration_lf;
mod calibration_outflow;
pub mod config;
pub mod diagnostics;
pub mod eddington;
pub mod error;
pub mod exact;
mod form_util;
pub mod lf;
mod number;
pub mod outflow;
pub mod radio;
pub mod scaling;
pub mod settings;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
pub mod uncertain;
pub mod virial;
pub mod xray;

pub use batch::{BatchError, batch_kernel};
pub use config::{ConfigError, ConfigErrorKind};
pub use error::Error;
pub use number::{ExactNumber, Fraction};
pub use settings::{
    ConstantCorrection, Constants, ContinuumCorrections, HostScaling, LogLinearRelation,
    LogPlaneRelation, LogPowerCorrection, PowerLawCorrection, RadiusLuminosity, SettingInfo,
    Settings, ThinDiscRate, VirialCalibration,
};
pub use uncertain::{
    Budget, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    WarningKind,
};
