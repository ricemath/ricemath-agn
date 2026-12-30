//! Radio luminosity and loudness, the fundamental plane of black hole activity and the jet (cavity) power.
//!
//! Units: flux densities in Jy, distances in Mpc (`1 Mpc = 1e6 parsec`, with `constants.parsec`), frequencies in
//! GHz, luminosities in W/Hz or erg/s. A `log_` quantity is log10.
//!
//! | function | set or field | default |
//! |---|---|---|
//! | [`radio_luminosity_w_hz`] | `constants.parsec` | CODATA 2022 / IAU 2015 |
//! | [`radio_loudness`] | `radio_loudness_frequency_ghz` | 5 (exact) |
//! | [`log_radio_core_luminosity_erg_s`] | `fundamental_plane_radio` | `merloni03_fundamental_plane` |
//! | [`log_mass_msun_from_fundamental_plane`] | `fundamental_plane_mass` | `gultekin19_mass_predictor` |
//! | [`log_cavity_power_erg_s`] | `&LogLinearRelation` (argument) | none |
//!
//! Method notes (`read: none`, `locator: missing`): [`radio_luminosity_w_hz`] follows from the definition of
//! the luminosity distance and the K correction of a power law `S_nu` proportional to `nu^alpha`, not from a
//! paper or other code.
//!
//! The records of the three relations give no covariance of the coefficients. The library treats the
//! coefficients as independent, so the part of the uncertainty from the coefficients can be much too large. To
//! make the coefficients exact, set their standard deviations to 0 (for example
//! `fundamental_plane_radio.intercept_sd`).
//!
//! In the `_budget` forms the scatter is in dex, as the results are logarithms.

#![expect(
    clippy::many_single_char_names,
    reason = "numeric code: the form of the formula"
)]

use crate::bolometric::core_loglin;
use crate::error::Error;
use crate::exact::ratio;
use crate::form_util::{budget_of, prop_of, require, u_of};
use crate::settings::{LogLinearRelation, LogPlaneRelation, Settings};
use crate::uncertain::{Budget, Measured, Propagated, Uncertain, UncertainError};
use crate::virial::{Core, Limit, NO_SET, above0, any_finite, check_settings, from0, plain};
use core::f64::consts::PI;

const M_PER_MPC: f64 = ratio(1_000_000, 1); // exact: 1 Mpc = 1e6 parsec (the parsec is in metres)
const JY_NUM: f64 = ratio(1, 10_000_000_000_000); // exact: 1e-13; two factors give 1 Jy in W/m^2/Hz

// ---------------------------------------------------------------- d: radio luminosity

fn core_lum(s: &Settings, v: &[f64; 4]) -> Core<4> {
    let (f, d, z, a) = (v[0], v[1], v[2], v[3]);
    let parsec = s.constants.parsec;
    let d_m = d * M_PER_MPC * parsec.value();
    let k = libm::pow(1.0 + z, -(1.0 + a));
    let value = 4.0 * PI * d_m * d_m * (f * JY_NUM * JY_NUM) * k;
    let mut sets = [NO_SET; 8];
    sets[0] = (parsec.std_dev(), 2.0 * value / parsec.value());
    Core {
        value,
        grad: [
            value / f,
            2.0 * value / d,
            -(1.0 + a) * value / (1.0 + z),
            -value * libm::log1p(z),
        ],
        sets,
    }
}

const LIM_LUM: [Limit; 4] = [
    above0("flux_density_jy"),
    above0("luminosity_distance_mpc"),
    from0("redshift"),
    any_finite("spectral_index"),
];

