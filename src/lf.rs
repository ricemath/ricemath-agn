//! Luminosity function forms and estimators: the double power law, the bolometric quasar luminosity function,
//! the X-ray luminosity function with luminosity-dependent density evolution, the `1/Va` and the binned
//! estimators, and the IRAC AGN wedge.
//!
//! Units: luminosities are `log10` of erg/s (the name says so), absolute magnitudes are in mag, volumes in Mpc^3,
//! number densities in Mpc^-3 per dex or per mag. Redshift has no unit. The functions convert no cosmology: the
//! X-ray luminosity function is for a Hubble constant of 70 km/s/Mpc (the h70 of the paper), and the caller
//! computes accessible volumes with a cosmology library.
//!
//! | function | set or field | default |
//! |---|---|---|
//! | [`double_power_law_per_dex`], [`double_power_law_per_mag`], [`double_power_law_mag_parameters`] | none | none |
//! | [`bolometric_lf_per_dex_mpc3`] | `bolometric_lf` | `hopkins2007_full_fit_parameters` |
//! | [`xray_lf_per_dex_mpc3`] | `xray_lf` | `ueda2014_parameters` |
//! | [`one_over_va_density`], [`binned_density`] | none | none |
//! | [`irac_agn_selected`] | `irac_wedge` | `donley2012_irac_wedge` |
//!
//! Method notes (`read: none`, `locator: missing`): the double power law and its magnitude form follow from the
//! definition of the function per dex and per mag; the `1/Va` and the binned estimators follow from the
//! definition of a number density as a count over a volume; the trapezoid rule is the plain rule of numerical
//! integration. The coefficients of each set are treated as independent (the sources print no covariance), so
//! the part of the uncertainty that comes from the coefficients can be too large. To make them exact, set the
//! standard deviations of the coefficients to 0.
//!
//! The value of the X-ray function is continuous but its derivative is not at the cut-off redshifts and at the
//! luminosities `log_luminosity_a1` and `log_luminosity_a2`. When such a seam lies within 2 standard deviations
//! of an input, the `_u` and `_propagate` forms use the side with the larger standard deviation and give the
//! warning `near_limit`.

#![expect(
    clippy::indexing_slicing,
    clippy::similar_names,
    reason = "numeric code: the form of the formula"
)]

use crate::error::Error;
use crate::exact::ratio;
use crate::form_util::{prop_of, require, u_of};
use crate::settings::{BolometricLf, LddeLf, Settings};
use crate::uncertain::{
    Field, Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind,
};
use crate::virial::{
    Core, Limit, NO_SET, above0, any_finite, check_settings, finite, from0, plain,
};
use core::f64::consts::LN_10;

/// 0.4 as an exact fraction (the magnitude scale).
const MAG: f64 = ratio(2, 5);

/// Eight settings slots hold the variance of any number of coefficients: `terms` are
/// `(standard deviation, derivative)` pairs and the slot 0 holds their root sum of squares.
fn pack(terms: &[(f64, f64)]) -> [(f64, f64); 8] {
    let mut var = 0.0;
    for &(sd, d) in terms {
        var += (sd * d) * (sd * d);
    }
    let mut sets = [NO_SET; 8];
    sets[0] = (libm::sqrt(var), 1.0);
    sets
}

// ---------------------------------------------------------------- a: double power law per dex

/// `(value, d/dx, d/dphi, d/dg1, d/dg2)` of `phi / (r^g1 + r^g2)`, `r = 10^x`, computed without overflow.
fn dpl(x: f64, phi: f64, g1: f64, g2: f64) -> (f64, f64, f64, f64, f64) {
    let a1 = g1 * x * LN_10;
    let a2 = g2 * x * LN_10;
    let top = a1.max(a2);
    let e1 = libm::exp(a1 - top);
    let e2 = libm::exp(a2 - top);
    let s = e1 + e2;
    let v = phi * libm::exp(-top) / s;
    let (w1, w2) = (e1 / s, e2 / s);
    (
        v,
        -v * (g1 * w1 + g2 * w2) * LN_10,
        v / phi,
        -v * w1 * x * LN_10,
        -v * w2 * x * LN_10,
    )
}

fn core_dpl(v: &[f64; 5]) -> Core<5> {
    let (val, dx, dphi, dg1, dg2) = dpl(v[0] - v[1], v[2], v[3], v[4]);
    Core {
        value: val,
        grad: [dx, -dx, dphi, dg1, dg2],
        sets: [NO_SET; 8],
    }
}

const LIM_DPL: [Limit; 5] = [
    any_finite("log_luminosity"),
    any_finite("log_luminosity_star"),
    above0("phi_star"),
    any_finite("gamma_1"),
    any_finite("gamma_2"),
];

/// The double power law per dex: `phi_star / (r^gamma_1 + r^gamma_2)` with `r = 10^(log_luminosity -
/// log_luminosity_star)` (Eq. 11 of Shen et al. 2020 in the notation of the record `double_power_law_conventions`).
///
/// Units: the unit of `phi_star` (a number density per dex). The two luminosities have the same unit (`log10`);
/// only their difference counts. Range: each argument is finite and `phi_star` is above 0. A result too small
/// for `f64` is 0. No setting.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::lf::double_power_law_per_dex;
/// // at the break the value is phi_star / 2
/// let v = double_power_law_per_dex(44.0, 44.0, 1.0e-6, 0.5, 2.5).unwrap();
/// assert!((v - 0.5e-6).abs() < 1e-18);
/// ```
///
/// # References
///
/// Method: `docs/methods/lf.md#double_power_law_per_dex`.
/// - Shen et al. 2020, missing (not read).
pub fn double_power_law_per_dex(
    log_luminosity: f64,
    log_luminosity_star: f64,
    phi_star: f64,
    gamma_1: f64,
    gamma_2: f64,
) -> Result<f64, Error> {
    plain(
        &LIM_DPL,
        &[
            log_luminosity,
            log_luminosity_star,
            phi_star,
            gamma_1,
            gamma_2,
        ],
        core_dpl,
        "double_power_law_per_dex",
    )
}

