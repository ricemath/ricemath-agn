//! Bolometric corrections and the optical to X-ray slope.
//!
//! A bolometric correction is the bolometric luminosity divided by the band luminosity. A continuum band
//! luminosity is `lambda L_lambda` (equal to `nu L_nu`). Units: luminosities in erg/s, except `alpha_ox`, which
//! takes luminosities for each Hz (erg/s/Hz).
//!
//! Each number of a relation is a coefficient of a calibration set (see `docs/pages/calibrations.md`). The
//! defaults are a choice of the library, not a judgment about the papers. The coefficients of a set are treated
//! as independent: the part of the uncertainty from the coefficients can be too large.
//!
//! | function | set or field | default |
//! |---|---|---|
//! | [`bolometric_luminosity_constant_erg_s`] | `&ConstantCorrection` (argument) | none |
//! | [`bolometric_luminosity_power_law_erg_s`] | `power_law_correction` (or a set as argument) | `netzer19_5100` |
//! | [`xray_bolometric_correction`] | `xray_correction_from_bol` | `duras20_kx_lbol_general` |
//! | [`bolometric_luminosity_xray_erg_s`] | `xray_correction_from_x` | `duras20_kx_lx_general` |
//!
//! Method notes (`read: none`, `locator: missing`): [`alpha_ox`] follows from its definition, the logarithm of a
//! flux ratio over the logarithm of the frequency ratio, not from a paper or other code.
//!
//! In the `_budget` forms the scatter part of a linear result is `ln(10)` times the result times `scatter` (dex).

#![expect(
    clippy::indexing_slicing,
    clippy::trivially_copy_pass_by_ref,
    clippy::similar_names,
    reason = "numeric code: the form of the formula"
)]

use crate::error::Error;
use crate::exact::ratio;
use crate::settings::{
    ConstantCorrection, LogLinearRelation, LogPowerCorrection, PowerLawCorrection, Settings,
};
use crate::uncertain::{Budget, Measured, Propagated, Uncertain, UncertainError, linear_scatter};
use crate::virial::budget as make_budget;
use crate::virial::{
    Core, Limit, NO_RANGE, NO_SET, above0, any_finite, check_settings, parts, plain, propagated,
    split,
};
use core::f64::consts::LN_10;

const ERG_S_PER_W: f64 = ratio(10_000_000, 1); // exact: 1 W = 1e7 erg/s
const ANGSTROM_2500_M: f64 = ratio(2500, 10_000_000_000); // exact: 2500 Angstrom in metres
const EV_2000: f64 = ratio(2000, 1); // exact: 2 keV is 2000 eV

// ---------------------------------------------------------------- b: constant correction

fn core_const(set: &ConstantCorrection, v: &[f64; 1]) -> Core<1> {
    let value = set.factor.value() * v[0];
    let mut sets = [NO_SET; 8];
    sets[0] = (set.factor.std_dev(), v[0]);
    Core {
        value,
        grad: [set.factor.value()],
        sets,
    }
}

const LIM_CONST: [Limit; 1] = [above0("luminosity_erg_s")];

/// The bolometric luminosity from a band luminosity with a constant correction: `factor * L`.
///
/// Units: erg/s. `luminosity_erg_s` is finite and above 0. The set is an argument, because the band is part of
/// the question (for `heckman04_oiii` the band is the observed [O III] 5007 line, not corrected for extinction).
/// No setting is read. The plain call gives no warning: use `bolometric_luminosity_constant_erg_s_u`.
///
/// # Errors
/// `Error::OutOfRange` for a bad luminosity or a bad set.
///
/// ```
/// use ricemath_agn::bolometric::bolometric_luminosity_constant_erg_s;
/// use ricemath_agn::settings::ConstantCorrection;
/// let l = bolometric_luminosity_constant_erg_s(&ConstantCorrection::HECKMAN04_OIII, 1.0e41).unwrap();
/// assert!((l / 3.5e44 - 1.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/bolometric.md#bolometric_luminosity_constant_erg_s`.
/// - Heckman et al. 2004, Section 2.3.2 (read directly).
pub fn bolometric_luminosity_constant_erg_s(
    set: &ConstantCorrection,
    luminosity_erg_s: f64,
) -> Result<f64, Error> {
    check_set(set.is_valid())?;
    plain(
        &LIM_CONST,
        &[luminosity_erg_s],
        |v| core_const(set, v),
        "luminosity_erg_s",
    )
}

/// `bolometric_luminosity_constant_erg_s` with a standard deviation of the luminosity and of the factor.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{Measured, settings::ConstantCorrection};
/// let r = ricemath_agn::bolometric::bolometric_luminosity_constant_erg_s_u(
///     &ConstantCorrection::HECKMAN04_OIII, Measured::new(1.0e41, 1.0e40).unwrap()).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_constant_erg_s`.
pub fn bolometric_luminosity_constant_erg_s_u(
    set: &ConstantCorrection,
    luminosity_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([luminosity_erg_s]);
    Ok(bolometric_luminosity_constant_erg_s_propagate(set, &v, &u, None)?.output)
}

