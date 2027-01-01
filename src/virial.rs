//! Virial black hole masses and radius-luminosity relations.
//!
//! Units: lags in days, line widths in km/s, luminosities in erg/s, masses in solar masses, radii in
//! light-days. A function with `log_` in its name returns log10 of the quantity.
//!
//! The settings `log_virial_factor_line_dispersion` and `log_virial_factor_fwhm` are used by
//! [`reverberation_log_mass_msun`] only. A single-epoch set has its own virial factor, inside its zero
//! point or in its field `log_virial_factor`.
//!
//! | line | settings field | default set | width | luminosity |
//! |---|---|---|---|---|
//! | `HBeta` | `virial_hbeta` | `vp06_hbeta_fwhm_l5100` | FWHM | `lambda L_lambda` at 5100 A |
//! | `MgII` | `virial_mgii` | `vo09_mgii_fwhm_l3000` | FWHM | `lambda L_lambda` at 3000 A |
//! | `CIV` | `virial_civ` | `vp06_civ_fwhm_l1350` | FWHM | `lambda L_lambda` at 1350 A |
//! | `HAlpha` | `virial_halpha` | `woo15_halpha_fwhm` | FWHM | luminosity of the H-alpha line |
//!
//! These defaults are a choice of the library, not a judgment about the papers. A set that the caller gives to
//! [`virial_log_mass_msun`] or [`radius_luminosity_log_radius_light_days`] replaces them. The coefficients of a
//! set are treated as independent: the part of the uncertainty from the coefficients can be too large.
//!
//! Method notes (`read: none`, `locator: missing`): [`rest_frame_lag_days`] and [`virial_product_msun`] follow from
//! their definitions (time dilation, and `M = R v^2 / G` for a circular orbit), not from a paper or other code.

#![expect(
    clippy::indexing_slicing,
    clippy::trivially_copy_pass_by_ref,
    reason = "numeric code: the form of the formula"
)]

use crate::error::Error;
use crate::settings::{RadiusLuminosity, Settings, VirialCalibration};
use crate::uncertain::{
    Budget, Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind,
};
use core::f64::consts::LN_10;

const SECONDS_PER_DAY: f64 = 86_400.0; // exact: 24 h of 3600 s
const M_PER_KM: f64 = 1_000.0; // exact
pub(crate) const NO_SET: (f64, f64) = (0.0, 0.0);

/// The broad emission line of a single-epoch mass.
///
/// ```
/// use ricemath_agn::virial::BroadLine;
/// assert_ne!(BroadLine::HBeta, BroadLine::MgII);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BroadLine {
    /// H-alpha.
    HAlpha,
    /// H-beta.
    HBeta,
    /// Mg II.
    MgII,
    /// C IV.
    CIV,
}

/// The kind of line width.
///
/// ```
/// use ricemath_agn::virial::LineWidthKind;
/// assert_ne!(LineWidthKind::Fwhm, LineWidthKind::LineDispersion);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineWidthKind {
    /// The full width at half maximum.
    Fwhm,
    /// The line dispersion (second moment of the profile).
    LineDispersion,
}

pub(crate) struct Limit {
    pub(crate) name: &'static str,
    pub(crate) lo_open: bool,
    /// True: any finite value is valid (a logarithm).
    pub(crate) any: bool,
}

pub(crate) const fn any_finite(name: &'static str) -> Limit {
    Limit {
        name,
        lo_open: false,
        any: true,
    }
}

pub(crate) const fn above0(name: &'static str) -> Limit {
    Limit {
        name,
        lo_open: true,
        any: false,
    }
}

pub(crate) const fn from0(name: &'static str) -> Limit {
    Limit {
        name,
        lo_open: false,
        any: false,
    }
}

/// Value, gradient over the inputs and `(standard deviation, derivative)` of each setting or coefficient.
pub(crate) struct Core<const N: usize> {
    pub(crate) value: f64,
    pub(crate) grad: [f64; N],
    pub(crate) sets: [(f64, f64); 8],
}

pub(crate) struct Parts<const N: usize> {
    pub(crate) value: f64,
    pub(crate) grad: [f64; N],
    pub(crate) var_inputs: f64,
    pub(crate) var_settings: f64,
    pub(crate) std_inputs: [f64; N],
    pub(crate) correlation: Option<[[f64; N]; N]>,
    pub(crate) warning: Option<Warning>,
}

pub(crate) const NO_RANGE: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

fn in_range(l: &Limit, x: f64) -> bool {
    x.is_finite()
        && if l.any {
            true
        } else if l.lo_open {
            x > 0.0
        } else {
            x >= 0.0
        }
}