/// `double_power_law_per_dex` with a standard deviation of each argument.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{lf::double_power_law_per_dex_u, Measured};
/// let m = Measured::exact;
/// let r = double_power_law_per_dex_u(m(44.0), m(44.0), Measured::new(1.0e-6, 1.0e-7).unwrap(), m(0.5), m(2.5)).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `double_power_law_per_dex`.
pub fn double_power_law_per_dex_u(
    log_luminosity: Measured<f64>,
    log_luminosity_star: Measured<f64>,
    phi_star: Measured<f64>,
    gamma_1: Measured<f64>,
    gamma_2: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    u_of(
        &LIM_DPL,
        [
            log_luminosity,
            log_luminosity_star,
            phi_star,
            gamma_1,
            gamma_2,
        ],
        core_dpl,
        "double_power_law_per_dex",
    )
}

/// The low-level form of `double_power_law_per_dex`: correlation and the gradient (order of the arguments).
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::lf::double_power_law_per_dex_propagate;
/// let p = double_power_law_per_dex_propagate(&[44.0, 44.0, 1.0, 0.5, 2.5], &[0.0; 5], None).unwrap();
/// assert!((p.gradient[2] - 0.5).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `double_power_law_per_dex`.
pub fn double_power_law_per_dex_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    prop_of(
        &LIM_DPL,
        values,
        std_devs,
        correlation,
        core_dpl,
        "double_power_law_per_dex",
    )
}

// ---------------------------------------------------------------- b: double power law per mag

fn core_mag(v: &[f64; 5]) -> Core<5> {
    let (mag, mag_star, phi, alpha, beta) = (v[0], v[1], v[2], v[3], v[4]);
    let d = mag - mag_star;
    let q = MAG * LN_10;
    let a1 = q * (alpha + 1.0) * d;
    let a2 = q * (beta + 1.0) * d;
    let top = a1.max(a2);
    let (e1, e2) = (libm::exp(a1 - top), libm::exp(a2 - top));
    let s = e1 + e2;
    let val = phi * libm::exp(-top) / s;
    let (w1, w2) = (e1 / s, e2 / s);
    let dd = -val * q * ((alpha + 1.0) * w1 + (beta + 1.0) * w2);
    Core {
        value: val,
        grad: [dd, -dd, val / phi, -val * w1 * q * d, -val * w2 * q * d],
        sets: [NO_SET; 8],
    }
}

const LIM_MAG: [Limit; 5] = [
    any_finite("absolute_magnitude"),
    any_finite("magnitude_star"),
    above0("phi_star_per_mag"),
    any_finite("alpha"),
    any_finite("beta"),
];

/// The double power law per magnitude: `phi_star_per_mag / (10^(0.4 (alpha+1) d) + 10^(0.4 (beta+1) d))`,
/// `d = absolute_magnitude - magnitude_star` (Eq. 13 of the record `double_power_law_conventions`).
///
/// Units: the unit of `phi_star_per_mag` (a number density per mag). Range: each argument is finite and
/// `phi_star_per_mag` is above 0. A result too small for `f64` is 0. No setting.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::lf::double_power_law_per_mag;
/// // at the break the value is phi_star_per_mag / 2
/// let v = double_power_law_per_mag(-26.0, -26.0, 2.0e-6, -1.5, -3.5).unwrap();
/// assert!((v - 1.0e-6).abs() < 1e-18);
/// ```
///
/// # References
///
/// Method: `docs/methods/lf.md#double_power_law_per_mag`.
/// - Shen et al. 2020, missing (not read).
pub fn double_power_law_per_mag(
    absolute_magnitude: f64,
    magnitude_star: f64,
    phi_star_per_mag: f64,
    alpha: f64,
    beta: f64,
) -> Result<f64, Error> {
    plain(
        &LIM_MAG,
        &[
            absolute_magnitude,
            magnitude_star,
            phi_star_per_mag,
            alpha,
            beta,
        ],
        core_mag,
        "double_power_law_per_mag",
    )
}

/// `double_power_law_per_mag` with a standard deviation of each argument.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{lf::double_power_law_per_mag_u, Measured};
/// let m = Measured::exact;
/// let r = double_power_law_per_mag_u(m(-26.0), m(-26.0), Measured::new(1.0e-6, 1.0e-7).unwrap(), m(-1.5), m(-3.5)).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `double_power_law_per_mag`.
pub fn double_power_law_per_mag_u(
    absolute_magnitude: Measured<f64>,
    magnitude_star: Measured<f64>,
    phi_star_per_mag: Measured<f64>,
    alpha: Measured<f64>,
    beta: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    u_of(
        &LIM_MAG,
        [
            absolute_magnitude,
            magnitude_star,
            phi_star_per_mag,
            alpha,
            beta,
        ],
        core_mag,
        "double_power_law_per_mag",
    )
}

/// The low-level form of `double_power_law_per_mag`: correlation and the gradient (order of the arguments).
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::lf::double_power_law_per_mag_propagate;
/// let p = double_power_law_per_mag_propagate(&[-26.0, -26.0, 1.0, -1.5, -3.5], &[0.0; 5], None).unwrap();
/// assert!((p.gradient[2] - 0.5).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `double_power_law_per_mag`.
pub fn double_power_law_per_mag_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    prop_of(
        &LIM_MAG,
        values,
        std_devs,
        correlation,
        core_mag,
        "double_power_law_per_mag",
    )
}

// ---------------------------------------------------------------- c: parameters of the magnitude form

/// The parameters of `double_power_law_per_mag`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagParameters {
    /// `phi_star_per_mag`: 0.4 times `phi_star_per_dex`.
    pub phi_star_per_mag: f64,
    /// `alpha`: `-(gamma_1 + 1)`.
    pub alpha: f64,
    /// `beta`: `-(gamma_2 + 1)`.
    pub beta: f64,
}