/// The monochromatic radio luminosity `4 pi D^2 S (1+z)^-(1+alpha)` for `S_nu` proportional to `nu^alpha`.
///
/// Units: W/Hz. `1 Jy = 1e-26 W m^-2 Hz^-1`; `D` is in m (`D_Mpc` times 1e6 times `constants.parsec`). The result
/// is the luminosity for each Hz at the rest-frame frequency that is equal to the observed frequency. Some papers
/// use the opposite sign of `alpha` (`S_nu` proportional to `nu^-alpha`): give `-alpha` then. To get `nu L_nu` in
/// erg/s, multiply by the frequency in Hz and by 1e7; `log_radio_core_luminosity_erg_s` and the other functions
/// of this module take it as log10. Range: `flux_density_jy` and `luminosity_distance_mpc` finite and above 0;
/// `redshift` 0 or above; `spectral_index` finite. At `alpha = -1` the result does not depend on the redshift.
/// The plain call reads the default settings.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::radio::radio_luminosity_w_hz;
/// let l = radio_luminosity_w_hz(1.0, 100.0, 0.0, -0.7).unwrap();
/// assert!((l / 1.196e24 - 1.0).abs() < 1e-3);
/// ```
///
/// # References
///
/// Method: `docs/methods/radio.md#radio_luminosity_w_hz`.
/// - No published source: derived.
pub fn radio_luminosity_w_hz(
    flux_density_jy: f64,
    luminosity_distance_mpc: f64,
    redshift: f64,
    spectral_index: f64,
) -> Result<f64, Error> {
    radio_luminosity_w_hz_with(
        &Settings::DEFAULT,
        flux_density_jy,
        luminosity_distance_mpc,
        redshift,
        spectral_index,
    )
}

/// `radio_luminosity_w_hz` with explicit settings (the constant `parsec`).
///
/// # Errors
/// As `radio_luminosity_w_hz`.
///
/// ```
/// use ricemath_agn::{radio::radio_luminosity_w_hz_with, Settings};
/// let l = radio_luminosity_w_hz_with(&Settings::DEFAULT, 1.0, 100.0, 0.5, -1.0).unwrap();
/// assert!(l > 1.0e24);
/// ```
///
/// # References
///
/// Same method and sources as `radio_luminosity_w_hz`.
pub fn radio_luminosity_w_hz_with(
    s: &Settings,
    flux_density_jy: f64,
    luminosity_distance_mpc: f64,
    redshift: f64,
    spectral_index: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(
        &LIM_LUM,
        &[
            flux_density_jy,
            luminosity_distance_mpc,
            redshift,
            spectral_index,
        ],
        |v| core_lum(s, v),
        "radio_luminosity_w_hz",
    )
}

/// `radio_luminosity_w_hz` with a standard deviation of each argument and of `parsec`.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{radio::radio_luminosity_w_hz_u, Measured, Settings};
/// let m = |v| Measured::exact(v);
/// let r = radio_luminosity_w_hz_u(&Settings::DEFAULT, Measured::new(1.0, 0.1).unwrap(), m(100.0), m(0.0), m(-0.7)).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `radio_luminosity_w_hz`.
pub fn radio_luminosity_w_hz_u(
    s: &Settings,
    flux_density_jy: Measured<f64>,
    luminosity_distance_mpc: Measured<f64>,
    redshift: Measured<f64>,
    spectral_index: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_settings(s)?;
    u_of(
        &LIM_LUM,
        [
            flux_density_jy,
            luminosity_distance_mpc,
            redshift,
            spectral_index,
        ],
        |v| core_lum(s, v),
        "radio_luminosity_w_hz",
    )
}

/// The low-level form of `radio_luminosity_w_hz`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{radio::radio_luminosity_w_hz_propagate, Settings};
/// let p = radio_luminosity_w_hz_propagate(&Settings::DEFAULT, &[1.0, 100.0, 0.0, -1.0], &[0.0; 4], None).unwrap();
/// assert!((p.gradient[0] - p.output.value).abs() < 1e-9 * p.output.value);
/// ```
///
/// # References
///
/// Same method and sources as `radio_luminosity_w_hz`.
pub fn radio_luminosity_w_hz_propagate(
    s: &Settings,
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    check_settings(s)?;
    prop_of(
        &LIM_LUM,
        values,
        std_devs,
        correlation,
        |v| core_lum(s, v),
        "radio_luminosity_w_hz",
    )
}

// ---------------------------------------------------------------- e: radio loudness

fn core_loud(s: &Settings, v: &[f64; 5]) -> Core<5> {
    let (sr, nu, z, a, s25) = (v[0], v[1], v[2], v[3], v[4]);
    let nu_r = s.radio_loudness_frequency_ghz;
    let q = nu_r.value() / ((1.0 + z) * nu);
    let value = sr * libm::pow(q, a) / s25;
    let mut sets = [NO_SET; 8];
    sets[0] = (nu_r.std_dev(), a * value / nu_r.value());
    Core {
        value,
        grad: [
            value / sr,
            -a * value / nu,
            -a * value / (1.0 + z),
            value * libm::log(q),
            -value / s25,
        ],
        sets,
    }
}