pub(crate) fn check_limits<const N: usize>(limits: &[Limit; N], v: &[f64; N]) -> Result<(), Error> {
    for (l, &x) in limits.iter().zip(v) {
        if !in_range(l, x) {
            return Err(Error::OutOfRange { argument: l.name });
        }
    }
    Ok(())
}

pub(crate) fn finite(value: f64, argument: &'static str) -> Result<f64, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NotFinite { argument })
    }
}

pub(crate) fn check_settings(s: &Settings) -> Result<(), Error> {
    s.validate().map_err(|_| Error::OutOfRange {
        argument: "settings",
    })
}

pub(crate) fn plain<const N: usize>(
    limits: &[Limit; N],
    v: &[f64; N],
    core: impl Fn(&[f64; N]) -> Core<N>,
    out: &'static str,
) -> Result<f64, Error> {
    check_limits(limits, v)?;
    finite(core(v).value, out)
}

pub(crate) fn parts<const N: usize>(
    limits: &[Limit; N],
    calibration: &[(f64, f64); N],
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    core: impl Fn(&[f64; N]) -> Core<N>,
    out: &'static str,
) -> Result<Parts<N>, UncertainError> {
    for (l, &u) in limits.iter().zip(std_devs) {
        if !(u.is_finite() && u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: l.name });
        }
    }
    if let Some(r) = correlation {
        crate::eddington::check_correlation(r)?;
    }
    check_limits(limits, values)?;
    let c = core(values);
    finite(c.value, out)?;
    let var_inputs = crate::eddington::covariance_variance(&c.grad, std_devs, correlation);
    let mut var_settings = 0.0;
    for &(sd, d) in &c.sets {
        var_settings += (d * sd) * (d * sd);
    }
    let mut warning = None;
    for (i, l) in limits.iter().enumerate() {
        let (x, u) = (values[i], std_devs[i]);
        let below = if l.any {
            false
        } else if l.lo_open {
            x - 2.0 * u <= 0.0
        } else {
            x - 2.0 * u < 0.0
        };
        if u > 0.0 && below {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: l.name,
            });
            break;
        }
    }
    if warning.is_none() {
        for (i, l) in limits.iter().enumerate() {
            let lx = libm::log10(values[i]);
            if lx < calibration[i].0 || lx > calibration[i].1 {
                warning = Some(Warning {
                    kind: WarningKind::OutsideCalibration,
                    input: l.name,
                });
                break;
            }
        }
    }
    Ok(Parts {
        value: c.value,
        grad: c.grad,
        var_inputs,
        var_settings,
        std_inputs: *std_devs,
        correlation: correlation.copied(),
        warning,
    })
}

pub(crate) fn propagated<const N: usize>(
    p: &Parts<N>,
    out: &'static str,
) -> Result<Propagated<f64, N>, UncertainError> {
    let std_dev = if p.var_inputs.is_finite() {
        finite(libm::sqrt((p.var_inputs + p.var_settings).max(0.0)), out)?
    } else {
        finite(
            crate::eddington::variance_std_dev(
                &p.grad,
                &p.std_inputs,
                p.correlation.as_ref(),
                p.var_inputs,
            ),
            out,
        )?
    };
    Ok(Propagated {
        output: Uncertain {
            value: p.value,
            std_dev,
            warning: p.warning,
        },
        gradient: p.grad,
    })
}

pub(crate) fn budget<const N: usize>(p: &Parts<N>, scatter: f64) -> Budget<f64> {
    Budget::from_parts(
        p.value,
        libm::sqrt(p.var_inputs),
        libm::sqrt(p.var_settings),
        scatter,
        p.warning,
    )
}

pub(crate) fn split<const N: usize>(inputs: [Measured<f64>; N]) -> ([f64; N], [f64; N]) {
    let mut v = [0.0; N];
    let mut u = [0.0; N];
    for i in 0..N {
        v[i] = inputs[i].value();
        u[i] = inputs[i].std_dev();
    }
    (v, u)
}

// ---------------------------------------------------------------- a: rest-frame lag

fn core_a(v: &[f64; 2]) -> Core<2> {
    let k = 1.0 + v[1];
    Core {
        value: v[0] / k,
        grad: [1.0 / k, -v[0] / (k * k)],
        sets: [NO_SET; 8],
    }
}

const LIM_A: [Limit; 2] = [above0("lag_observed_days"), from0("redshift")];

/// The rest-frame lag: the observed lag divided by `1 + z` (time dilation).
///
/// Units: days. `lag_observed_days` is above 0; `redshift` is 0 or more. No setting. The
/// plain call gives no warning: use `rest_frame_lag_days_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let t = ricemath_agn::virial::rest_frame_lag_days(30.0, 0.5).unwrap();
/// assert!((t - 20.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/virial.md#rest_frame_lag_days`.
/// - No published source: derived.
pub fn rest_frame_lag_days(lag_observed_days: f64, redshift: f64) -> Result<f64, Error> {
    plain(
        &LIM_A,
        &[lag_observed_days, redshift],
        core_a,
        "lag_observed_days",
    )
}