/// The low-level form of `bolometric_luminosity_constant_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::settings::ConstantCorrection;
/// let p = ricemath_agn::bolometric::bolometric_luminosity_constant_erg_s_propagate(
///     &ConstantCorrection::HECKMAN04_OIII, &[1.0e41], &[0.0], None).unwrap();
/// assert_eq!(p.gradient[0], 3500.0);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_constant_erg_s`.
pub fn bolometric_luminosity_constant_erg_s_propagate(
    set: &ConstantCorrection,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_set(set.is_valid())?;
    let p = parts(
        &LIM_CONST,
        &[NO_RANGE; 1],
        values,
        std_devs,
        correlation,
        |v| core_const(set, v),
        "luminosity_erg_s",
    )?;
    propagated(&p, "luminosity_erg_s")
}

/// `bolometric_luminosity_constant_erg_s` with the three parts of its uncertainty: the luminosity, the factor
/// and the scatter of the set (`ln(10)` times the result times `scatter`).
///
/// # Errors
/// `UncertainError` for a bad argument or standard deviation.
///
/// ```
/// use ricemath_agn::{Measured, settings::ConstantCorrection};
/// let b = ricemath_agn::bolometric::bolometric_luminosity_constant_erg_s_budget(
///     &ConstantCorrection::HECKMAN04_OIII, Measured::exact(1.0e41)).unwrap();
/// assert!((b.scatter / b.value - 0.38 * core::f64::consts::LN_10).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_constant_erg_s`.
pub fn bolometric_luminosity_constant_erg_s_budget(
    set: &ConstantCorrection,
    luminosity_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_set(set.is_valid())?;
    let (v, u) = split([luminosity_erg_s]);
    let p = parts(
        &LIM_CONST,
        &[NO_RANGE; 1],
        &v,
        &u,
        None,
        |x| core_const(set, x),
        "luminosity_erg_s",
    )?;
    Ok(make_budget(&p, linear_scatter(p.value, set.scatter)))
}

// ---------------------------------------------------------------- c: power-law correction

fn core_power(set: &PowerLawCorrection, v: &[f64; 1]) -> Core<1> {
    let (c, e, r) = (
        set.coefficient,
        set.exponent,
        set.reference_luminosity_erg_s,
    );
    let ratio_l = v[0] / r.value();
    let value = c.value() * libm::pow(ratio_l, e.value()) * v[0];
    let mut sets = [NO_SET; 8];
    sets[0] = (c.std_dev(), value / c.value());
    sets[1] = (e.std_dev(), value * libm::log(ratio_l));
    sets[2] = (r.std_dev(), -value * e.value() / r.value());
    Core {
        value,
        grad: [value * (1.0 + e.value()) / v[0]],
        sets,
    }
}

/// The bolometric luminosity from a band luminosity with a power-law correction:
/// `coefficient (L / reference)^exponent L`.
///
/// Units: erg/s. `luminosity_erg_s` is finite and above 0. The sets are lines through accretion disc models, not
/// fits to observed objects, and the source gives no uncertainty. No setting is read: the set is an argument.
/// At the reference luminosity the result is the coefficient times the reference luminosity.
///
/// # Errors
/// `Error::OutOfRange` for a bad luminosity or a bad set.
///
/// ```
/// use ricemath_agn::bolometric::bolometric_luminosity_power_law_erg_s;
/// use ricemath_agn::settings::PowerLawCorrection;
/// // A named set:
/// let l = bolometric_luminosity_power_law_erg_s(&PowerLawCorrection::NETZER19_5100, 1.0e42).unwrap();
/// assert!((l / 4.0e43 - 1.0).abs() < 1e-12);
/// // The field of a `Settings` value:
/// let s = ricemath_agn::Settings::DEFAULT;
/// let l2 = bolometric_luminosity_power_law_erg_s(&s.power_law_correction, 1.0e42).unwrap();
/// assert_eq!(l, l2);
/// ```
///
/// # References
///
/// Method: `docs/methods/bolometric.md#bolometric_luminosity_power_law_erg_s`.
/// - Netzer 2019, Eq. 3, Table 1 (read directly).
pub fn bolometric_luminosity_power_law_erg_s(
    set: &PowerLawCorrection,
    luminosity_erg_s: f64,
) -> Result<f64, Error> {
    check_set(set.is_valid())?;
    plain(
        &LIM_CONST,
        &[luminosity_erg_s],
        |v| core_power(set, v),
        "luminosity_erg_s",
    )
}

/// `bolometric_luminosity_power_law_erg_s` with a standard deviation of the luminosity and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{Measured, settings::PowerLawCorrection};
/// let r = ricemath_agn::bolometric::bolometric_luminosity_power_law_erg_s_u(
///     &PowerLawCorrection::NETZER19_XRAY, Measured::new(1.0e43, 1.0e42).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_power_law_erg_s`.
pub fn bolometric_luminosity_power_law_erg_s_u(
    set: &PowerLawCorrection,
    luminosity_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([luminosity_erg_s]);
    Ok(bolometric_luminosity_power_law_erg_s_propagate(set, &v, &u, None)?.output)
}