const LIM_LOUD: [Limit; 5] = [
    above0("flux_density_radio_jy"),
    above0("frequency_ghz"),
    from0("redshift"),
    any_finite("spectral_index"),
    above0("flux_density_2500_jy"),
];

/// The radio loudness `R = f(6 cm) / f(2500 Angstrom)` of rest-frame flux densities.
///
/// The radio part is `S (nu_R / ((1+z) nu))^alpha`, with `nu_R` the setting `radio_loudness_frequency_ghz`
/// (default 5 GHz, that is 6 cm) and `nu` the observed frequency `frequency_ghz`. The last argument is the
/// observed flux density at the wavelength `2500 (1+z)` Angstrom. The factor `(1+z)` of the two rest-frame flux
/// densities cancels. Units: none (the two flux densities are in the same unit). Range: each flux density and
/// the frequency finite and above 0; `redshift` 0 or above; `spectral_index` finite. At `alpha = 0` the result
/// is the plain ratio of the two flux densities. The plain call reads the default settings.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::radio::radio_loudness;
/// let r = radio_loudness(0.01, 1.4, 1.0, 0.0, 0.001).unwrap();
/// assert!((r - 10.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/radio.md#radio_loudness`.
/// - Jiang et al. 2007, missing (not read).
pub fn radio_loudness(
    flux_density_radio_jy: f64,
    frequency_ghz: f64,
    redshift: f64,
    spectral_index: f64,
    flux_density_2500_jy: f64,
) -> Result<f64, Error> {
    radio_loudness_with(
        &Settings::DEFAULT,
        flux_density_radio_jy,
        frequency_ghz,
        redshift,
        spectral_index,
        flux_density_2500_jy,
    )
}

/// `radio_loudness` with explicit settings (the frequency `radio_loudness_frequency_ghz`).
///
/// # Errors
/// As `radio_loudness`.
///
/// ```
/// use ricemath_agn::{radio::radio_loudness_with, Settings};
/// let r = radio_loudness_with(&Settings::DEFAULT, 0.01, 5.0, 0.0, -0.5, 0.001).unwrap();
/// assert!((r - 10.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `radio_loudness`.
pub fn radio_loudness_with(
    s: &Settings,
    flux_density_radio_jy: f64,
    frequency_ghz: f64,
    redshift: f64,
    spectral_index: f64,
    flux_density_2500_jy: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(
        &LIM_LOUD,
        &[
            flux_density_radio_jy,
            frequency_ghz,
            redshift,
            spectral_index,
            flux_density_2500_jy,
        ],
        |v| core_loud(s, v),
        "radio_loudness",
    )
}

/// `radio_loudness` with a standard deviation of each argument and of the setting.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{radio::radio_loudness_u, Measured, Settings};
/// let m = |v| Measured::exact(v);
/// let r = radio_loudness_u(&Settings::DEFAULT, Measured::new(0.01, 0.001).unwrap(), m(5.0), m(0.0), m(0.0), m(0.001)).unwrap();
/// assert!((r.std_dev - 1.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// Same method and sources as `radio_loudness`.
pub fn radio_loudness_u(
    s: &Settings,
    flux_density_radio_jy: Measured<f64>,
    frequency_ghz: Measured<f64>,
    redshift: Measured<f64>,
    spectral_index: Measured<f64>,
    flux_density_2500_jy: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_settings(s)?;
    u_of(
        &LIM_LOUD,
        [
            flux_density_radio_jy,
            frequency_ghz,
            redshift,
            spectral_index,
            flux_density_2500_jy,
        ],
        |v| core_loud(s, v),
        "radio_loudness",
    )
}

/// The low-level form of `radio_loudness`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{radio::radio_loudness_propagate, Settings};
/// let p = radio_loudness_propagate(&Settings::DEFAULT, &[0.01, 5.0, 0.0, 0.0, 0.001], &[0.0; 5], None).unwrap();
/// assert!((p.gradient[0] - 1000.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// Same method and sources as `radio_loudness`.
pub fn radio_loudness_propagate(
    s: &Settings,
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    check_settings(s)?;
    prop_of(
        &LIM_LOUD,
        values,
        std_devs,
        correlation,
        |v| core_loud(s, v),
        "radio_loudness",
    )
}