/// `rest_frame_lag_days` with a standard deviation of each input.
///
/// # Errors
/// `UncertainError::Plain` for an argument outside its range.
///
/// ```
/// use ricemath_agn::Measured;
/// let r = ricemath_agn::virial::rest_frame_lag_days_u(
///     Measured::new(30.0, 3.0).unwrap(), Measured::exact(0.5)).unwrap();
/// assert!((r.std_dev - 2.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `rest_frame_lag_days`.
pub fn rest_frame_lag_days_u(
    lag_observed_days: Measured<f64>,
    redshift: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([lag_observed_days, redshift]);
    Ok(rest_frame_lag_days_propagate(&v, &u, None)?.output)
}

/// The low-level form of `rest_frame_lag_days`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// let p = ricemath_agn::virial::rest_frame_lag_days_propagate(&[30.0, 0.5], &[0.0, 0.0], None).unwrap();
/// assert!((p.gradient[0] - 1.0 / 1.5).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `rest_frame_lag_days`.
pub fn rest_frame_lag_days_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let p = parts(
        &LIM_A,
        &[NO_RANGE; 2],
        values,
        std_devs,
        correlation,
        core_a,
        "lag_observed_days",
    )?;
    propagated(&p, "lag_observed_days")
}

// ---------------------------------------------------------------- b: virial product

fn core_b(s: &Settings, v: &[f64; 2]) -> Core<2> {
    let (c, gm) = (s.constants.speed_of_light, s.constants.solar_mass_parameter);
    let value =
        c.value() * v[0] * SECONDS_PER_DAY * (v[1] * M_PER_KM) * (v[1] * M_PER_KM) / gm.value();
    let mut sets = [NO_SET; 8];
    sets[0] = (c.std_dev(), value / c.value());
    sets[1] = (gm.std_dev(), -value / gm.value());
    Core {
        value,
        grad: [value / v[0], 2.0 * value / v[1]],
        sets,
    }
}

const LIM_B: [Limit; 2] = [above0("lag_days"), above0("line_width_km_s")];

/// The virial product `c tau W^2 / (G Msun)` in solar masses (`M = f VP`).
///
/// Units: `lag_days` is the rest-frame lag (also the radius in light-days) in days; `line_width_km_s` in
/// km/s. Both are above 0. For 1 day and 1000 km/s the result is about 1.95e5. The plain call gives
/// no warning: use `virial_product_msun_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let vp = ricemath_agn::virial::virial_product_msun(1.0, 1000.0).unwrap();
/// assert!(vp > 1.9e5 && vp < 2.0e5);
/// ```
///
/// # References
///
/// Method: `docs/methods/virial.md#virial_product_msun`.
/// - No published source: derived.
pub fn virial_product_msun(lag_days: f64, line_width_km_s: f64) -> Result<f64, Error> {
    virial_product_msun_with(&Settings::DEFAULT, lag_days, line_width_km_s)
}

/// `virial_product_msun` with the settings of the caller (the constants).
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let vp = ricemath_agn::virial::virial_product_msun_with(&Settings::DEFAULT, 2.0, 1000.0).unwrap();
/// assert!(vp > 3.9e5);
/// ```
///
/// # References
///
/// Same method and sources as `virial_product_msun`.
pub fn virial_product_msun_with(
    s: &Settings,
    lag_days: f64,
    line_width_km_s: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(
        &LIM_B,
        &[lag_days, line_width_km_s],
        |v| core_b(s, v),
        "lag_days",
    )
}