/// The same fields as `MagParameters`, each with a standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagParametersU {
    /// See `MagParameters::phi_star_per_mag`.
    pub phi_star_per_mag: Field<f64>,
    /// See `MagParameters::alpha`.
    pub alpha: Field<f64>,
    /// See `MagParameters::beta`.
    pub beta: Field<f64>,
}

/// The parameters of the magnitude form from those of the form per dex: `phi_star_per_mag = 0.4
/// phi_star_per_dex`, `alpha = -(gamma_1 + 1)`, `beta = -(gamma_2 + 1)`.
///
/// Range: `phi_star_per_dex` finite and above 0; the slopes finite. No setting. Forms: `name` and `name_u` only
/// (three outputs).
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::lf::double_power_law_mag_parameters;
/// let p = double_power_law_mag_parameters(1.0, 0.5, 2.5).unwrap();
/// assert_eq!((p.alpha, p.beta), (-1.5, -3.5));
/// assert!((p.phi_star_per_mag - 0.4).abs() < 1e-15);
/// ```
///
/// # References
///
/// Method: `docs/methods/lf.md#double_power_law_mag_parameters`.
/// - No published source: derived.
pub fn double_power_law_mag_parameters(
    phi_star_per_dex: f64,
    gamma_1: f64,
    gamma_2: f64,
) -> Result<MagParameters, Error> {
    let lim = [
        above0("phi_star_per_dex"),
        any_finite("gamma_1"),
        any_finite("gamma_2"),
    ];
    crate::virial::check_limits(&lim, &[phi_star_per_dex, gamma_1, gamma_2])?;
    Ok(MagParameters {
        phi_star_per_mag: MAG * phi_star_per_dex,
        alpha: -(gamma_1 + 1.0),
        beta: -(gamma_2 + 1.0),
    })
}