/// The low-level form of `bolometric_luminosity_power_law_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::settings::PowerLawCorrection;
/// let p = ricemath_agn::bolometric::bolometric_luminosity_power_law_erg_s_propagate(
///     &PowerLawCorrection::NETZER19_5100, &[1.0e42], &[0.0], None).unwrap();
/// assert!((p.gradient[0] - 0.8 * 40.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_power_law_erg_s`.
pub fn bolometric_luminosity_power_law_erg_s_propagate(
    set: &PowerLawCorrection,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_set(set.is_valid())?;
    let p = parts(
        &LIM_CONST,
        &[NO_RANGE; 1],
        values,
        std_devs,
        correlation,
        |v| core_power(set, v),
        "luminosity_erg_s",
    )?;
    propagated(&p, "luminosity_erg_s")
}

// ---------------------------------------------------------------- d, e: X-ray correction

/// `K(L)` and its derivatives: `(K, dK/dL, [(sd, derivative) of a, b, c and L_sun in watts])`.
fn k_of(set: &LogPowerCorrection, s: &Settings, l: f64) -> (f64, f64, [(f64, f64); 4]) {
    let lsun_w = s.constants.solar_luminosity;
    let x = libm::log10(l / (lsun_w.value() * ERG_S_PER_W));
    let (a, b, c) = (set.a.value(), set.b.value(), set.c.value());
    let t = libm::pow(x / b, c);
    let k = a * (1.0 + t);
    let dk_dx = a * c * t / x;
    let dk_dl = dk_dx / (l * LN_10);
    (
        k,
        dk_dl,
        [
            (set.a.std_dev(), 1.0 + t),
            (set.b.std_dev(), -a * c * t / b),
            (set.c.std_dev(), a * t * libm::log(x / b)),
            (lsun_w.std_dev(), -dk_dx / (lsun_w.value() * LN_10)),
        ],
    )
}

fn core_k(set: &LogPowerCorrection, s: &Settings, v: &[f64; 1]) -> Core<1> {
    let (k, dk, sets4) = k_of(set, s, v[0]);
    let mut sets = [NO_SET; 8];
    sets[..4].copy_from_slice(&sets4);
    Core {
        value: k,
        grad: [dk],
        sets,
    }
}

fn core_lx(set: &LogPowerCorrection, s: &Settings, v: &[f64; 1]) -> Core<1> {
    let (k, dk, sets4) = k_of(set, s, v[0]);
    let mut sets = [NO_SET; 8];
    for i in 0..4 {
        sets[i] = (sets4[i].0, sets4[i].1 * v[0]);
    }
    Core {
        value: k * v[0],
        grad: [k + v[0] * dk],
        sets,
    }
}

/// The luminosity must be above `L_sun` (the logarithm is above 0).
fn above_sun(s: &Settings, l: f64, name: &'static str) -> Result<(), Error> {
    if l > s.constants.solar_luminosity.value() * ERG_S_PER_W {
        Ok(())
    } else {
        Err(Error::OutOfRange { argument: name })
    }
}

fn check_set(ok: bool) -> Result<(), Error> {
    if ok {
        Ok(())
    } else {
        Err(Error::OutOfRange { argument: "set" })
    }
}

const LIM_BOL: [Limit; 1] = [above0("luminosity_bol_erg_s")];
const LIM_X: [Limit; 1] = [above0("luminosity_2_10_kev_erg_s")];

/// The correction `K(L) = L_bol / L(2-10 keV) = a (1 + (log10(L / L_sun) / b)^c)` as a function of the
/// bolometric luminosity (field `xray_correction_from_bol`).
///
/// Units: dimensionless; `luminosity_bol_erg_s` in erg/s, finite and above `L_sun` (the logarithm is above 0).
/// The 2-10 keV luminosity is the bolometric luminosity divided by the result. At the luminosity where
/// `log10(L / L_sun)` equals `b`, the result is `2 a`. The plain call gives no warning.
///
/// # Errors
/// `Error::OutOfRange` for a bad luminosity, setting or set.
///
/// ```
/// let k = ricemath_agn::bolometric::xray_bolometric_correction(1.0e45).unwrap();
/// assert!(k > 10.0 && k < 100.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/bolometric.md#xray_bolometric_correction`.
/// - Duras et al. 2020, Table 1, Eq. 2 (read directly).
pub fn xray_bolometric_correction(luminosity_bol_erg_s: f64) -> Result<f64, Error> {
    xray_bolometric_correction_with(&Settings::DEFAULT, luminosity_bol_erg_s)
}

/// `xray_bolometric_correction` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::{Settings, settings::LogPowerCorrection};
/// let mut s = Settings::DEFAULT;
/// s.xray_correction_from_bol = LogPowerCorrection::DURAS20_KX_LBOL_TYPE1;
/// let k = ricemath_agn::bolometric::xray_bolometric_correction_with(&s, 1.0e45).unwrap();
/// assert!(k > 10.0);
/// ```
///
/// # References
///
/// Same method and sources as `xray_bolometric_correction`.
pub fn xray_bolometric_correction_with(
    s: &Settings,
    luminosity_bol_erg_s: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    check_set(s.xray_correction_from_bol.is_valid())?;
    above_sun(s, luminosity_bol_erg_s, "luminosity_bol_erg_s")?;
    plain(
        &LIM_BOL,
        &[luminosity_bol_erg_s],
        |v| core_k(&s.xray_correction_from_bol, s, v),
        "luminosity_bol_erg_s",
    )
}