// ---------------------------------------------------------------- f, g: planes

fn core_plane(r: &LogPlaneRelation, v: &[f64; 2]) -> Core<2> {
    let d1 = v[0] - r.log_reference_1.value();
    let d2 = v[1] - r.log_reference_2.value();
    let (m1, m2) = (r.slope_1.value(), r.slope_2.value());
    let mut sets = [NO_SET; 8];
    sets[0] = (r.intercept.std_dev(), 1.0);
    sets[1] = (r.slope_1.std_dev(), d1);
    sets[2] = (r.slope_2.std_dev(), d2);
    sets[3] = (r.log_reference_1.std_dev(), -m1);
    sets[4] = (r.log_reference_2.std_dev(), -m2);
    sets[5] = (r.log_reference_y.std_dev(), 1.0);
    Core {
        value: r.log_reference_y.value() + r.intercept.value() + m1 * d1 + m2 * d2,
        grad: [m1, m2],
        sets,
    }
}

fn check_plane(s: &Settings, r: &LogPlaneRelation) -> Result<(), Error> {
    check_settings(s)?;
    require(r.is_valid(), "set")
}

const LIM_CORE: [Limit; 2] = [
    any_finite("log_luminosity_2_10_kev_erg_s"),
    any_finite("log_mass_msun"),
];

/// `log10` of `nu L_nu` of the radio core at 5 GHz from `log10` of the 2-10 keV luminosity and of the mass.
///
/// Units: `log10(erg/s)`; the mass is `log10(M / Msun)`. The arguments are finite (any sign). Uses the relation
/// of the field `fundamental_plane_radio` (default `merloni03_fundamental_plane`). The record gives no
/// covariance of the coefficients: the library treats them as independent, so the part of the uncertainty from
/// the coefficients can be much too large. To make the coefficients exact, set
/// `fundamental_plane_radio.intercept_sd`, `.slope_1_sd` and `.slope_2_sd` to 0.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or bad settings; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::radio::log_radio_core_luminosity_erg_s;
/// let y = log_radio_core_luminosity_erg_s(43.0, 8.0).unwrap();
/// assert!((y - (7.33 + 0.60 * 43.0 + 0.78 * 8.0)).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/radio.md#log_radio_core_luminosity_erg_s`.
/// - Merloni et al. 2003, Eq. 5 (read directly).
pub fn log_radio_core_luminosity_erg_s(
    log_luminosity_2_10_kev_erg_s: f64,
    log_mass_msun: f64,
) -> Result<f64, Error> {
    log_radio_core_luminosity_erg_s_with(
        &Settings::DEFAULT,
        log_luminosity_2_10_kev_erg_s,
        log_mass_msun,
    )
}

/// `log_radio_core_luminosity_erg_s` with explicit settings.
///
/// # Errors
/// As `log_radio_core_luminosity_erg_s`.
///
/// ```
/// use ricemath_agn::{radio::log_radio_core_luminosity_erg_s_with, Settings};
/// let y = log_radio_core_luminosity_erg_s_with(&Settings::DEFAULT, 0.0, 0.0).unwrap();
/// assert!((y - 7.33).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `log_radio_core_luminosity_erg_s`.
pub fn log_radio_core_luminosity_erg_s_with(
    s: &Settings,
    log_luminosity_2_10_kev_erg_s: f64,
    log_mass_msun: f64,
) -> Result<f64, Error> {
    check_plane(s, &s.fundamental_plane_radio)?;
    plain(
        &LIM_CORE,
        &[log_luminosity_2_10_kev_erg_s, log_mass_msun],
        |v| core_plane(&s.fundamental_plane_radio, v),
        "log_radio_core_luminosity_erg_s",
    )
}

/// `log_radio_core_luminosity_erg_s` with a standard deviation of each argument and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{radio::log_radio_core_luminosity_erg_s_u, Measured, Settings};
/// let r = log_radio_core_luminosity_erg_s_u(&Settings::DEFAULT, Measured::new(43.0, 0.1).unwrap(), Measured::exact(8.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `log_radio_core_luminosity_erg_s`.
pub fn log_radio_core_luminosity_erg_s_u(
    s: &Settings,
    log_luminosity_2_10_kev_erg_s: Measured<f64>,
    log_mass_msun: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_plane(s, &s.fundamental_plane_radio)?;
    u_of(
        &LIM_CORE,
        [log_luminosity_2_10_kev_erg_s, log_mass_msun],
        |v| core_plane(&s.fundamental_plane_radio, v),
        "log_radio_core_luminosity_erg_s",
    )
}