/// `double_power_law_mag_parameters` with a standard deviation of each argument.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{lf::double_power_law_mag_parameters_u, Measured};
/// let m = Measured::exact;
/// let p = double_power_law_mag_parameters_u(Measured::new(1.0, 0.1).unwrap(), m(0.5), m(2.5)).unwrap();
/// assert!((p.phi_star_per_mag.unwrap().std_dev - 0.04).abs() < 1e-15);
/// ```
///
/// # References
///
/// Same method and sources as `double_power_law_mag_parameters`.
pub fn double_power_law_mag_parameters_u(
    phi_star_per_dex: Measured<f64>,
    gamma_1: Measured<f64>,
    gamma_2: Measured<f64>,
) -> Result<MagParametersU, UncertainError> {
    let v = double_power_law_mag_parameters(
        phi_star_per_dex.value(),
        gamma_1.value(),
        gamma_2.value(),
    )?;
    for (m, name) in [
        (phi_star_per_dex, "phi_star_per_dex"),
        (gamma_1, "gamma_1"),
        (gamma_2, "gamma_2"),
    ] {
        if !(m.std_dev().is_finite() && m.std_dev() >= 0.0) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let field = |value: f64, std_dev: f64| -> Field<f64> {
        Ok(Uncertain {
            value,
            std_dev,
            warning: None,
        })
    };
    Ok(MagParametersU {
        phi_star_per_mag: field(v.phi_star_per_mag, MAG * phi_star_per_dex.std_dev()),
        alpha: field(v.alpha, gamma_1.std_dev()),
        beta: field(v.beta, gamma_2.std_dev()),
    })
}

// ---------------------------------------------------------------- d: bolometric luminosity function

fn check_bol(s: &Settings) -> Result<(), Error> {
    check_settings(s)?;
    require(s.bolometric_lf.is_valid(), "set")
}

fn core_bol(c: &BolometricLf, v: &[f64; 2]) -> Core<2> {
    let (logl, z) = (v[0], v[1]);
    let val = |m: Measured<f64>| m.value();
    let (l0, k1, k2, k3) = (
        val(c.log_luminosity_star_0),
        val(c.k_l1),
        val(c.k_l2),
        val(c.k_l3),
    );
    let (g10, kg1, g20) = (val(c.gamma_1_0), val(c.k_gamma_1), val(c.gamma_2_0));
    let (kg21, kg22) = (val(c.k_gamma_2_1), val(c.k_gamma_2_2));
    let (zref, unit) = (val(c.reference_redshift), val(c.luminosity_unit_erg_s));
    let xi = libm::log10((1.0 + z) / (1.0 + zref));
    let log_ls = l0 + xi * (k1 + xi * (k2 + xi * k3));
    let dls_dxi = k1 + xi * (2.0 * k2 + xi * 3.0 * k3);
    let p1 = libm::pow(10.0, kg1 * xi);
    let g1 = g10 * p1;
    let (e1, e2) = (libm::pow(10.0, kg21 * xi), libm::pow(10.0, kg22 * xi));
    let s = e1 + e2;
    let g2 = 2.0 * g20 / s;
    let phi = libm::pow(10.0, val(c.log_phi_star));
    let x = logl - libm::log10(unit) - log_ls;
    let (value, vx, vphi, vg1, vg2) = dpl(x, phi, g1, g2);
    let dg1_dxi = g1 * kg1 * LN_10;
    let dg2_dxi = -g2 * (e1 * kg21 + e2 * kg22) * LN_10 / s;
    let dv_dxi = -vx * dls_dxi + vg1 * dg1_dxi + vg2 * dg2_dxi;
    let dxi_dz = 1.0 / ((1.0 + z) * LN_10);
    let sd = |m: Measured<f64>| m.std_dev();
    let sets = pack(&[
        (sd(c.log_phi_star), vphi * phi * LN_10),
        (sd(c.log_luminosity_star_0), -vx),
        (sd(c.k_l1), -vx * xi),
        (sd(c.k_l2), -vx * xi * xi),
        (sd(c.k_l3), -vx * xi * xi * xi),
        (sd(c.gamma_1_0), vg1 * p1),
        (sd(c.k_gamma_1), vg1 * g1 * xi * LN_10),
        (sd(c.gamma_2_0), vg2 * 2.0 / s),
        (sd(c.k_gamma_2_1), -vg2 * g2 * e1 * xi * LN_10 / s),
        (sd(c.k_gamma_2_2), -vg2 * g2 * e2 * xi * LN_10 / s),
        (sd(c.reference_redshift), -dv_dxi / ((1.0 + zref) * LN_10)),
        (sd(c.luminosity_unit_erg_s), -vx / (unit * LN_10)),
    ]);
    Core {
        value,
        grad: [vx, dv_dxi * dxi_dz],
        sets,
    }
}

const LIM_BOL: [Limit; 2] = [any_finite("log_luminosity_bol_erg_s"), from0("redshift")];

/// The bolometric quasar luminosity function per dex per Mpc^3 (Hopkins, Richards & Hernquist 2007, record
/// `hopkins2007_bolometric_qlf_form`): the double power law of [`double_power_law_per_dex`] with
/// `phi_star = 10^log_phi_star` and with `L*`, `gamma_1` and `gamma_2` at the redshift:
/// `log L* = (log L*)_0 + kL1 xi + kL2 xi^2 + kL3 xi^3`, `xi = log10((1+z)/(1+z_ref))`,
/// `gamma_1 = (g1)_0 10^(kg1 xi)`, `gamma_2 = 2 (g2)_0 / (10^(kg2_1 xi) + 10^(kg2_2 xi))`. `L/L*` uses the
/// luminosity in units of `luminosity_unit_erg_s`.
///
/// Units: Mpc^-3 dex^-1. `log_luminosity_bol_erg_s` is finite (log10 of erg/s); `redshift` is 0 or more. Uses
/// the field `bolometric_lf` (default `hopkins2007_full_fit_parameters`, the "Full" column; a choice of the
/// library). The plain call reads the default settings; use `_u` for the standard deviation and warnings.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or bad settings; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::lf::{bolometric_lf_per_dex_mpc3, double_power_law_per_dex};
/// // at the reference redshift the coefficients are the `_0` ones
/// let v = bolometric_lf_per_dex_mpc3(46.0, 2.0).unwrap();
/// let lsun = (3.9e33_f64).log10();
/// let w = double_power_law_per_dex(46.0 - lsun, 13.036, 10f64.powf(-4.825), 0.417, 2.174).unwrap();
/// assert!((v / w - 1.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/lf.md#bolometric_lf_per_dex_mpc3`.
/// - Hopkins et al. 2007, Sections 4, 5 (form); Table 3 (parameters) (read directly).
pub fn bolometric_lf_per_dex_mpc3(
    log_luminosity_bol_erg_s: f64,
    redshift: f64,
) -> Result<f64, Error> {
    bolometric_lf_per_dex_mpc3_with(&Settings::DEFAULT, log_luminosity_bol_erg_s, redshift)
}

/// `bolometric_lf_per_dex_mpc3` with explicit settings.
///
/// # Errors
/// As `bolometric_lf_per_dex_mpc3`.
///
/// ```
/// use ricemath_agn::{lf::bolometric_lf_per_dex_mpc3_with, Settings};
/// let v = bolometric_lf_per_dex_mpc3_with(&Settings::DEFAULT, 45.0, 1.0).unwrap();
/// assert!(v > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_lf_per_dex_mpc3`.
pub fn bolometric_lf_per_dex_mpc3_with(
    s: &Settings,
    log_luminosity_bol_erg_s: f64,
    redshift: f64,
) -> Result<f64, Error> {
    check_bol(s)?;
    plain(
        &LIM_BOL,
        &[log_luminosity_bol_erg_s, redshift],
        |v| core_bol(&s.bolometric_lf, v),
        "bolometric_lf_per_dex_mpc3",
    )
}

/// `bolometric_lf_per_dex_mpc3` with a standard deviation of each argument and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{lf::bolometric_lf_per_dex_mpc3_u, Measured, Settings};
/// let r = bolometric_lf_per_dex_mpc3_u(&Settings::DEFAULT, Measured::exact(45.0), Measured::exact(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_lf_per_dex_mpc3`.
pub fn bolometric_lf_per_dex_mpc3_u(
    s: &Settings,
    log_luminosity_bol_erg_s: Measured<f64>,
    redshift: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    check_bol(s)?;
    u_of(
        &LIM_BOL,
        [log_luminosity_bol_erg_s, redshift],
        |v| core_bol(&s.bolometric_lf, v),
        "bolometric_lf_per_dex_mpc3",
    )
}

/// The low-level form of `bolometric_lf_per_dex_mpc3`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{lf::bolometric_lf_per_dex_mpc3_propagate, Settings};
/// let p = bolometric_lf_per_dex_mpc3_propagate(&Settings::DEFAULT, &[45.0, 1.0], &[0.0; 2], None).unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_lf_per_dex_mpc3`.
pub fn bolometric_lf_per_dex_mpc3_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_bol(s)?;
    prop_of(
        &LIM_BOL,
        values,
        std_devs,
        correlation,
        |v| core_bol(&s.bolometric_lf, v),
        "bolometric_lf_per_dex_mpc3",
    )
}

// ---------------------------------------------------------------- e: X-ray luminosity function (LDDE)

/// Which branch to use at each of the four seams: 0 the natural one, -1 the lower side, +1 the upper side.
/// Order: redshift against the first cut-off, redshift against the second, luminosity against `a1`, against `a2`.
type Force = [i8; 4];

