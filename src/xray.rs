//! X-ray relations: band ratios of a power law, the rest-frame luminosity and the 2-10 keV luminosity from the
//! mid-infrared.
//!
//! Units: fluxes in erg/s/cm^2, distances in Mpc (`1 Mpc = 1e6 parsec`, with `constants.parsec`), energies in
//! keV, luminosities in erg/s. A `log_` quantity is log10.
//!
//! | function | set or field | default |
//! |---|---|---|
//! | [`power_law_band_ratio`] | none | none |
//! | [`xray_luminosity_erg_s`] | `constants.parsec` | CODATA 2022 / IAU 2015 |
//! | [`log_luminosity_2_10_kev_from_mir_erg_s`] | `xray_mir` | `asmus15_x_from_mir` |
//!
//! Method notes (`read: none`, `locator: missing`): [`power_law_band_ratio`] and [`xray_luminosity_erg_s`]
//! follow from the definition of the energy flux of a photon spectrum `N(E)` proportional to `E^-G` and of the
//! luminosity distance, not from a paper or other code.
//!
//! The coefficients of the relation of [`log_luminosity_2_10_kev_from_mir_erg_s`] are treated as independent
//! (the source prints no covariance): the part of the uncertainty from the coefficients can be much too large.
//! To make the coefficients exact, set `xray_mir.intercept_sd` and `xray_mir.slope_sd` to 0.

#![expect(
    clippy::similar_names,
    reason = "numeric code: the form of the formula"
)]

use crate::bolometric::core_loglin;
use crate::error::Error;
use crate::exact::ratio;
use crate::form_util::{prop_of, require, u_of};
use crate::settings::Settings;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use crate::virial::{Core, Limit, NO_SET, above0, any_finite, check_settings, from0, plain};
use core::f64::consts::PI;

const PC_PER_MPC: f64 = ratio(1_000_000, 1); // exact: 1 Mpc = 1e6 parsec
const CM_PER_M: f64 = ratio(100, 1); // exact
/// Below this `|s ln(E2/E1)|` the series of the band integral is used.
const SERIES: f64 = ratio(2, 100); // exact: a numerical switch, not a physical number

// ---------------------------------------------------------------- a: band ratio

/// `expm1(x)/x` and its derivative, with a series for small `x`.
fn g_and_derivative(x: f64) -> (f64, f64) {
    if x.abs() < SERIES {
        let g = 1.0
            + x * (1.0 / 2.0
                + x * (1.0 / 6.0 + x * (1.0 / 24.0 + x * (1.0 / 120.0 + x * (1.0 / 720.0)))));
        let d = 1.0 / 2.0
            + x * (1.0 / 3.0
                + x * (1.0 / 8.0 + x * (1.0 / 30.0 + x * (1.0 / 144.0 + x * (1.0 / 840.0)))));
        (g, d)
    } else {
        let em = libm::expm1(x);
        (em / x, (x * libm::exp(x) - em) / (x * x))
    }
}

/// The band integral `I(E1, E2)` and its derivatives `(I, dI/dG, dI/dE1, dI/dE2)`.
fn band_integral(g: f64, e1: f64, e2: f64) -> (f64, f64, f64, f64) {
    let s = 2.0 - g;
    let l = libm::log(e2 / e1);
    let x = s * l;
    let (g0, g1) = g_and_derivative(x);
    let pow1 = libm::exp(s * libm::log(e1));
    let i = pow1 * l * g0;
    let di_ds = i * libm::log(e1) + pow1 * l * l * g1;
    (
        i,
        -di_ds,
        -libm::exp((s - 1.0) * libm::log(e1)),
        libm::exp((s - 1.0) * libm::log(e2)),
    )
}

fn core_ratio(v: &[f64; 5]) -> Core<5> {
    let (i_from, dg_from, d1_from, d2_from) = band_integral(v[0], v[1], v[2]);
    let (i_to, dg_to, d1_to, d2_to) = band_integral(v[0], v[3], v[4]);
    let r = i_to / i_from;
    Core {
        value: r,
        grad: [
            (dg_to - r * dg_from) / i_from,
            -r * d1_from / i_from,
            -r * d2_from / i_from,
            d1_to / i_from,
            d2_to / i_from,
        ],
        sets: [NO_SET; 8],
    }
}