/// `xray_bolometric_correction` with a standard deviation of the luminosity and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::bolometric::xray_bolometric_correction_u(
///     &Settings::DEFAULT, Measured::new(1.0e45, 1.0e44).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `xray_bolometric_correction`.
pub fn xray_bolometric_correction_u(
    s: &Settings,
    luminosity_bol_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([luminosity_bol_erg_s]);
    Ok(xray_bolometric_correction_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `xray_bolometric_correction`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::bolometric::xray_bolometric_correction_propagate(
///     &Settings::DEFAULT, &[1.0e45], &[0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `xray_bolometric_correction`.
pub fn xray_bolometric_correction_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_settings(s)?;
    check_set(s.xray_correction_from_bol.is_valid())?;
    above_sun(s, values[0], "luminosity_bol_erg_s")?;
    let p = parts(
        &LIM_BOL,
        &[NO_RANGE; 1],
        values,
        std_devs,
        correlation,
        |v| core_k(&s.xray_correction_from_bol, s, v),
        "luminosity_bol_erg_s",
    )?;
    propagated(&p, "luminosity_bol_erg_s")
}

/// `xray_bolometric_correction` with the three parts of its uncertainty (the scatter part is
/// `ln(10)` times the result times `scatter`).
///
/// # Errors
/// `UncertainError` for a bad argument or standard deviation.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let b = ricemath_agn::bolometric::xray_bolometric_correction_budget(
///     &Settings::DEFAULT, Measured::exact(1.0e45)).unwrap();
/// assert!(b.scatter > 0.0 && b.total >= b.scatter);
/// ```
///
/// # References
///
/// Same method and sources as `xray_bolometric_correction`.
pub fn xray_bolometric_correction_budget(
    s: &Settings,
    luminosity_bol_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_settings(s)?;
    check_set(s.xray_correction_from_bol.is_valid())?;
    above_sun(s, luminosity_bol_erg_s.value(), "luminosity_bol_erg_s")?;
    let (v, u) = split([luminosity_bol_erg_s]);
    let p = parts(
        &LIM_BOL,
        &[NO_RANGE; 1],
        &v,
        &u,
        None,
        |x| core_k(&s.xray_correction_from_bol, s, x),
        "luminosity_bol_erg_s",
    )?;
    Ok(make_budget(
        &p,
        linear_scatter(p.value, s.xray_correction_from_bol.scatter),
    ))
}

/// The bolometric luminosity from the 2-10 keV luminosity: `K(L) L` with the field
/// `xray_correction_from_x` (the fit as a function of the X-ray luminosity, so no iteration is necessary).
///
/// Units: erg/s. `luminosity_2_10_kev_erg_s` is finite and above `L_sun`.
///
/// # Errors
/// `Error::OutOfRange` for a bad luminosity, setting or set.
///
/// ```
/// let l = ricemath_agn::bolometric::bolometric_luminosity_xray_erg_s(1.0e44).unwrap();
/// assert!(l > 1.0e45 && l < 1.0e46);
/// ```
///
/// # References
///
/// Method: `docs/methods/bolometric.md#bolometric_luminosity_xray_erg_s`.
/// - Duras et al. 2020, Table 1, Eq. 3 (read directly).
pub fn bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s: f64) -> Result<f64, Error> {
    bolometric_luminosity_xray_erg_s_with(&Settings::DEFAULT, luminosity_2_10_kev_erg_s)
}

/// `bolometric_luminosity_xray_erg_s` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let l = ricemath_agn::bolometric::bolometric_luminosity_xray_erg_s_with(&Settings::DEFAULT, 1.0e44).unwrap();
/// assert!(l > 1.0e44);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_xray_erg_s`.
pub fn bolometric_luminosity_xray_erg_s_with(
    s: &Settings,
    luminosity_2_10_kev_erg_s: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    check_set(s.xray_correction_from_x.is_valid())?;
    above_sun(s, luminosity_2_10_kev_erg_s, "luminosity_2_10_kev_erg_s")?;
    plain(
        &LIM_X,
        &[luminosity_2_10_kev_erg_s],
        |v| core_lx(&s.xray_correction_from_x, s, v),
        "luminosity_2_10_kev_erg_s",
    )
}

/// `bolometric_luminosity_xray_erg_s` with a standard deviation of the luminosity and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::bolometric::bolometric_luminosity_xray_erg_s_u(
///     &Settings::DEFAULT, Measured::new(1.0e44, 1.0e43).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_xray_erg_s`.
pub fn bolometric_luminosity_xray_erg_s_u(
    s: &Settings,
    luminosity_2_10_kev_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([luminosity_2_10_kev_erg_s]);
    Ok(bolometric_luminosity_xray_erg_s_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `bolometric_luminosity_xray_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::bolometric::bolometric_luminosity_xray_erg_s_propagate(
///     &Settings::DEFAULT, &[1.0e44], &[0.0], None).unwrap();
/// assert!(p.gradient[0] > 1.0);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_xray_erg_s`.
pub fn bolometric_luminosity_xray_erg_s_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_settings(s)?;
    check_set(s.xray_correction_from_x.is_valid())?;
    above_sun(s, values[0], "luminosity_2_10_kev_erg_s")?;
    let p = parts(
        &LIM_X,
        &[NO_RANGE; 1],
        values,
        std_devs,
        correlation,
        |v| core_lx(&s.xray_correction_from_x, s, v),
        "luminosity_2_10_kev_erg_s",
    )?;
    propagated(&p, "luminosity_2_10_kev_erg_s")
}

/// `bolometric_luminosity_xray_erg_s` with the three parts of its uncertainty (the scatter part is
/// `ln(10)` times the result times `scatter`).
///
/// # Errors
/// `UncertainError` for a bad argument or standard deviation.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let b = ricemath_agn::bolometric::bolometric_luminosity_xray_erg_s_budget(
///     &Settings::DEFAULT, Measured::exact(1.0e44)).unwrap();
/// assert!(b.scatter > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_xray_erg_s`.
pub fn bolometric_luminosity_xray_erg_s_budget(
    s: &Settings,
    luminosity_2_10_kev_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_settings(s)?;
    check_set(s.xray_correction_from_x.is_valid())?;
    above_sun(
        s,
        luminosity_2_10_kev_erg_s.value(),
        "luminosity_2_10_kev_erg_s",
    )?;
    let (v, u) = split([luminosity_2_10_kev_erg_s]);
    let p = parts(
        &LIM_X,
        &[NO_RANGE; 1],
        &v,
        &u,
        None,
        |x| core_lx(&s.xray_correction_from_x, s, x),
        "luminosity_2_10_kev_erg_s",
    )?;
    Ok(make_budget(
        &p,
        linear_scatter(p.value, s.xray_correction_from_x.scatter),
    ))
}

// ---------------------------------------------------------------- f: alpha_ox

fn core_alpha(s: &Settings, v: &[f64; 2]) -> Core<2> {
    let (c, e, h) = (
        s.constants.speed_of_light,
        s.constants.elementary_charge,
        s.constants.planck_constant,
    );
    // log10(nu_2keV / nu_2500) with nu_2keV = 2000 e / h and nu_2500 = c / (2500 Angstrom)
    let nu_x = EV_2000 * e.value() / h.value();
    let nu_o = c.value() / ANGSTROM_2500_M;
    let d = libm::log10(nu_x / nu_o);
    let value = libm::log10(v[1] / v[0]) / d;
    let mut sets = [NO_SET; 8];
    let k = -value / d / LN_10;
    sets[0] = (c.std_dev(), -k / c.value());
    sets[1] = (e.std_dev(), k / e.value());
    sets[2] = (h.std_dev(), -k / h.value());
    Core {
        value,
        grad: [-1.0 / (v[0] * LN_10 * d), 1.0 / (v[1] * LN_10 * d)],
        sets,
    }
}

const LIM_ALPHA: [Limit; 2] = [
    above0("luminosity_2500_erg_s_hz"),
    above0("luminosity_2_kev_erg_s_hz"),
];

/// The optical to X-ray slope `alpha_ox = log10(L_2keV / L_2500) / log10(nu_2keV / nu_2500)`, from the
/// luminosities for each Hz at 2500 Angstrom and at 2 keV in the rest frame.
///
/// Units: dimensionless; both luminosities in erg/s/Hz, finite and above 0. The frequencies are
/// `nu_2keV = 2000 e / h` and `nu_2500 = c / (2500 Angstrom)`, from the constants of the settings. The result is
/// negative when `L_2keV` is the smaller one. Some papers use the opposite sign. The result is 0 for two equal
/// luminosities and changes its sign when the two change places.
///
/// # Errors
/// `Error::OutOfRange` for a bad luminosity or a bad setting.
///
/// ```
/// let a = ricemath_agn::bolometric::alpha_ox(1.0e31, 1.0e26).unwrap();
/// assert!(a < 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/bolometric.md#alpha_ox`.
/// - No published source: derived.
pub fn alpha_ox(
    luminosity_2500_erg_s_hz: f64,
    luminosity_2_kev_erg_s_hz: f64,
) -> Result<f64, Error> {
    alpha_ox_with(
        &Settings::DEFAULT,
        luminosity_2500_erg_s_hz,
        luminosity_2_kev_erg_s_hz,
    )
}

/// `alpha_ox` with the settings of the caller (the constants).
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let a = ricemath_agn::bolometric::alpha_ox_with(&Settings::DEFAULT, 1.0e30, 1.0e30).unwrap();
/// assert_eq!(a, 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `alpha_ox`.
pub fn alpha_ox_with(
    s: &Settings,
    luminosity_2500_erg_s_hz: f64,
    luminosity_2_kev_erg_s_hz: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(
        &LIM_ALPHA,
        &[luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz],
        |v| core_alpha(s, v),
        "luminosity_2500_erg_s_hz",
    )
}

/// `alpha_ox` with a standard deviation of each luminosity and of the constants.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::bolometric::alpha_ox_u(
///     &Settings::DEFAULT, Measured::new(1.0e31, 1.0e30).unwrap(), Measured::exact(1.0e26)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `alpha_ox`.
pub fn alpha_ox_u(
    s: &Settings,
    luminosity_2500_erg_s_hz: Measured<f64>,
    luminosity_2_kev_erg_s_hz: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz]);
    Ok(alpha_ox_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `alpha_ox`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::bolometric::alpha_ox_propagate(
///     &Settings::DEFAULT, &[1.0e31, 1.0e26], &[0.0, 0.0], None).unwrap();
/// assert!(p.gradient[0] < 0.0 && p.gradient[1] > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `alpha_ox`.
pub fn alpha_ox_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_settings(s)?;
    let p = parts(
        &LIM_ALPHA,
        &[NO_RANGE; 2],
        values,
        std_devs,
        correlation,
        |v| core_alpha(s, v),
        "luminosity_2500_erg_s_hz",
    )?;
    propagated(&p, "luminosity_2500_erg_s_hz")
}

// ---------------------------------------------------------------- a: continuum correction

/// The band of a continuum bolometric correction.
///
/// ```
/// use ricemath_agn::bolometric::ContinuumBand;
/// assert_ne!(ContinuumBand::Angstrom5100, ContinuumBand::Angstrom3000);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContinuumBand {
    /// `lambda L_lambda` at 5100 Angstrom.
    Angstrom5100,
    /// `lambda L_lambda` at 3000 Angstrom.
    Angstrom3000,
    /// `lambda L_lambda` at 1350 Angstrom.
    Angstrom1350,
}

fn core_continuum(s: &Settings, band: ContinuumBand, v: &[f64; 1]) -> Core<1> {
    let c = &s.continuum_corrections;
    let f = match band {
        ContinuumBand::Angstrom5100 => c.factor_5100,
        ContinuumBand::Angstrom3000 => c.factor_3000,
        ContinuumBand::Angstrom1350 => c.factor_1350,
    };
    let mut sets = [NO_SET; 8];
    sets[0] = (f.std_dev(), v[0]);
    Core {
        value: f.value() * v[0],
        grad: [f.value()],
        sets,
    }
}

fn check_continuum(s: &Settings) -> Result<(), Error> {
    check_settings(s)?;
    check_set(s.continuum_corrections.is_valid())
}

/// The bolometric luminosity from `lambda L_lambda` of a band: the factor of the band times the luminosity.
///
/// Units: erg/s. `luminosity_erg_s` is finite and above 0. Uses the field `continuum_corrections`
/// (default `shen11_bc_dr7`; the source gives no uncertainty).
///
/// # Errors
/// `Error::OutOfRange` for a bad luminosity or bad settings.
///
/// ```
/// use ricemath_agn::bolometric::{bolometric_luminosity_continuum_erg_s, ContinuumBand};
/// let l = bolometric_luminosity_continuum_erg_s(ContinuumBand::Angstrom5100, 1.0e45).unwrap();
/// assert!((l / 9.26e45 - 1.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/bolometric.md#bolometric_luminosity_continuum_erg_s`.
/// - Shen et al. 2011, Section 4 (read directly).
pub fn bolometric_luminosity_continuum_erg_s(
    band: ContinuumBand,
    luminosity_erg_s: f64,
) -> Result<f64, Error> {
    bolometric_luminosity_continuum_erg_s_with(&Settings::DEFAULT, band, luminosity_erg_s)
}

/// `bolometric_luminosity_continuum_erg_s` with explicit settings.
///
/// # Errors
/// `Error::OutOfRange` for a bad luminosity or bad settings.
///
/// ```
/// use ricemath_agn::{bolometric::{bolometric_luminosity_continuum_erg_s_with, ContinuumBand}, Settings};
/// let l = bolometric_luminosity_continuum_erg_s_with(&Settings::DEFAULT, ContinuumBand::Angstrom1350, 1.0e45).unwrap();
/// assert!((l / 3.81e45 - 1.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_continuum_erg_s`.
pub fn bolometric_luminosity_continuum_erg_s_with(
    s: &Settings,
    band: ContinuumBand,
    luminosity_erg_s: f64,
) -> Result<f64, Error> {
    check_continuum(s)?;
    plain(
        &LIM_CONST,
        &[luminosity_erg_s],
        |v| core_continuum(s, band, v),
        "luminosity_erg_s",
    )
}

/// `bolometric_luminosity_continuum_erg_s` with a standard deviation of the luminosity and of the factor.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{bolometric::{bolometric_luminosity_continuum_erg_s_u, ContinuumBand}, Measured, Settings};
/// let r = bolometric_luminosity_continuum_erg_s_u(&Settings::DEFAULT, ContinuumBand::Angstrom3000,
///     Measured::new(1.0e45, 1.0e44).unwrap()).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_continuum_erg_s`.
pub fn bolometric_luminosity_continuum_erg_s_u(
    s: &Settings,
    band: ContinuumBand,
    luminosity_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([luminosity_erg_s]);
    Ok(bolometric_luminosity_continuum_erg_s_propagate(s, band, &v, &u, None)?.output)
}

/// The low-level form of `bolometric_luminosity_continuum_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{bolometric::{bolometric_luminosity_continuum_erg_s_propagate, ContinuumBand}, Settings};
/// let p = bolometric_luminosity_continuum_erg_s_propagate(&Settings::DEFAULT, ContinuumBand::Angstrom5100,
///     &[1.0e45], &[0.0], None).unwrap();
/// assert_eq!(p.gradient[0], 9.26);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_continuum_erg_s`.
pub fn bolometric_luminosity_continuum_erg_s_propagate(
    s: &Settings,
    band: ContinuumBand,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_continuum(s)?;
    let p = parts(
        &LIM_CONST,
        &[NO_RANGE; 1],
        values,
        std_devs,
        correlation,
        |v| core_continuum(s, band, v),
        "luminosity_erg_s",
    )?;
    propagated(&p, "luminosity_erg_s")
}

// ---------------------------------------------------------------- g, h: log-linear relations

pub(crate) fn core_loglin(r: &LogLinearRelation, v: &[f64; 1]) -> Core<1> {
    let dx = v[0] - r.log_reference_x.value();
    let m = r.slope.value();
    let mut sets = [NO_SET; 8];
    sets[0] = (r.intercept.std_dev(), 1.0);
    sets[1] = (r.slope.std_dev(), dx);
    sets[2] = (r.log_reference_x.std_dev(), -m);
    sets[3] = (r.log_reference_y.std_dev(), 1.0);
    Core {
        value: r.log_reference_y.value() + r.intercept.value() + m * dx,
        grad: [m],
        sets,
    }
}

const LIM_LOG_UV: [Limit; 1] = [any_finite("log_luminosity_2500_erg_s_hz")];

fn check_relation(s: &Settings, r: &LogLinearRelation) -> Result<(), Error> {
    check_settings(s)?;
    check_set(r.is_valid())
}

/// `log10` of the luminosity for each Hz at 2 keV (rest frame) from `log10` of that at 2500 Angstrom.
///
/// Units: `log10(erg/s/Hz)`. The argument is finite (any sign). Uses the relation of the field `lx_luv`
/// (default `lusso16_odr_g19`; also `lusso16_odr_g16`). The sources print no covariance of slope and
/// intercept: the library treats the two as independent, so the part of the uncertainty from the coefficients can be
/// much too large. To make the coefficients exact, set `lx_luv.intercept_sd` and `lx_luv.slope_sd` to 0.
///
/// # Errors
/// `Error::NotFinite`/`OutOfRange` for a bad argument or bad settings.
///
/// ```
/// use ricemath_agn::bolometric::log_luminosity_2_kev_erg_s_hz;
/// let y = log_luminosity_2_kev_erg_s_hz(30.5).unwrap();
/// assert!((y - (6.246 + 0.667 * 30.5)).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/bolometric.md#log_luminosity_2_kev_erg_s_hz`.
/// - Lusso and Risaliti 2016, Table 4 (read directly).
pub fn log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz: f64) -> Result<f64, Error> {
    log_luminosity_2_kev_erg_s_hz_with(&Settings::DEFAULT, log_luminosity_2500_erg_s_hz)
}