fn cutoffs(c: &LddeLf, logl: f64, force: Force) -> (f64, f64, bool, bool) {
    let low1 = match force[2] {
        -1 => true,
        1 => false,
        _ => logl <= c.log_luminosity_a1.value(),
    };
    let low2 = match force[3] {
        -1 => true,
        1 => false,
        _ => logl <= c.log_luminosity_a2.value(),
    };
    let pw = |alpha: f64, la: f64| libm::exp(LN_10 * alpha * (logl - la));
    let zc1 = if low1 {
        c.redshift_1.value() * pw(c.alpha_1.value(), c.log_luminosity_a1.value())
    } else {
        c.redshift_1.value()
    };
    let zc2 = if low2 {
        c.redshift_2.value() * pw(c.alpha_2.value(), c.log_luminosity_a2.value())
    } else {
        c.redshift_2.value()
    };
    (zc1, zc2, low1, low2)
}

fn check_ldde_set(s: &Settings) -> Result<(), Error> {
    check_settings(s)?;
    require(s.xray_lf.is_valid(), "set")
}

/// The error for a bad setting when the first cut-off redshift is above the second one.
fn check_cutoffs(c: &LddeLf, logl: f64) -> Result<(), Error> {
    let (zc1, zc2, _, _) = cutoffs(c, logl, [0; 4]);
    require(zc1 <= zc2, "settings")
}

/// `ln e` and its partial derivatives `(z, p1, p2, p3, zc1, zc2)` for the branch `[below, above]`.
fn evolution(
    [p1, p2, p3]: [f64; 3],
    [zc1, zc2]: [f64; 2],
    z: f64,
    [b1, above2]: [bool; 2],
) -> (f64, f64, f64, f64, f64, f64, f64) {
    let l1z = libm::log1p(zc1);
    let (ln_e, dz, d1, d2, d3, dzc1, dzc2);
    if b1 {
        ln_e = p1 * libm::log1p(z);
        dz = p1 / (1.0 + z);
        d1 = libm::log1p(z);
        (d2, d3, dzc1, dzc2) = (0.0, 0.0, 0.0, 0.0);
    } else if !above2 {
        ln_e = p1 * l1z + p2 * (libm::log1p(z) - l1z);
        dz = p2 / (1.0 + z);
        d1 = l1z;
        d2 = libm::log1p(z) - l1z;
        d3 = 0.0;
        dzc1 = (p1 - p2) / (1.0 + zc1);
        dzc2 = 0.0;
    } else {
        let l2z = libm::log1p(zc2);
        ln_e = p1 * l1z + p2 * (l2z - l1z) + p3 * (libm::log1p(z) - l2z);
        dz = p3 / (1.0 + z);
        d1 = l1z;
        d2 = l2z - l1z;
        d3 = libm::log1p(z) - l2z;
        dzc1 = (p1 - p2) / (1.0 + zc1);
        dzc2 = (p2 - p3) / (1.0 + zc2);
    }
    (ln_e, dz, d1, d2, d3, dzc1, dzc2)
}

fn core_ldde(c: &LddeLf, v: &[f64; 2], force: Force) -> Core<2> {
    let (logl, z) = (v[0], v[1]);
    let val = |m: Measured<f64>| m.value();
    let x = logl - val(c.log_luminosity_star);
    let (v0, vx, _vphi, vg1, vg2) = dpl(x, val(c.density), val(c.gamma_1), val(c.gamma_2));
    let (zc1, zc2, low1, low2) = cutoffs(c, logl, force);
    let (p2, p3, beta1) = (val(c.p2), val(c.p3), val(c.beta_1));
    let p1 = val(c.p1) + beta1 * (logl - val(c.log_luminosity_p));
    let b1 = match force[0] {
        -1 => true,
        1 => false,
        _ => z <= zc1,
    };
    let above2 = match force[1] {
        -1 => false,
        1 => true,
        _ => z > zc2,
    };
    // ln e and its partial derivatives (z, p1, p2, p3, zc1, zc2)
    let (ln_e, dz, d1, d2, d3, dzc1, dzc2) = evolution([p1, p2, p3], [zc1, zc2], z, [b1, above2]);
    let e = libm::exp(ln_e);
    let value = v0 * e;
    let (a1, la1, z1) = (val(c.alpha_1), val(c.log_luminosity_a1), val(c.redshift_1));
    let (a2, la2, z2) = (val(c.alpha_2), val(c.log_luminosity_a2), val(c.redshift_2));
    let _ = (z1, z2);
    let pw1 = libm::exp(LN_10 * a1 * (logl - la1));
    let pw2 = libm::exp(LN_10 * a2 * (logl - la2));
    // derivatives of zc1 and zc2 with respect to logl and the coefficients
    let (dzc1_dl, dzc1_dz1, dzc1_da, dzc1_dla) = if low1 {
        (
            zc1 * a1 * LN_10,
            pw1,
            zc1 * (logl - la1) * LN_10,
            -zc1 * a1 * LN_10,
        )
    } else {
        (0.0, 1.0, 0.0, 0.0)
    };
    let (dzc2_dl, dzc2_dz2, dzc2_da, dzc2_dla) = if low2 {
        (
            zc2 * a2 * LN_10,
            pw2,
            zc2 * (logl - la2) * LN_10,
            -zc2 * a2 * LN_10,
        )
    } else {
        (0.0, 1.0, 0.0, 0.0)
    };
    let sd = |m: Measured<f64>| m.std_dev();
    let sets = pack(&[
        (sd(c.density), value / val(c.density)),
        (sd(c.log_luminosity_star), -vx * e),
        (sd(c.gamma_1), vg1 * e),
        (sd(c.gamma_2), vg2 * e),
        (sd(c.p1), value * d1),
        (sd(c.beta_1), value * d1 * (logl - val(c.log_luminosity_p))),
        (sd(c.p2), value * d2),
        (sd(c.p3), value * d3),
        (sd(c.log_luminosity_p), -value * d1 * beta1),
        (sd(c.redshift_1), value * dzc1 * dzc1_dz1),
        (sd(c.log_luminosity_a1), value * dzc1 * dzc1_dla),
        (sd(c.alpha_1), value * dzc1 * dzc1_da),
        (sd(c.redshift_2), value * dzc2 * dzc2_dz2),
        (sd(c.log_luminosity_a2), value * dzc2 * dzc2_dla),
        (sd(c.alpha_2), value * dzc2 * dzc2_da),
    ]);
    Core {
        value,
        grad: [
            vx * e + value * (d1 * beta1 + dzc1 * dzc1_dl + dzc2 * dzc2_dl),
            value * dz,
        ],
        sets,
    }
}