const LIM_RATIO: [Limit; 5] = [
    any_finite("photon_index"),
    above0("from_low_kev"),
    above0("from_high_kev"),
    above0("to_low_kev"),
    above0("to_high_kev"),
];

fn check_bands(v: &[f64; 5]) -> Result<(), Error> {
    require(v[1] < v[2], "from_high_kev")?;
    require(v[3] < v[4], "to_high_kev")
}

/// The energy flux in the band "to" divided by the energy flux in the band "from", for a photon spectrum
/// `N(E)` proportional to `E^-G` with no absorption.
///
/// The energy flux in the band `E1` to `E2` is proportional to `(E2^(2-G) - E1^(2-G)) / (2-G)`, and to
/// `ln(E2/E1)` at `G = 2`. The value and all derivatives are smooth at `G = 2` (a series is used for small
/// `(2-G) ln(E2/E1)`). Units: none; the energies are in keV (only their ratios matter).
/// Range: `photon_index` finite; each energy finite and above 0; each band has low below high.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::xray::power_law_band_ratio;
/// // photon index 2: the ratio of the logarithms of the band widths
/// let r = power_law_band_ratio(2.0, 2.0, 10.0, 0.5, 2.0).unwrap();
/// assert!((r - (4.0_f64).ln() / (5.0_f64).ln()).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/xray.md#power_law_band_ratio`.
/// - No published source: derived.
pub fn power_law_band_ratio(
    photon_index: f64,
    from_low_kev: f64,
    from_high_kev: f64,
    to_low_kev: f64,
    to_high_kev: f64,
) -> Result<f64, Error> {
    let v = [
        photon_index,
        from_low_kev,
        from_high_kev,
        to_low_kev,
        to_high_kev,
    ];
    check_bands(&v)?;
    plain(&LIM_RATIO, &v, core_ratio, "power_law_band_ratio")
}

/// `power_law_band_ratio` with a standard deviation of each argument.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{xray::power_law_band_ratio_u, Measured};
/// let m = |v| Measured::exact(v);
/// let r = power_law_band_ratio_u(Measured::new(1.8, 0.1).unwrap(), m(2.0), m(10.0), m(0.5), m(2.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `power_law_band_ratio`.
pub fn power_law_band_ratio_u(
    photon_index: Measured<f64>,
    from_low_kev: Measured<f64>,
    from_high_kev: Measured<f64>,
    to_low_kev: Measured<f64>,
    to_high_kev: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let inputs = [
        photon_index,
        from_low_kev,
        from_high_kev,
        to_low_kev,
        to_high_kev,
    ];
    let v = inputs.map(|m| m.value());
    check_bands(&v)?;
    u_of(&LIM_RATIO, inputs, core_ratio, "power_law_band_ratio")
}

/// The low-level form of `power_law_band_ratio`: correlation and the gradient (order of the arguments).
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::xray::power_law_band_ratio_propagate;
/// let p = power_law_band_ratio_propagate(&[2.0, 2.0, 10.0, 0.5, 2.0], &[0.0; 5], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # References
///
/// Same method and sources as `power_law_band_ratio`.
pub fn power_law_band_ratio_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    check_bands(values)?;
    prop_of(
        &LIM_RATIO,
        values,
        std_devs,
        correlation,
        core_ratio,
        "power_law_band_ratio",
    )
}

// ---------------------------------------------------------------- b: luminosity

fn core_lum(s: &Settings, v: &[f64; 4]) -> Core<4> {
    let (f, d, z, g) = (v[0], v[1], v[2], v[3]);
    let parsec = s.constants.parsec;
    let d_cm = d * PC_PER_MPC * parsec.value() * CM_PER_M;
    let k = libm::pow(1.0 + z, g - 2.0);
    let value = 4.0 * PI * d_cm * d_cm * f * k;
    let mut sets = [NO_SET; 8];
    sets[0] = (parsec.std_dev(), 2.0 * value / parsec.value());
    Core {
        value,
        grad: [
            value / f,
            2.0 * value / d,
            (g - 2.0) * value / (1.0 + z),
            value * libm::log1p(z),
        ],
        sets,
    }
}