/// The low-level form of `log_radio_core_luminosity_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{radio::log_radio_core_luminosity_erg_s_propagate, Settings};
/// let p = log_radio_core_luminosity_erg_s_propagate(&Settings::DEFAULT, &[43.0, 8.0], &[0.0; 2], None).unwrap();
/// assert_eq!(p.gradient, [0.60, 0.78]);
/// ```
///
/// # References
///
/// Same method and sources as `log_radio_core_luminosity_erg_s`.
pub fn log_radio_core_luminosity_erg_s_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_plane(s, &s.fundamental_plane_radio)?;
    prop_of(
        &LIM_CORE,
        values,
        std_devs,
        correlation,
        |v| core_plane(&s.fundamental_plane_radio, v),
        "log_radio_core_luminosity_erg_s",
    )
}

/// `log_radio_core_luminosity_erg_s` with the three parts of its uncertainty: the arguments, the coefficients
/// and the scatter of the set (0.88 dex for the default).
///
/// # Errors
/// `UncertainError` for a bad argument or standard deviation.
///
/// ```
/// use ricemath_agn::{radio::log_radio_core_luminosity_erg_s_budget, Measured, Settings};
/// let b = log_radio_core_luminosity_erg_s_budget(&Settings::DEFAULT, Measured::exact(43.0), Measured::exact(8.0)).unwrap();
/// assert_eq!(b.scatter, 0.88);
/// ```
///
/// # References
///
/// Same method and sources as `log_radio_core_luminosity_erg_s`.
pub fn log_radio_core_luminosity_erg_s_budget(
    s: &Settings,
    log_luminosity_2_10_kev_erg_s: Measured<f64>,
    log_mass_msun: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_plane(s, &s.fundamental_plane_radio)?;
    budget_of(
        &LIM_CORE,
        [log_luminosity_2_10_kev_erg_s, log_mass_msun],
        |v| core_plane(&s.fundamental_plane_radio, v),
        s.fundamental_plane_radio.scatter,
        "log_radio_core_luminosity_erg_s",
    )
}

const LIM_MASS: [Limit; 2] = [
    any_finite("log_radio_core_luminosity_erg_s"),
    any_finite("log_luminosity_2_10_kev_erg_s"),
];

/// `log10(M / Msun)` from `log10` of `nu L_nu` of the radio core at 5 GHz and of the 2-10 keV luminosity.
///
/// Units: `log10(Msun)`. The arguments are finite (any sign). Uses the relation of the field
/// `fundamental_plane_mass` (default `gultekin19_mass_predictor`). This is a fit with the mass as the
/// dependent variable: it is not the inverse of `log_radio_core_luminosity_erg_s`. The record gives no
/// covariance of the coefficients: the library treats them as independent, so the part of the uncertainty from
/// the coefficients can be much too large. To make the coefficients exact, set
/// `fundamental_plane_mass.intercept_sd`, `.slope_1_sd` and `.slope_2_sd` to 0.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or bad settings; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::radio::log_mass_msun_from_fundamental_plane;
/// let y = log_mass_msun_from_fundamental_plane(38.0, 40.0).unwrap();
/// assert!((y - 8.55).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/radio.md#log_mass_msun_from_fundamental_plane`.
/// - Gültekin et al. 2019, Eq. 8 (read directly).
pub fn log_mass_msun_from_fundamental_plane(
    log_radio_core_luminosity_erg_s: f64,
    log_luminosity_2_10_kev_erg_s: f64,
) -> Result<f64, Error> {
    log_mass_msun_from_fundamental_plane_with(
        &Settings::DEFAULT,
        log_radio_core_luminosity_erg_s,
        log_luminosity_2_10_kev_erg_s,
    )
}