const LIM_X: [Limit; 2] = [
    any_finite("log_luminosity_2_10_kev_erg_s"),
    from0("redshift"),
];

/// The X-ray luminosity function per dex per Mpc^3 with luminosity-dependent density evolution (Ueda et al.
/// 2014, records `ueda2014_ldde_form` and `ueda2014_evolution_third_branch`): the double power law of
/// [`double_power_law_per_dex`] at redshift 0 times `e(z, L)`, with `e = (1+z)^p1` for `z <= zc1`,
/// `(1+zc1)^p1 ((1+z)/(1+zc1))^p2` for `zc1 < z <= zc2` and
/// `(1+zc1)^p1 ((1+zc2)/(1+zc1))^p2 ((1+z)/(1+zc2))^p3` above; `p1 = p1* + beta_1 (log L - log L_p)`;
/// each cut-off is `z* (L/La)^alpha` below `La` and `z*` above.
///
/// Units: Mpc^-3 dex^-1, for a Hubble constant of 70 km/s/Mpc (the h70 of the record). The function converts
/// nothing: the caller converts luminosity and volume to h70. `log_luminosity_2_10_kev_erg_s` is finite;
/// `redshift` is 0 or more. Uses the field `xray_lf` (default `ueda2014_parameters`, a choice of the library).
/// The value is continuous at the cut-off redshifts and at `log_luminosity_a1` and `log_luminosity_a2`; its
/// derivative is not (see the module text).
///
/// # Errors
/// `Error::OutOfRange` for a bad argument, bad settings, or a first cut-off redshift above the second one at
/// the given luminosity (argument `settings`); `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::lf::{double_power_law_per_dex, xray_lf_per_dex_mpc3};
/// // at redshift 0 the evolution factor is 1
/// let v = xray_lf_per_dex_mpc3(43.0, 0.0).unwrap();
/// let w = double_power_law_per_dex(43.0, 43.97, 2.91e-6, 0.96, 2.71).unwrap();
/// assert!((v / w - 1.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/lf.md#xray_lf_per_dex_mpc3`.
/// - Ueda et al. 2014, Eq. 14-19, Eq. 16; Table 4 (read directly).
pub fn xray_lf_per_dex_mpc3(
    log_luminosity_2_10_kev_erg_s: f64,
    redshift: f64,
) -> Result<f64, Error> {
    xray_lf_per_dex_mpc3_with(&Settings::DEFAULT, log_luminosity_2_10_kev_erg_s, redshift)
}

/// `xray_lf_per_dex_mpc3` with explicit settings.
///
/// # Errors
/// As `xray_lf_per_dex_mpc3`.
///
/// ```
/// use ricemath_agn::{lf::xray_lf_per_dex_mpc3_with, Settings};
/// let v = xray_lf_per_dex_mpc3_with(&Settings::DEFAULT, 44.0, 1.0).unwrap();
/// assert!(v > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `xray_lf_per_dex_mpc3`.
pub fn xray_lf_per_dex_mpc3_with(
    s: &Settings,
    log_luminosity_2_10_kev_erg_s: f64,
    redshift: f64,
) -> Result<f64, Error> {
    check_ldde_set(s)?;
    crate::virial::check_limits(&LIM_X, &[log_luminosity_2_10_kev_erg_s, redshift])?;
    check_cutoffs(&s.xray_lf, log_luminosity_2_10_kev_erg_s)?;
    finite(
        core_ldde(
            &s.xray_lf,
            &[log_luminosity_2_10_kev_erg_s, redshift],
            [0; 4],
        )
        .value,
        "xray_lf_per_dex_mpc3",
    )
}

/// `xray_lf_per_dex_mpc3` with a standard deviation of each argument and of the coefficients.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or setting; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{lf::xray_lf_per_dex_mpc3_u, Measured, Settings};
/// let r = xray_lf_per_dex_mpc3_u(&Settings::DEFAULT, Measured::exact(43.5), Measured::new(1.0, 0.1).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `xray_lf_per_dex_mpc3`.
pub fn xray_lf_per_dex_mpc3_u(
    s: &Settings,
    log_luminosity_2_10_kev_erg_s: Measured<f64>,
    redshift: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let v = [log_luminosity_2_10_kev_erg_s.value(), redshift.value()];
    let u = [log_luminosity_2_10_kev_erg_s.std_dev(), redshift.std_dev()];
    Ok(xray_lf_per_dex_mpc3_propagate(s, &v, &u, None)?.output)
}