/// `virial_product_msun` with a standard deviation of each input and of the constants.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::virial::virial_product_msun_u(
///     &Settings::DEFAULT, Measured::new(10.0, 1.0).unwrap(), Measured::exact(1000.0)).unwrap();
/// assert!(r.std_dev / r.value > 0.09);
/// ```
///
/// # References
///
/// Same method and sources as `virial_product_msun`.
pub fn virial_product_msun_u(
    s: &Settings,
    lag_days: Measured<f64>,
    line_width_km_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([lag_days, line_width_km_s]);
    Ok(virial_product_msun_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `virial_product_msun`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::virial::virial_product_msun_propagate(
///     &Settings::DEFAULT, &[1.0, 1000.0], &[0.0, 0.0], None).unwrap();
/// assert!((p.gradient[1] * 1000.0 / p.output.value - 2.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `virial_product_msun`.
pub fn virial_product_msun_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_settings(s)?;
    let p = parts(
        &LIM_B,
        &[NO_RANGE; 2],
        values,
        std_devs,
        correlation,
        |v| core_b(s, v),
        "lag_days",
    )?;
    propagated(&p, "lag_days")
}

// ---------------------------------------------------------------- c: reverberation mass

fn core_c(s: &Settings, kind: LineWidthKind, v: &[f64; 2]) -> Core<2> {
    let vp = core_b(s, v);
    let f = match kind {
        LineWidthKind::Fwhm => s.log_virial_factor_fwhm,
        LineWidthKind::LineDispersion => s.log_virial_factor_line_dispersion,
    };
    let log_vp = libm::log10(vp.value);
    let mut sets = [NO_SET; 8];
    sets[0] = (
        vp.sets[0].0,
        1.0 / (s.constants.speed_of_light.value() * LN_10),
    );
    sets[1] = (
        vp.sets[1].0,
        -1.0 / (s.constants.solar_mass_parameter.value() * LN_10),
    );
    sets[2] = (f.std_dev(), 1.0);
    Core {
        value: log_vp + f.value(),
        grad: [1.0 / (v[0] * LN_10), 2.0 / (v[1] * LN_10)],
        sets,
    }
}

/// log10 of the reverberation mass in solar masses: `log10(VP) + log f`, with `log f` of the setting for the kind
/// of width (`log_virial_factor_fwhm` or `log_virial_factor_line_dispersion`).
///
/// Units: `lag_days` is the rest-frame lag in days and `line_width_km_s` is in km/s; both are above 0.
/// The plain call gives no warning: use `reverberation_log_mass_msun_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::virial::{reverberation_log_mass_msun, LineWidthKind};
/// let m = reverberation_log_mass_msun(LineWidthKind::LineDispersion, 20.0, 3000.0).unwrap();
/// assert!(m > 7.0 && m < 9.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/virial.md#reverberation_log_mass_msun`.
/// - Woo et al. 2015, missing (not read).
pub fn reverberation_log_mass_msun(
    width_kind: LineWidthKind,
    lag_days: f64,
    line_width_km_s: f64,
) -> Result<f64, Error> {
    reverberation_log_mass_msun_with(&Settings::DEFAULT, width_kind, lag_days, line_width_km_s)
}

/// `reverberation_log_mass_msun` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// use ricemath_agn::virial::{reverberation_log_mass_msun_with, LineWidthKind};
/// let mut s = Settings::DEFAULT;
/// s.set("log_virial_factor_fwhm", Measured::exact(0.0)).unwrap();
/// let m = reverberation_log_mass_msun_with(&s, LineWidthKind::Fwhm, 1.0, 1000.0).unwrap();
/// assert!((m - 5.29).abs() < 0.01);
/// ```
///
/// # References
///
/// Same method and sources as `reverberation_log_mass_msun`.
pub fn reverberation_log_mass_msun_with(
    s: &Settings,
    width_kind: LineWidthKind,
    lag_days: f64,
    line_width_km_s: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(
        &LIM_B,
        &[lag_days, line_width_km_s],
        |v| core_c(s, width_kind, v),
        "lag_days",
    )
}

/// `reverberation_log_mass_msun` with a standard deviation of each input and of the settings (dex).
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// use ricemath_agn::virial::{reverberation_log_mass_msun_u, LineWidthKind};
/// let r = reverberation_log_mass_msun_u(&Settings::DEFAULT, LineWidthKind::Fwhm,
///     Measured::exact(10.0), Measured::exact(2000.0)).unwrap();
/// assert!(r.std_dev >= 0.12);
/// ```
///
/// # References
///
/// Same method and sources as `reverberation_log_mass_msun`.
pub fn reverberation_log_mass_msun_u(
    s: &Settings,
    width_kind: LineWidthKind,
    lag_days: Measured<f64>,
    line_width_km_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([lag_days, line_width_km_s]);
    Ok(reverberation_log_mass_msun_propagate(s, width_kind, &v, &u, None)?.output)
}

/// The low-level form of `reverberation_log_mass_msun`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::virial::{reverberation_log_mass_msun_propagate, LineWidthKind};
/// let p = reverberation_log_mass_msun_propagate(&Settings::DEFAULT, LineWidthKind::Fwhm,
///     &[10.0, 2000.0], &[0.0, 0.0], None).unwrap();
/// assert!((p.gradient[1] * 2000.0 * std::f64::consts::LN_10 - 2.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `reverberation_log_mass_msun`.
pub fn reverberation_log_mass_msun_propagate(
    s: &Settings,
    width_kind: LineWidthKind,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_settings(s)?;
    let p = parts(
        &LIM_B,
        &[NO_RANGE; 2],
        values,
        std_devs,
        correlation,
        |v| core_c(s, width_kind, v),
        "lag_days",
    )?;
    propagated(&p, "lag_days")
}

// ---------------------------------------------------------------- d: single-epoch mass from a set

fn core_d(set: &VirialCalibration, v: &[f64; 2]) -> Core<2> {
    let (w, l) = (v[0], v[1]);
    let (zp, co, lf) = (set.zero_point, set.coefficient, set.log_virial_factor);
    let (a, b) = (set.luminosity_exponent, set.width_exponent);
    let (l0, w0) = (set.reference_luminosity_erg_s, set.reference_width_km_s);
    let ll = libm::log10(l / l0.value());
    let lw = libm::log10(w / w0.value());
    let value = zp.value() + libm::log10(co.value()) + lf.value() + a.value() * ll + b.value() * lw;
    Core {
        value,
        grad: [b.value() / (w * LN_10), a.value() / (l * LN_10)],
        sets: [
            (zp.std_dev(), 1.0),
            (co.std_dev(), 1.0 / (co.value() * LN_10)),
            (lf.std_dev(), 1.0),
            (a.std_dev(), ll),
            (b.std_dev(), lw),
            (l0.std_dev(), -a.value() / (l0.value() * LN_10)),
            (w0.std_dev(), -b.value() / (w0.value() * LN_10)),
            NO_SET,
        ],
    }
}

const LIM_D: [Limit; 2] = [above0("line_width_km_s"), above0("luminosity_erg_s")];

fn calibration_d(set: &VirialCalibration) -> [(f64, f64); 2] {
    [
        (set.valid_min_log_width_km_s, set.valid_max_log_width_km_s),
        (
            set.valid_min_log_luminosity_erg_s,
            set.valid_max_log_luminosity_erg_s,
        ),
    ]
}

fn check_virial_set(set: &VirialCalibration) -> Result<(), Error> {
    if set.is_valid() {
        Ok(())
    } else {
        Err(Error::OutOfRange { argument: "set" })
    }
}

/// log10 of the single-epoch mass in solar masses for the set of the caller:
/// the sum of `zero_point`, `log10(coefficient)`, `log_virial_factor`, `luminosity_exponent` times
/// `log10(L / reference_luminosity_erg_s)` and `width_exponent` times `log10(W / reference_width_km_s)`.
///
/// Units: `line_width_km_s` in km/s (the kind of width of the set), `luminosity_erg_s` in erg/s (the luminosity of
/// the set); both above 0. The plain call gives no warning: use `virial_log_mass_msun_u` for
/// `outside_calibration`. The settings are not used: the coefficients of the set are the settings part of the
/// uncertainty.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range or a set with a coefficient outside its range.
///
/// ```
/// use ricemath_agn::settings::VirialCalibration;
/// let m = ricemath_agn::virial::virial_log_mass_msun(
///     &VirialCalibration::VP06_HBETA_FWHM_L5100, 4000.0, 1.0e44).unwrap();
/// assert!((m - (6.91 + 2.0 * 4.0_f64.log10())).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/virial.md#virial_log_mass_msun`.
/// - No published source: definition.
pub fn virial_log_mass_msun(
    set: &VirialCalibration,
    line_width_km_s: f64,
    luminosity_erg_s: f64,
) -> Result<f64, Error> {
    check_virial_set(set)?;
    plain(
        &LIM_D,
        &[line_width_km_s, luminosity_erg_s],
        |v| core_d(set, v),
        "line_width_km_s",
    )
}

/// `virial_log_mass_msun` with a standard deviation of each input and of the coefficients of the set.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad set.
///
/// ```
/// use ricemath_agn::{Measured, settings::VirialCalibration};
/// let r = ricemath_agn::virial::virial_log_mass_msun_u(
///     &VirialCalibration::VP06_HBETA_FWHM_L5100, Measured::exact(4000.0), Measured::exact(1.0e44)).unwrap();
/// assert!((r.std_dev - 0.02).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `virial_log_mass_msun`.
pub fn virial_log_mass_msun_u(
    set: &VirialCalibration,
    line_width_km_s: Measured<f64>,
    luminosity_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([line_width_km_s, luminosity_erg_s]);
    Ok(virial_log_mass_msun_propagate(set, &v, &u, None)?.output)
}

/// The low-level form of `virial_log_mass_msun`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation, correlation matrix or set.
///
/// ```
/// use ricemath_agn::settings::VirialCalibration;
/// let p = ricemath_agn::virial::virial_log_mass_msun_propagate(
///     &VirialCalibration::VP06_HBETA_FWHM_L5100, &[4000.0, 1.0e44], &[0.0, 0.0], None).unwrap();
/// assert!((p.gradient[0] * 4000.0 * std::f64::consts::LN_10 - 2.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `virial_log_mass_msun`.
pub fn virial_log_mass_msun_propagate(
    set: &VirialCalibration,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_virial_set(set)?;
    let p = parts(
        &LIM_D,
        &calibration_d(set),
        values,
        std_devs,
        correlation,
        |v| core_d(set, v),
        "line_width_km_s",
    )?;
    propagated(&p, "line_width_km_s")
}

/// The budget of `virial_log_mass_msun`: the part from the inputs, the part from the coefficients of the set, the
/// scatter of the set (dex) and the total. A set with `scatter` 0 has no scatter term.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad set.
///
/// ```
/// use ricemath_agn::{Measured, settings::VirialCalibration};
/// let b = ricemath_agn::virial::virial_log_mass_msun_budget(
///     &VirialCalibration::VP06_HBETA_FWHM_L5100, Measured::exact(4000.0), Measured::exact(1.0e44)).unwrap();
/// assert_eq!(b.scatter, 0.43);
/// ```
///
/// # References
///
/// Same method and sources as `virial_log_mass_msun`.
pub fn virial_log_mass_msun_budget(
    set: &VirialCalibration,
    line_width_km_s: Measured<f64>,
    luminosity_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_virial_set(set)?;
    let (v, u) = split([line_width_km_s, luminosity_erg_s]);
    let p = parts(
        &LIM_D,
        &calibration_d(set),
        &v,
        &u,
        None,
        |x| core_d(set, x),
        "line_width_km_s",
    )?;
    Ok(budget(&p, set.scatter))
}

// ---------------------------------------------------------------- e: single-epoch mass of a line

fn line_set(s: &Settings, line: BroadLine) -> &VirialCalibration {
    match line {
        BroadLine::HAlpha => &s.virial_halpha,
        BroadLine::HBeta => &s.virial_hbeta,
        BroadLine::MgII => &s.virial_mgii,
        BroadLine::CIV => &s.virial_civ,
    }
}

/// log10 of the single-epoch mass in solar masses with the default set of `Settings` for the line (see the table
/// of the module). The same as `virial_log_mass_msun` with that set.
///
/// Units and ranges: as `virial_log_mass_msun`. The luminosity is the one that the set of the line needs.
/// The plain call gives no warning: use `single_epoch_log_mass_msun_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::virial::{single_epoch_log_mass_msun, BroadLine};
/// let m = single_epoch_log_mass_msun(BroadLine::HBeta, 4000.0, 1.0e44).unwrap();
/// assert!(m > 8.0 && m < 9.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/virial.md#single_epoch_log_mass_msun`.
/// - No published source: constants.
pub fn single_epoch_log_mass_msun(
    line: BroadLine,
    line_width_km_s: f64,
    luminosity_erg_s: f64,
) -> Result<f64, Error> {
    single_epoch_log_mass_msun_with(&Settings::DEFAULT, line, line_width_km_s, luminosity_erg_s)
}

/// `single_epoch_log_mass_msun` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::virial::{single_epoch_log_mass_msun_with, BroadLine};
/// let mut s = Settings::DEFAULT;
/// s.set_named("virial_mgii", "shen11_mgii").unwrap();
/// assert!(single_epoch_log_mass_msun_with(&s, BroadLine::MgII, 4000.0, 1.0e45).is_ok());
/// ```
///
/// # References
///
/// Same method and sources as `single_epoch_log_mass_msun`.
pub fn single_epoch_log_mass_msun_with(
    s: &Settings,
    line: BroadLine,
    line_width_km_s: f64,
    luminosity_erg_s: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    virial_log_mass_msun(line_set(s, line), line_width_km_s, luminosity_erg_s)
}

/// `single_epoch_log_mass_msun` with a standard deviation of each input and of the coefficients of the set.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// use ricemath_agn::virial::{single_epoch_log_mass_msun_u, BroadLine};
/// let r = single_epoch_log_mass_msun_u(&Settings::DEFAULT, BroadLine::CIV,
///     Measured::new(5000.0, 500.0).unwrap(), Measured::exact(1.0e45)).unwrap();
/// assert!(r.std_dev > 0.08);
/// ```
///
/// # References
///
/// Same method and sources as `single_epoch_log_mass_msun`.
pub fn single_epoch_log_mass_msun_u(
    s: &Settings,
    line: BroadLine,
    line_width_km_s: Measured<f64>,
    luminosity_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_settings(s)?;
    virial_log_mass_msun_u(line_set(s, line), line_width_km_s, luminosity_erg_s)
}

/// The low-level form of `single_epoch_log_mass_msun`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::virial::{single_epoch_log_mass_msun_propagate, BroadLine};
/// let p = single_epoch_log_mass_msun_propagate(&Settings::DEFAULT, BroadLine::HAlpha,
///     &[2000.0, 1.0e42], &[0.0, 0.0], None).unwrap();
/// assert!(p.gradient[1] > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `single_epoch_log_mass_msun`.
pub fn single_epoch_log_mass_msun_propagate(
    s: &Settings,
    line: BroadLine,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_settings(s)?;
    virial_log_mass_msun_propagate(line_set(s, line), values, std_devs, correlation)
}

/// The budget of `single_epoch_log_mass_msun`: inputs, coefficients of the set, scatter of the set and total.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// use ricemath_agn::virial::{single_epoch_log_mass_msun_budget, BroadLine};
/// let b = single_epoch_log_mass_msun_budget(&Settings::DEFAULT, BroadLine::MgII,
///     Measured::exact(4000.0), Measured::exact(1.0e45)).unwrap();
/// assert_eq!(b.from_settings, 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `single_epoch_log_mass_msun`.
pub fn single_epoch_log_mass_msun_budget(
    s: &Settings,
    line: BroadLine,
    line_width_km_s: Measured<f64>,
    luminosity_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_settings(s)?;
    virial_log_mass_msun_budget(line_set(s, line), line_width_km_s, luminosity_erg_s)
}

// ---------------------------------------------------------------- f, g: radius-luminosity

fn core_f(set: &RadiusLuminosity, v: &[f64; 1]) -> Core<1> {
    let l = v[0];
    let (zp, co, a) = (set.zero_point, set.coefficient, set.luminosity_exponent);
    let (l0, unit) = (set.reference_luminosity_erg_s, set.radius_unit_light_days);
    let ll = libm::log10(l / l0.value());
    let value = zp.value() + libm::log10(co.value() * unit.value()) + a.value() * ll;
    let mut sets = [NO_SET; 8];
    sets[0] = (zp.std_dev(), 1.0);
    sets[1] = (co.std_dev(), 1.0 / (co.value() * LN_10));
    sets[2] = (a.std_dev(), ll);
    sets[3] = (l0.std_dev(), -a.value() / (l0.value() * LN_10));
    sets[4] = (unit.std_dev(), 1.0 / (unit.value() * LN_10));
    Core {
        value,
        grad: [a.value() / (l * LN_10)],
        sets,
    }
}

const LIM_F: [Limit; 1] = [above0("luminosity_erg_s")];

fn calibration_f(set: &RadiusLuminosity) -> [(f64, f64); 1] {
    [(
        set.valid_min_log_luminosity_erg_s,
        set.valid_max_log_luminosity_erg_s,
    )]
}

fn check_radius_set(set: &RadiusLuminosity) -> Result<(), Error> {
    if set.is_valid() {
        Ok(())
    } else {
        Err(Error::OutOfRange { argument: "set" })
    }
}

/// log10 of the radius in light-days for the set of the caller:
/// `zero_point + log10(coefficient radius_unit_light_days) + luminosity_exponent log10(L / reference_luminosity_erg_s)`.
///
/// Units: `luminosity_erg_s` in erg/s, above 0 (the luminosity of the set). The plain call gives no warning:
/// use `radius_luminosity_log_radius_light_days_u`. The settings are not used.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range or a set with a coefficient outside its range.
///
/// ```
/// use ricemath_agn::settings::RadiusLuminosity;
/// let r = ricemath_agn::virial::radius_luminosity_log_radius_light_days(
///     &RadiusLuminosity::BENTZ13_RL_ALL, 1.0e44).unwrap();
/// assert!((r - 1.527).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/virial.md#radius_luminosity_log_radius_light_days`.
/// - No published source: definition.
pub fn radius_luminosity_log_radius_light_days(
    set: &RadiusLuminosity,
    luminosity_erg_s: f64,
) -> Result<f64, Error> {
    check_radius_set(set)?;
    plain(
        &LIM_F,
        &[luminosity_erg_s],
        |v| core_f(set, v),
        "luminosity_erg_s",
    )
}

/// `radius_luminosity_log_radius_light_days` with a standard deviation of the luminosity and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad set.
///
/// ```
/// use ricemath_agn::{Measured, settings::RadiusLuminosity};
/// let r = ricemath_agn::virial::radius_luminosity_log_radius_light_days_u(
///     &RadiusLuminosity::BENTZ13_RL_ALL, Measured::exact(1.0e44)).unwrap();
/// assert!((r.std_dev - 0.031).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `radius_luminosity_log_radius_light_days`.
pub fn radius_luminosity_log_radius_light_days_u(
    set: &RadiusLuminosity,
    luminosity_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([luminosity_erg_s]);
    Ok(radius_luminosity_log_radius_light_days_propagate(set, &v, &u, None)?.output)
}

/// The low-level form of `radius_luminosity_log_radius_light_days`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation, correlation matrix or set.
///
/// ```
/// use ricemath_agn::settings::RadiusLuminosity;
/// let p = ricemath_agn::virial::radius_luminosity_log_radius_light_days_propagate(
///     &RadiusLuminosity::BENTZ13_RL_ALL, &[1.0e44], &[0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `radius_luminosity_log_radius_light_days`.
pub fn radius_luminosity_log_radius_light_days_propagate(
    set: &RadiusLuminosity,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_radius_set(set)?;
    let p = parts(
        &LIM_F,
        &calibration_f(set),
        values,
        std_devs,
        correlation,
        |v| core_f(set, v),
        "luminosity_erg_s",
    )?;
    propagated(&p, "luminosity_erg_s")
}

/// The budget of `radius_luminosity_log_radius_light_days`: inputs, coefficients of the set, scatter and total.
/// The scatter of the set is in dex of the radius; see the documentation of the set.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad set.
///
/// ```
/// use ricemath_agn::{Measured, settings::RadiusLuminosity};
/// let b = ricemath_agn::virial::radius_luminosity_log_radius_light_days_budget(
///     &RadiusLuminosity::BENTZ13_RL_ALL, Measured::exact(1.0e44)).unwrap();
/// assert!(b.scatter > 0.18 && b.scatter < 0.19);
/// ```
///
/// # References
///
/// Same method and sources as `radius_luminosity_log_radius_light_days`.
pub fn radius_luminosity_log_radius_light_days_budget(
    set: &RadiusLuminosity,
    luminosity_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_radius_set(set)?;
    let (v, u) = split([luminosity_erg_s]);
    let p = parts(
        &LIM_F,
        &calibration_f(set),
        &v,
        &u,
        None,
        |x| core_f(set, x),
        "luminosity_erg_s",
    )?;
    Ok(budget(&p, set.scatter))
}

/// log10 of the H-beta radius in light-days from `lambda L_lambda` at 5100 A (without the light of the host galaxy),
/// with the set of `Settings::radius_luminosity_hbeta`.
///
/// Units: erg/s, above 0. The plain call gives no warning: use `hbeta_log_radius_light_days_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let r = ricemath_agn::virial::hbeta_log_radius_light_days(1.0e44).unwrap();
/// assert!((r - 1.527).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/virial.md#hbeta_log_radius_light_days`.
/// - No published source: constants.
pub fn hbeta_log_radius_light_days(luminosity_5100_erg_s: f64) -> Result<f64, Error> {
    hbeta_log_radius_light_days_with(&Settings::DEFAULT, luminosity_5100_erg_s)
}

/// `hbeta_log_radius_light_days` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let mut s = Settings::DEFAULT;
/// s.set_named("radius_luminosity_hbeta", "bentz13_rl_clean").unwrap();
/// let r = ricemath_agn::virial::hbeta_log_radius_light_days_with(&s, 1.0e44).unwrap();
/// assert!((r - 1.555).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `hbeta_log_radius_light_days`.
pub fn hbeta_log_radius_light_days_with(
    s: &Settings,
    luminosity_5100_erg_s: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    radius_luminosity_log_radius_light_days(&s.radius_luminosity_hbeta, luminosity_5100_erg_s)
}

/// `hbeta_log_radius_light_days` with a standard deviation of the luminosity and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::virial::hbeta_log_radius_light_days_u(
///     &Settings::DEFAULT, Measured::new(1.0e44, 1.0e43).unwrap()).unwrap();
/// assert!(r.std_dev > 0.03);
/// ```
///
/// # References
///
/// Same method and sources as `hbeta_log_radius_light_days`.
pub fn hbeta_log_radius_light_days_u(
    s: &Settings,
    luminosity_5100_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_settings(s)?;
    radius_luminosity_log_radius_light_days_u(&s.radius_luminosity_hbeta, luminosity_5100_erg_s)
}

/// The low-level form of `hbeta_log_radius_light_days`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::virial::hbeta_log_radius_light_days_propagate(
///     &Settings::DEFAULT, &[1.0e44], &[0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `hbeta_log_radius_light_days`.
pub fn hbeta_log_radius_light_days_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_settings(s)?;
    radius_luminosity_log_radius_light_days_propagate(
        &s.radius_luminosity_hbeta,
        values,
        std_devs,
        correlation,
    )
}

/// The budget of `hbeta_log_radius_light_days`: inputs, coefficients of the set, scatter and total.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let b = ricemath_agn::virial::hbeta_log_radius_light_days_budget(
///     &Settings::DEFAULT, Measured::exact(1.0e44)).unwrap();
/// assert!(b.total > b.scatter);
/// ```
///
/// # References
///
/// Same method and sources as `hbeta_log_radius_light_days`.
pub fn hbeta_log_radius_light_days_budget(
    s: &Settings,
    luminosity_5100_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_settings(s)?;
    radius_luminosity_log_radius_light_days_budget(
        &s.radius_luminosity_hbeta,
        luminosity_5100_erg_s,
    )
}

#[rustfmt::skip]
#[path = "generated/virial.rs"]
mod forms;
pub use forms::*;