const LIM_LUM: [Limit; 4] = [
    above0("flux_erg_s_cm2"),
    above0("luminosity_distance_mpc"),
    from0("redshift"),
    any_finite("photon_index"),
];

/// The rest-frame luminosity in the same band limits as the observed flux: `4 pi D^2 F (1+z)^(G-2)`.
///
/// Units: erg/s. `D` is in cm (`D_Mpc` times 1e6 times `constants.parsec` times 100). `flux_erg_s_cm2` and
/// `luminosity_distance_mpc` are finite and above 0; `redshift` is 0 or above; `photon_index` is finite. At
/// photon index 2 the result does not depend on the redshift. The plain call reads the default settings.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::xray::xray_luminosity_erg_s;
/// let l = xray_luminosity_erg_s(1.0e-12, 100.0, 0.0, 1.8).unwrap();
/// assert!((l / 1.196e42 - 1.0).abs() < 1e-3);
/// ```
///
/// # References
///
/// Method: `docs/methods/xray.md#xray_luminosity_erg_s`.
/// - No published source: derived.
pub fn xray_luminosity_erg_s(
    flux_erg_s_cm2: f64,
    luminosity_distance_mpc: f64,
    redshift: f64,
    photon_index: f64,
) -> Result<f64, Error> {
    xray_luminosity_erg_s_with(
        &Settings::DEFAULT,
        flux_erg_s_cm2,
        luminosity_distance_mpc,
        redshift,
        photon_index,
    )
}

/// `xray_luminosity_erg_s` with explicit settings (the constant `parsec`).
///
/// # Errors
/// As `xray_luminosity_erg_s`.
///
/// ```
/// use ricemath_agn::{xray::xray_luminosity_erg_s_with, Settings};
/// let l = xray_luminosity_erg_s_with(&Settings::DEFAULT, 1.0e-12, 100.0, 0.5, 2.0).unwrap();
/// assert!(l > 1.0e42);
/// ```
///
/// # References
///
/// Same method and sources as `xray_luminosity_erg_s`.
pub fn xray_luminosity_erg_s_with(
    s: &Settings,
    flux_erg_s_cm2: f64,
    luminosity_distance_mpc: f64,
    redshift: f64,
    photon_index: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(
        &LIM_LUM,
        &[
            flux_erg_s_cm2,
            luminosity_distance_mpc,
            redshift,
            photon_index,
        ],
        |v| core_lum(s, v),
        "xray_luminosity_erg_s",
    )
}

/// `xray_luminosity_erg_s` with a standard deviation of each argument and of `parsec`.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{xray::xray_luminosity_erg_s_u, Measured, Settings};
/// let m = |v| Measured::exact(v);
/// let r = xray_luminosity_erg_s_u(&Settings::DEFAULT, Measured::new(1.0e-12, 1.0e-13).unwrap(), m(100.0), m(0.0), m(2.0)).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `xray_luminosity_erg_s`.
pub fn xray_luminosity_erg_s_u(
    s: &Settings,
    flux_erg_s_cm2: Measured<f64>,
    luminosity_distance_mpc: Measured<f64>,
    redshift: Measured<f64>,
    photon_index: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_settings(s)?;
    u_of(
        &LIM_LUM,
        [
            flux_erg_s_cm2,
            luminosity_distance_mpc,
            redshift,
            photon_index,
        ],
        |v| core_lum(s, v),
        "xray_luminosity_erg_s",
    )
}

/// The low-level form of `xray_luminosity_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{xray::xray_luminosity_erg_s_propagate, Settings};
/// let p = xray_luminosity_erg_s_propagate(&Settings::DEFAULT, &[1.0e-12, 100.0, 0.0, 2.0], &[0.0; 4], None).unwrap();
/// assert!((p.gradient[1] * 100.0 / p.output.value - 2.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `xray_luminosity_erg_s`.
pub fn xray_luminosity_erg_s_propagate(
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
        "xray_luminosity_erg_s",
    )
}

// ---------------------------------------------------------------- c: X-ray from mid-infrared

const LIM_MIR: [Limit; 1] = [any_finite("log_luminosity_12um_erg_s")];