/// The variance of the inputs and the coefficients of a `Core<2>` for the choice between sides of a seam.
fn core_variance(c: &Core<2>, sd: &[f64; 2], r: Option<&[[f64; 2]; 2]>) -> f64 {
    let mut var = 0.0;
    for i in 0..2 {
        for j in 0..2 {
            let rho = match r {
                Some(r) => r[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += c.grad[i] * c.grad[j] * sd[i] * sd[j] * rho;
        }
    }
    for &(s, d) in &c.sets {
        var += (s * d) * (s * d);
    }
    var
}

/// The low-level form of `xray_lf_per_dex_mpc3`: correlation and the gradient. A seam within 2 standard
/// deviations of an input gives the warning `near_limit` and the gradient of the side with the larger standard
/// deviation (the value is the same on both sides).
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::{lf::xray_lf_per_dex_mpc3_propagate, Settings};
/// let p = xray_lf_per_dex_mpc3_propagate(&Settings::DEFAULT, &[43.5, 1.0], &[0.0; 2], None).unwrap();
/// assert!(p.gradient[1].is_finite());
/// ```
///
/// # References
///
/// Same method and sources as `xray_lf_per_dex_mpc3`.
pub fn xray_lf_per_dex_mpc3_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_ldde_set(s)?;
    crate::virial::check_limits(&LIM_X, values)?;
    check_cutoffs(&s.xray_lf, values[0])?;
    let c = &s.xray_lf;
    let (logl, z) = (values[0], values[1]);
    let (zc1, zc2, _, _) = cutoffs(c, logl, [0; 4]);
    let (sl, sz) = (std_devs[0], std_devs[1]);
    let near = [
        sz > 0.0 && (z - zc1).abs() <= 2.0 * sz,
        sz > 0.0 && (z - zc2).abs() <= 2.0 * sz,
        sl > 0.0 && (logl - c.log_luminosity_a1.value()).abs() <= 2.0 * sl,
        sl > 0.0 && (logl - c.log_luminosity_a2.value()).abs() <= 2.0 * sl,
    ];
    let nominal = values;
    let any_near = near.iter().any(|&b| b);
    let seam_input = if near[0] || near[1] {
        "redshift"
    } else {
        "log_luminosity_2_10_kev_erg_s"
    };
    let core = |v: &[f64; 2]| -> Core<2> {
        let base = core_ldde(c, v, [0; 4]);
        if !any_near {
            return base;
        }
        let base_value = base.value;
        let mut best = base;
        let mut best_var = core_variance(&best, std_devs, correlation);
        for code in 0..81_u32 {
            let mut f = [0_i8; 4];
            let mut ok = true;
            let mut k = code;
            for i in 0..4 {
                let digit = (k % 3) as i8 - 1;
                k /= 3;
                if digit != 0 && !near[i] || digit == 0 && near[i] {
                    ok = false;
                }
                f[i] = digit;
            }
            if !ok {
                continue;
            }
            let cand = core_ldde(c, v, f);
            let var = core_variance(&cand, std_devs, correlation);
            if var > best_var {
                best_var = var;
                best = Core {
                    value: base_value,
                    grad: cand.grad,
                    sets: cand.sets,
                };
            }
        }
        best
    };
    let mut p = prop_of(
        &LIM_X,
        nominal,
        std_devs,
        correlation,
        core,
        "xray_lf_per_dex_mpc3",
    )?;
    if any_near && p.output.warning.is_none() {
        p.output.warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: seam_input,
        });
    }
    Ok(p)
}

// ---------------------------------------------------------------- f: 1/Va estimator

/// The `1/Va` estimator of one bin (Page & Carrera 2000, record `page2000_one_over_va`): value
/// `(1/bin_width) sum 1/Va`, standard deviation `(1/bin_width) sqrt(sum (1/Va)^2)`.
///
/// `accessible_volumes_mpc3` holds `Va` of each object of the bin: the volume in which the object can be
/// detected and stays in the redshift bin (the caller computes it with a cosmology library). `bin_width` is in
/// dex or in mag. Units: Mpc^-3 per dex or per mag. The Poisson error is a part of the result and the volumes
/// are exact, so there is only this form. Range: at least one volume; each volume and `bin_width` finite and
/// above 0.
///
/// # Errors
/// `Error::OutOfRange` naming the argument (an empty slice gives `accessible_volumes_mpc3`, because the
/// estimator gives no error for an empty bin); `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::lf::one_over_va_density;
/// let r = one_over_va_density(&[100.0; 4], 0.5).unwrap();
/// assert!((r.value - 4.0 / (100.0 * 0.5)).abs() < 1e-15);
/// assert!((r.std_dev - r.value / 2.0).abs() < 1e-15);
/// ```
///
/// # References
///
/// Method: `docs/methods/lf.md#one_over_va_density`.
/// - Page and Carrera 2000, Section 2.2, Eq. 7 (read directly).
pub fn one_over_va_density(
    accessible_volumes_mpc3: &[f64],
    bin_width: f64,
) -> Result<Uncertain<f64>, Error> {
    require(
        !accessible_volumes_mpc3.is_empty(),
        "accessible_volumes_mpc3",
    )?;
    require(bin_width.is_finite() && bin_width > 0.0, "bin_width")?;
    let mut top = 0.0_f64;
    let mut sum = 0.0;
    for &va in accessible_volumes_mpc3 {
        require(va.is_finite() && va > 0.0, "accessible_volumes_mpc3")?;
        let t = 1.0 / va;
        sum += t;
        top = top.max(t);
    }
    let mut sq = 0.0;
    for &va in accessible_volumes_mpc3 {
        let t = (1.0 / va) / top;
        sq += t * t;
    }
    let value = finite(sum / bin_width, "accessible_volumes_mpc3")?;
    let std_dev = finite(top * libm::sqrt(sq) / bin_width, "accessible_volumes_mpc3")?;
    Ok(Uncertain {
        value,
        std_dev,
        warning: None,
    })
}

// ---------------------------------------------------------------- g: binned estimator