/// `log_mass_msun_from_fundamental_plane` with explicit settings.
///
/// # Errors
/// As `log_mass_msun_from_fundamental_plane`.
///
/// ```
/// use ricemath_agn::{radio::log_mass_msun_from_fundamental_plane_with, Settings};
/// let y = log_mass_msun_from_fundamental_plane_with(&Settings::DEFAULT, 39.0, 40.0).unwrap();
/// assert!((y - (8.55 + 1.09)).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `log_mass_msun_from_fundamental_plane`.
pub fn log_mass_msun_from_fundamental_plane_with(
    s: &Settings,
    log_radio_core_luminosity_erg_s: f64,
    log_luminosity_2_10_kev_erg_s: f64,
) -> Result<f64, Error> {
    check_plane(s, &s.fundamental_plane_mass)?;
    plain(
        &LIM_MASS,
        &[
            log_radio_core_luminosity_erg_s,
            log_luminosity_2_10_kev_erg_s,
        ],
        |v| core_plane(&s.fundamental_plane_mass, v),
        "log_mass_msun_from_fundamental_plane",
    )
}

/// `log_mass_msun_from_fundamental_plane` with a standard deviation of each argument and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{radio::log_mass_msun_from_fundamental_plane_u, Measured, Settings};
/// let r = log_mass_msun_from_fundamental_plane_u(&Settings::DEFAULT, Measured::new(38.0, 0.1).unwrap(), Measured::exact(40.0)).unwrap();
/// assert!(r.std_dev > 0.22);
/// ```
///
/// # References
///
/// Same method and sources as `log_mass_msun_from_fundamental_plane`.
pub fn log_mass_msun_from_fundamental_plane_u(
    s: &Settings,
    log_radio_core_luminosity_erg_s: Measured<f64>,
    log_luminosity_2_10_kev_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_plane(s, &s.fundamental_plane_mass)?;
    u_of(
        &LIM_MASS,
        [
            log_radio_core_luminosity_erg_s,
            log_luminosity_2_10_kev_erg_s,
        ],
        |v| core_plane(&s.fundamental_plane_mass, v),
        "log_mass_msun_from_fundamental_plane",
    )
}

/// The low-level form of `log_mass_msun_from_fundamental_plane`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{radio::log_mass_msun_from_fundamental_plane_propagate, Settings};
/// let p = log_mass_msun_from_fundamental_plane_propagate(&Settings::DEFAULT, &[38.0, 40.0], &[0.0; 2], None).unwrap();
/// assert_eq!(p.gradient, [1.09, -0.59]);
/// ```
///
/// # References
///
/// Same method and sources as `log_mass_msun_from_fundamental_plane`.
pub fn log_mass_msun_from_fundamental_plane_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_plane(s, &s.fundamental_plane_mass)?;
    prop_of(
        &LIM_MASS,
        values,
        std_devs,
        correlation,
        |v| core_plane(&s.fundamental_plane_mass, v),
        "log_mass_msun_from_fundamental_plane",
    )
}

/// `log_mass_msun_from_fundamental_plane` with the three parts of its uncertainty: the arguments, the
/// coefficients and the scatter of the set (`exp(-0.04)` dex for the default).
///
/// # Errors
/// `UncertainError` for a bad argument or standard deviation.
///
/// ```
/// use ricemath_agn::{radio::log_mass_msun_from_fundamental_plane_budget, Measured, Settings};
/// let b = log_mass_msun_from_fundamental_plane_budget(&Settings::DEFAULT, Measured::exact(38.0), Measured::exact(40.0)).unwrap();
/// assert!((b.scatter - (-0.04_f64).exp()).abs() < 1e-15);
/// ```
///
/// # References
///
/// Same method and sources as `log_mass_msun_from_fundamental_plane`.
pub fn log_mass_msun_from_fundamental_plane_budget(
    s: &Settings,
    log_radio_core_luminosity_erg_s: Measured<f64>,
    log_luminosity_2_10_kev_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_plane(s, &s.fundamental_plane_mass)?;
    budget_of(
        &LIM_MASS,
        [
            log_radio_core_luminosity_erg_s,
            log_luminosity_2_10_kev_erg_s,
        ],
        |v| core_plane(&s.fundamental_plane_mass, v),
        s.fundamental_plane_mass.scatter,
        "log_mass_msun_from_fundamental_plane",
    )
}

// ---------------------------------------------------------------- h: cavity power