fn check_relation(s: &Settings) -> Result<(), Error> {
    check_settings(s)?;
    require(s.xray_mir.is_valid(), "set")
}

/// `log10` of the intrinsic 2-10 keV luminosity from `log10` of the nuclear `nu L_nu` at 12 micrometres.
///
/// Units: `log10(erg/s)`. The argument is finite (any sign). Uses the relation of the field `xray_mir`
/// (default `asmus15_x_from_mir`, the predictor of the paper). The inverse of this line is not the fit for the
/// other direction (the fit of the 12 micrometre luminosity from the X-ray luminosity has other coefficients).
/// The sources print no covariance of slope and intercept: the library treats the two as independent, so the
/// part of the uncertainty from the coefficients can be much too large. To make the coefficients exact, set
/// `xray_mir.intercept_sd` and `xray_mir.slope_sd` to 0. The `scatter` of the set is 0: the record gives no number.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or bad settings; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::xray::log_luminosity_2_10_kev_from_mir_erg_s;
/// let y = log_luminosity_2_10_kev_from_mir_erg_s(43.0).unwrap();
/// assert!((y - 42.68).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/xray.md#log_luminosity_2_10_kev_from_mir_erg_s`.
/// - Asmus et al. 2015, Eq. 2 (read directly).
pub fn log_luminosity_2_10_kev_from_mir_erg_s(
    log_luminosity_12um_erg_s: f64,
) -> Result<f64, Error> {
    log_luminosity_2_10_kev_from_mir_erg_s_with(&Settings::DEFAULT, log_luminosity_12um_erg_s)
}

/// `log_luminosity_2_10_kev_from_mir_erg_s` with explicit settings.
///
/// # Errors
/// As `log_luminosity_2_10_kev_from_mir_erg_s`.
///
/// ```
/// use ricemath_agn::{xray::log_luminosity_2_10_kev_from_mir_erg_s_with, Settings};
/// let y = log_luminosity_2_10_kev_from_mir_erg_s_with(&Settings::DEFAULT, 44.0).unwrap();
/// assert!((y - (42.68 + 0.95)).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `log_luminosity_2_10_kev_from_mir_erg_s`.
pub fn log_luminosity_2_10_kev_from_mir_erg_s_with(s: &Settings, x: f64) -> Result<f64, Error> {
    check_relation(s)?;
    plain(
        &LIM_MIR,
        &[x],
        |v| core_loglin(&s.xray_mir, v),
        "log_luminosity_2_10_kev_from_mir_erg_s",
    )
}

/// `log_luminosity_2_10_kev_from_mir_erg_s` with a standard deviation of the argument and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{xray::log_luminosity_2_10_kev_from_mir_erg_s_u, Measured, Settings};
/// let r = log_luminosity_2_10_kev_from_mir_erg_s_u(&Settings::DEFAULT, Measured::new(43.5, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev > 0.09);
/// ```
///
/// # References
///
/// Same method and sources as `log_luminosity_2_10_kev_from_mir_erg_s`.
pub fn log_luminosity_2_10_kev_from_mir_erg_s_u(
    s: &Settings,
    x: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_relation(s)?;
    u_of(
        &LIM_MIR,
        [x],
        |v| core_loglin(&s.xray_mir, v),
        "log_luminosity_2_10_kev_from_mir_erg_s",
    )
}

/// The low-level form of `log_luminosity_2_10_kev_from_mir_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{xray::log_luminosity_2_10_kev_from_mir_erg_s_propagate, Settings};
/// let p = log_luminosity_2_10_kev_from_mir_erg_s_propagate(&Settings::DEFAULT, &[43.0], &[0.0], None).unwrap();
/// assert_eq!(p.gradient[0], 0.95);
/// ```
///
/// # References
///
/// Same method and sources as `log_luminosity_2_10_kev_from_mir_erg_s`.
pub fn log_luminosity_2_10_kev_from_mir_erg_s_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_relation(s)?;
    prop_of(
        &LIM_MIR,
        values,
        std_devs,
        correlation,
        |v| core_loglin(&s.xray_mir, v),
        "log_luminosity_2_10_kev_from_mir_erg_s",
    )
}

#[rustfmt::skip]
#[path = "generated/xray.rs"]
mod forms;
pub use forms::*;