/// `log_luminosity_2_kev_erg_s_hz` with explicit settings.
///
/// # Errors
/// As `log_luminosity_2_kev_erg_s_hz`.
///
/// ```
/// use ricemath_agn::{bolometric::log_luminosity_2_kev_erg_s_hz_with, Settings};
/// let mut s = Settings::DEFAULT;
/// s.set_named("lx_luv", "lusso16_odr_g16").unwrap();
/// let y = log_luminosity_2_kev_erg_s_hz_with(&s, 30.0).unwrap();
/// assert!((y - (7.332 + 0.634 * 30.0)).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `log_luminosity_2_kev_erg_s_hz`.
pub fn log_luminosity_2_kev_erg_s_hz_with(s: &Settings, x: f64) -> Result<f64, Error> {
    check_relation(s, &s.lx_luv)?;
    plain(
        &LIM_LOG_UV,
        &[x],
        |v| core_loglin(&s.lx_luv, v),
        "log_luminosity_2_kev_erg_s_hz",
    )
}

/// `log_luminosity_2_kev_erg_s_hz` with a standard deviation of the argument and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{bolometric::log_luminosity_2_kev_erg_s_hz_u, Measured, Settings};
/// let r = log_luminosity_2_kev_erg_s_hz_u(&Settings::DEFAULT, Measured::new(30.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev > 0.1);
/// ```
///
/// # References
///
/// Same method and sources as `log_luminosity_2_kev_erg_s_hz`.
pub fn log_luminosity_2_kev_erg_s_hz_u(
    s: &Settings,
    x: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([x]);
    Ok(log_luminosity_2_kev_erg_s_hz_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `log_luminosity_2_kev_erg_s_hz`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{bolometric::log_luminosity_2_kev_erg_s_hz_propagate, Settings};
/// let p = log_luminosity_2_kev_erg_s_hz_propagate(&Settings::DEFAULT, &[30.0], &[0.0], None).unwrap();
/// assert_eq!(p.gradient[0], 0.667);
/// ```
///
/// # References
///
/// Same method and sources as `log_luminosity_2_kev_erg_s_hz`.
pub fn log_luminosity_2_kev_erg_s_hz_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_relation(s, &s.lx_luv)?;
    let p = parts(
        &LIM_LOG_UV,
        &[NO_RANGE; 1],
        values,
        std_devs,
        correlation,
        |v| core_loglin(&s.lx_luv, v),
        "log_luminosity_2_kev_erg_s_hz",
    )?;
    propagated(&p, "log_luminosity_2_kev_erg_s_hz")
}

/// `log_luminosity_2_kev_erg_s_hz` with the three parts of its uncertainty: the argument, the coefficients and
/// the scatter of the set (in dex, as the result is a logarithm).
///
/// # Errors
/// `UncertainError` for a bad argument or standard deviation.
///
/// ```
/// use ricemath_agn::{bolometric::log_luminosity_2_kev_erg_s_hz_budget, Measured, Settings};
/// let b = log_luminosity_2_kev_erg_s_hz_budget(&Settings::DEFAULT, Measured::exact(30.0)).unwrap();
/// assert_eq!(b.scatter, 0.24);
/// ```
///
/// # References
///
/// Same method and sources as `log_luminosity_2_kev_erg_s_hz`.
pub fn log_luminosity_2_kev_erg_s_hz_budget(
    s: &Settings,
    x: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_relation(s, &s.lx_luv)?;
    let (v, u) = split([x]);
    let p = parts(
        &LIM_LOG_UV,
        &[NO_RANGE; 1],
        &v,
        &u,
        None,
        |y| core_loglin(&s.lx_luv, y),
        "log_luminosity_2_kev_erg_s_hz",
    )?;
    Ok(make_budget(&p, s.lx_luv.scatter))
}

/// The expected `alpha_ox` (the sign of `alpha_ox`: negative when the X-ray is the weaker) from `log10` of the
/// luminosity for each Hz at 2500 Angstrom.
///
/// Units: none. The argument is finite (any sign). Uses the relation of the field `alpha_ox_luv` (default
/// `just07_alphaox_luv`; its `scatter` is 0: the source prints a dispersion for a part of the sample only).
/// [`alpha_ox`] minus this value is the X-ray excess of an object. The sources print no covariance of slope and
/// intercept: the library treats the two as independent, so the part of the uncertainty from the coefficients can
/// be much too large. To make the coefficients exact, set `alpha_ox_luv.intercept_sd` and `alpha_ox_luv.slope_sd` to 0.
///
/// # Errors
/// `Error::NotFinite`/`OutOfRange` for a bad argument or bad settings.
///
/// ```
/// use ricemath_agn::bolometric::alpha_ox_expected;
/// let a = alpha_ox_expected(30.5).unwrap();
/// assert!((a - (2.705 - 0.140 * 30.5)).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/bolometric.md#alpha_ox_expected`.
/// - Just et al. 2007, Eq. 3 (read directly).
pub fn alpha_ox_expected(log_luminosity_2500_erg_s_hz: f64) -> Result<f64, Error> {
    alpha_ox_expected_with(&Settings::DEFAULT, log_luminosity_2500_erg_s_hz)
}

/// `alpha_ox_expected` with explicit settings.
///
/// # Errors
/// As `alpha_ox_expected`.
///
/// ```
/// use ricemath_agn::{bolometric::alpha_ox_expected_with, Settings};
/// assert!(alpha_ox_expected_with(&Settings::DEFAULT, 31.0).unwrap() < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `alpha_ox_expected`.
pub fn alpha_ox_expected_with(s: &Settings, x: f64) -> Result<f64, Error> {
    check_relation(s, &s.alpha_ox_luv)?;
    plain(
        &LIM_LOG_UV,
        &[x],
        |v| core_loglin(&s.alpha_ox_luv, v),
        "alpha_ox_expected",
    )
}

/// `alpha_ox_expected` with a standard deviation of the argument and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{bolometric::alpha_ox_expected_u, Measured, Settings};
/// let r = alpha_ox_expected_u(&Settings::DEFAULT, Measured::new(30.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `alpha_ox_expected`.
pub fn alpha_ox_expected_u(
    s: &Settings,
    x: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([x]);
    Ok(alpha_ox_expected_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `alpha_ox_expected`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{bolometric::alpha_ox_expected_propagate, Settings};
/// let p = alpha_ox_expected_propagate(&Settings::DEFAULT, &[30.0], &[0.0], None).unwrap();
/// assert_eq!(p.gradient[0], -0.140);
/// ```
///
/// # References
///
/// Same method and sources as `alpha_ox_expected`.
pub fn alpha_ox_expected_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_relation(s, &s.alpha_ox_luv)?;
    let p = parts(
        &LIM_LOG_UV,
        &[NO_RANGE; 1],
        values,
        std_devs,
        correlation,
        |v| core_loglin(&s.alpha_ox_luv, v),
        "alpha_ox_expected",
    )?;
    propagated(&p, "alpha_ox_expected")
}

#[rustfmt::skip]
#[path = "generated/bolometric.rs"]
mod forms;
pub use forms::*;