const LIM_CAVITY: [Limit; 1] = [any_finite("log_radio_luminosity_erg_s")];

/// `log10` of the mechanical (cavity) power from `log10` of the radio `nu P_nu` of the total source.
///
/// Units: `log10(erg/s)`. The argument is finite (any sign). The set is an argument, because the radio band is
/// part of the question: `nu P_nu` of the total source at 1.4 GHz (`cavagnolo10_14`) or at 200 to 400 MHz
/// (`cavagnolo10_200_400`). The function reads no settings; the call with the field `cavity_power_radio` is
/// `log_cavity_power_erg_s(&settings.cavity_power_radio, x)`. The record gives no covariance of slope and
/// intercept: the library treats them as independent, so the part of the uncertainty from the coefficients can
/// be much too large. To make the coefficients exact, set the standard deviations of the set to 0.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or a bad set; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::{radio::log_cavity_power_erg_s, Settings};
/// let s = Settings::DEFAULT;
/// let y = log_cavity_power_erg_s(&s.cavity_power_radio, 40.0).unwrap();
/// assert!((y - 43.91).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/radio.md#log_cavity_power_erg_s`.
/// - Cavagnolo et al. 2010, Eq. 1, 2 (read directly).
pub fn log_cavity_power_erg_s(
    set: &LogLinearRelation,
    log_radio_luminosity_erg_s: f64,
) -> Result<f64, Error> {
    require(set.is_valid(), "set")?;
    plain(
        &LIM_CAVITY,
        &[log_radio_luminosity_erg_s],
        |v| core_loglin(set, v),
        "log_cavity_power_erg_s",
    )
}

/// `log_cavity_power_erg_s` with a standard deviation of the argument and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or set; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{radio::log_cavity_power_erg_s_u, settings::LogLinearRelation, Measured};
/// let r = log_cavity_power_erg_s_u(&LogLinearRelation::CAVAGNOLO10_14, Measured::new(41.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev > 0.1);
/// ```
///
/// # References
///
/// Same method and sources as `log_cavity_power_erg_s`.
pub fn log_cavity_power_erg_s_u(
    set: &LogLinearRelation,
    log_radio_luminosity_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    require(set.is_valid(), "set")?;
    u_of(
        &LIM_CAVITY,
        [log_radio_luminosity_erg_s],
        |v| core_loglin(set, v),
        "log_cavity_power_erg_s",
    )
}

/// The low-level form of `log_cavity_power_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, set, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{radio::log_cavity_power_erg_s_propagate, settings::LogLinearRelation};
/// let p = log_cavity_power_erg_s_propagate(&LogLinearRelation::CAVAGNOLO10_14, &[41.0], &[0.0], None).unwrap();
/// assert_eq!(p.gradient[0], 0.75);
/// ```
///
/// # References
///
/// Same method and sources as `log_cavity_power_erg_s`.
pub fn log_cavity_power_erg_s_propagate(
    set: &LogLinearRelation,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    require(set.is_valid(), "set")?;
    prop_of(
        &LIM_CAVITY,
        values,
        std_devs,
        correlation,
        |v| core_loglin(set, v),
        "log_cavity_power_erg_s",
    )
}

/// `log_cavity_power_erg_s` with the three parts of its uncertainty: the argument, the coefficients and the
/// scatter of the set (0.78 dex at 1.4 GHz, 0.61 dex at 200 to 400 MHz).
///
/// # Errors
/// `UncertainError` for a bad argument, set or standard deviation.
///
/// ```
/// use ricemath_agn::{radio::log_cavity_power_erg_s_budget, settings::LogLinearRelation, Measured};
/// let b = log_cavity_power_erg_s_budget(&LogLinearRelation::CAVAGNOLO10_200_400, Measured::exact(41.0)).unwrap();
/// assert_eq!(b.scatter, 0.61);
/// ```
///
/// # References
///
/// Same method and sources as `log_cavity_power_erg_s`.
pub fn log_cavity_power_erg_s_budget(
    set: &LogLinearRelation,
    log_radio_luminosity_erg_s: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    require(set.is_valid(), "set")?;
    budget_of(
        &LIM_CAVITY,
        [log_radio_luminosity_erg_s],
        |v| core_loglin(set, v),
        set.scatter,
        "log_cavity_power_erg_s",
    )
}