/// The binned estimator (Page & Carrera 2000, record `page2000_binned_lf`): value `count / I`, standard
/// deviation `sqrt(count) / I`, where `I` is the integral over the bin of the accessible volume `V(L)` (the
/// volume from the lowest redshift of the bin to the highest redshift where an object of that `L` is detected;
/// 0 when it is never detected). `I` is computed with the trapezoid rule: `nodes[i]` is `log10 L` or the
/// absolute magnitude, from one edge of the bin to the other, and `accessible_volumes_mpc3[i]` is `V` there.
/// The rule is exact when `V` is linear between the nodes.
///
/// Range: the slices have the same length, at least 2; the nodes are finite and increase strictly; each volume
/// is finite and 0 or more; `I` is above 0; `count` is at least 1. The only form: the Poisson error is a part
/// of the result and the volumes are exact.
///
/// `sqrt(count)` is the Gaussian form of the Poisson error. For a small count the caller divides the limits of
/// the count (for example the Gehrels limits) by `I`. A count of 0 is an error: the density is then 0, and an
/// upper limit is the upper limit of the count divided by `I`.
///
/// # Errors
/// `Error::OutOfRange` naming the argument; `Error::NotFinite` for a result that is not finite.
///
/// ```
/// use ricemath_agn::lf::binned_density;
/// // V = 100 over a bin of width 0.5: I = 50
/// let r = binned_density(25, &[43.0, 43.5], &[100.0, 100.0]).unwrap();
/// assert!((r.value - 0.5).abs() < 1e-15);
/// assert!((r.std_dev - 0.1).abs() < 1e-15);
/// ```
///
/// # References
///
/// Method: `docs/methods/lf.md#binned_density`.
/// - Page and Carrera 2000, Eq. 5, 6 (read directly).
pub fn binned_density(
    count: u64,
    nodes: &[f64],
    accessible_volumes_mpc3: &[f64],
) -> Result<Uncertain<f64>, Error> {
    require(count >= 1, "count")?;
    require(
        nodes.len() >= 2 && nodes.len() == accessible_volumes_mpc3.len(),
        "nodes",
    )?;
    for (i, &x) in nodes.iter().enumerate() {
        require(x.is_finite() && (i == 0 || x > nodes[i - 1]), "nodes")?;
    }
    for &v in accessible_volumes_mpc3 {
        require(v.is_finite() && v >= 0.0, "accessible_volumes_mpc3")?;
    }
    let mut integral = 0.0;
    for i in 1..nodes.len() {
        integral += f64::midpoint(accessible_volumes_mpc3[i], accessible_volumes_mpc3[i - 1])
            * (nodes[i] - nodes[i - 1]);
    }
    require(
        integral.is_finite() && integral > 0.0,
        "accessible_volumes_mpc3",
    )?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "numeric code: the form of the formula"
    )]
    let n = count as f64;
    Ok(Uncertain {
        value: finite(n / integral, "count")?,
        std_dev: finite(libm::sqrt(n) / integral, "count")?,
        warning: None,
    })
}

// ---------------------------------------------------------------- h: IRAC wedge

/// The IRAC AGN wedge (Donley et al. 2012, record `donley2012_irac_wedge`): true when `x >= x_min`,
/// `y >= y_min`, `y >= slope x + offset_lower`, `y <= slope x + offset_upper`, and `f4.5 > f3.6`,
/// `f5.8 > f4.5`, `f8.0 > f5.8`, with `x = log10(f5.8/f3.6)` and `y = log10(f8.0/f4.5)`. Channels 1 to 4 are
/// 3.6, 4.5, 5.8 and 8.0 micrometres.
///
/// The four flux densities have one common unit (only ratios count). Range: each is finite and above 0. Uses
/// the field `irac_wedge` (default `donley2012_irac_wedge`). Forms: `name` and `name_with` only (the result is
/// a class).
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or bad settings.
///
/// ```
/// use ricemath_agn::lf::irac_agn_selected;
/// assert!(irac_agn_selected(1.0, 1.5, 2.5, 4.5).unwrap());
/// assert!(!irac_agn_selected(1.0, 1.0, 1.0, 1.0).unwrap());
/// ```
///
/// # References
///
/// Method: `docs/methods/lf.md#irac_agn_selected`.
/// - Donley et al. 2012, Eq. 1, 2 (read directly).
pub fn irac_agn_selected(
    flux_density_ch1: f64,
    flux_density_ch2: f64,
    flux_density_ch3: f64,
    flux_density_ch4: f64,
) -> Result<bool, Error> {
    irac_agn_selected_with(
        &Settings::DEFAULT,
        flux_density_ch1,
        flux_density_ch2,
        flux_density_ch3,
        flux_density_ch4,
    )
}

/// `irac_agn_selected` with explicit settings.
///
/// # Errors
/// As `irac_agn_selected`.
///
/// ```
/// use ricemath_agn::{lf::irac_agn_selected_with, Settings};
/// assert!(irac_agn_selected_with(&Settings::DEFAULT, 1.0, 1.5, 2.5, 4.5).unwrap());
/// ```
///
/// # References
///
/// Same method and sources as `irac_agn_selected`.
pub fn irac_agn_selected_with(
    s: &Settings,
    flux_density_ch1: f64,
    flux_density_ch2: f64,
    flux_density_ch3: f64,
    flux_density_ch4: f64,
) -> Result<bool, Error> {
    check_settings(s)?;
    require(s.irac_wedge.is_valid(), "set")?;
    for (v, name) in [
        (flux_density_ch1, "flux_density_ch1"),
        (flux_density_ch2, "flux_density_ch2"),
        (flux_density_ch3, "flux_density_ch3"),
        (flux_density_ch4, "flux_density_ch4"),
    ] {
        require(v.is_finite() && v > 0.0, name)?;
    }
    let w = &s.irac_wedge;
    let x = libm::log10(flux_density_ch3 / flux_density_ch1);
    let y = libm::log10(flux_density_ch4 / flux_density_ch2);
    let line = w.slope.value() * x;
    Ok(x >= w.x_min.value()
        && y >= w.y_min.value()
        && y >= line + w.offset_lower.value()
        && y <= line + w.offset_upper.value()
        && flux_density_ch2 > flux_density_ch1
        && flux_density_ch3 > flux_density_ch2
        && flux_density_ch4 > flux_density_ch3)
}

#[rustfmt::skip]
#[path = "generated/lf.rs"]
mod forms;
pub use forms::*;
