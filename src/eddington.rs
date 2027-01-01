//! Eddington luminosity, accretion rate and black hole growth.
//!
//! Units: masses in solar masses, luminosities in erg/s, rates in solar masses per Julian year,
//! times in years, opacities in cm^2 per gram. Each number that a paper chose is a setting
//! (`spec/settings.md`). Each function has the forms of `spec/uncertainty.md` section 2:
//! `name`, `name_with`, `name_u` and `name_propagate`.
//!
//! `accretion_rate_thin_disc_msun_yr` uses the calibration set of `Settings::thin_disc_rate`;
//! `dimensionless_accretion_rate_thin_disc` uses `Settings::thin_disc_dimensionless_rate`.
//!
//! Method notes (`read: none`, `locator: missing` for the derived functions): the derived forms
//! follow from the definitions in the text of each function, not from a paper or from other code.

// The core functions share one signature (`CoreFn<N>`), so a one-element array is passed by reference.
#![expect(
    clippy::indexing_slicing,
    clippy::trivially_copy_pass_by_ref,
    clippy::needless_range_loop,
    reason = "numeric code: the form of the formula"
)]

use crate::error::Error;
use crate::settings::{Settings, ThinDiscRate};
use crate::uncertain::{
    Budget, Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind, linear_scatter,
};

// Numerical tolerances of the check of a correlation matrix (not physical numbers).
const TOL_TIGHT: f64 = 1e-12; // exact-ok: numerical tolerance
const TOL_LOOSE: f64 = 1e-9; // exact-ok: numerical tolerance

/// One limit of an argument.
struct Limit {
    name: &'static str,
    lo: f64,
    lo_open: bool,
    hi: f64,
}

const fn lim(name: &'static str) -> Limit {
    Limit {
        name,
        lo: 0.0,
        lo_open: true,
        hi: f64::INFINITY,
    }
}

/// Value, gradient over the inputs, and (standard deviation, derivative) of each setting that the
/// function reads. Unused slots are `(0, 0)`.
struct Core<const N: usize> {
    value: f64,
    grad: [f64; N],
    sets: [(f64, f64); 9],
}

type CoreFn<const N: usize> = fn(&Settings, &[f64; N]) -> Core<N>;

const NO_SET: (f64, f64) = (0.0, 0.0);

fn check_limits<const N: usize>(limits: &[Limit; N], v: &[f64; N]) -> Result<(), Error> {
    for (l, &x) in limits.iter().zip(v) {
        let low_ok = if l.lo_open { x > l.lo } else { x >= l.lo };
        if !(x.is_finite() && low_ok && x <= l.hi) {
            return Err(Error::OutOfRange { argument: l.name });
        }
    }
    Ok(())
}

fn check_settings(s: &Settings) -> Result<(), Error> {
    s.validate().map_err(|_| Error::OutOfRange {
        argument: "settings",
    })
}

fn finite(value: f64, argument: &'static str) -> Result<f64, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NotFinite { argument })
    }
}

pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if (r[i][i] - 1.0).abs() > TOL_TIGHT {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            if !r[i][j].is_finite() || (r[i][j] - r[j][i]).abs() > TOL_TIGHT {
                return bad("is not symmetric");
            }
        }
    }
    // Cholesky with a tolerance: a zero pivot needs a zero column below it.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = r[j][j];
        for k in 0..j {
            d -= l[j][k] * l[j][k];
        }
        if d < -TOL_LOOSE {
            return bad("is not positive semidefinite");
        }
        let piv = if d > TOL_TIGHT { libm::sqrt(d) } else { 0.0 };
        l[j][j] = piv;
        for i in (j + 1)..N {
            let mut s = r[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k];
            }
            if piv > 0.0 {
                l[i][j] = s / piv;
            } else if s.abs() > TOL_LOOSE {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}

/// The plain call of a function: checks, then the value.
fn plain<const N: usize>(
    s: &Settings,
    limits: &[Limit; N],
    v: &[f64; N],
    core: CoreFn<N>,
    out: &'static str,
) -> Result<f64, Error> {
    check_settings(s)?;
    check_limits(limits, v)?;
    finite(core(s, v).value, out)
}

fn propagate<const N: usize>(
    s: &Settings,
    limits: &[Limit; N],
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    core: CoreFn<N>,
    out: &'static str,
) -> Result<Propagated<f64, N>, UncertainError> {
    for (l, &u) in limits.iter().zip(std_devs) {
        if !(u.is_finite() && u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: l.name });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    check_settings(s)?;
    check_limits(limits, values)?;
    let c = core(s, values);
    finite(c.value, out)?;
    let var = covariance_variance(&c.grad, std_devs, correlation);
    for &(sd, d) in &c.sets {
        var += (d * sd) * (d * sd);
    }
    let std_dev = finite(variance_std_dev(&c.grad, std_devs, correlation, var), out)?;
    let mut warning = None;
    for (l, (&x, &u)) in limits.iter().zip(values.iter().zip(std_devs)) {
        let below = if l.lo_open {
            x - 2.0 * u <= l.lo
        } else {
            x - 2.0 * u < l.lo
        };
        if u > 0.0 && (below || x + 2.0 * u > l.hi) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: l.name,
            });
            break;
        }
    }
    Ok(Propagated {
        output: Uncertain {
            value: c.value,
            std_dev,
            warning,
        },
        gradient: c.grad,
    })
}

pub(crate) fn covariance_variance<const N: usize>(
    slopes: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut variance = 0.0;
    for i in 0..N {
        for j in 0..N {
            let r = match correlation {
                Some(matrix) => matrix[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            if std_devs[i] != 0.0 && std_devs[j] != 0.0 && r != 0.0 {
                variance += slopes[i] * slopes[j] * std_devs[i] * std_devs[j] * r;
            }
        }
    }
    variance
}

pub(crate) fn variance_std_dev<const N: usize>(
    slopes: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    variance: f64,
) -> f64 {
    if variance.is_finite() {
        return libm::sqrt(variance.max(0.0));
    }
    let mut scale = 0.0_f64;
    for i in 0..N {
        let contribution = slopes[i] * std_devs[i];
        if contribution.is_finite() {
            scale = scale.max(contribution.abs());
        }
    }
    if scale == 0.0 || !scale.is_finite() {
        return f64::INFINITY;
    }
    let mut scaled = 0.0;
    for i in 0..N {
        for j in 0..N {
            let r = match correlation {
                Some(matrix) => matrix[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            if std_devs[i] != 0.0 && std_devs[j] != 0.0 && r != 0.0 {
                scaled += (slopes[i] * std_devs[i] / scale)
                    * (slopes[j] * std_devs[j] / scale)
                    * r;
            }
        }
    }
    scale * libm::sqrt(scaled.max(0.0))
}

fn from_measured<const N: usize>(
    s: &Settings,
    limits: &[Limit; N],
    inputs: [Measured<f64>; N],
    core: CoreFn<N>,
    out: &'static str,
) -> Result<Uncertain<f64>, UncertainError> {
    let mut v = [0.0; N];
    let mut u = [0.0; N];
    for i in 0..N {
        v[i] = inputs[i].value();
        u[i] = inputs[i].std_dev();
    }
    Ok(propagate(s, limits, &v, &u, None, core, out)?.output)
}

// Unit conversions: 1 W = 1e7 erg/s; 1 cm^2/g = 0.1 m^2/kg.
pub(crate) const ERG_PER_JOULE: f64 = 1.0e7;
pub(crate) const PI4: f64 = 4.0 * core::f64::consts::PI;

/// Settings terms from relative exponents: `(sd, value * e / x)` for each `(x, e)`.
fn rel(value: f64, items: &[(Measured<f64>, f64)]) -> [(f64, f64); 9] {
    let mut out = [NO_SET; 9];
    for (slot, (m, e)) in out.iter_mut().zip(items) {
        *slot = (m.std_dev(), value * e / m.value());
    }
    out
}

fn a_core(s: &Settings, v: &[f64; 1]) -> Core<1> {
    let c = &s.constants;
    let (gm, mp, cl, st) = (
        c.solar_mass_parameter,
        c.proton_mass,
        c.speed_of_light,
        c.thomson_cross_section,
    );
    let mu = s.electron_mean_molecular_weight;
    let value =
        ERG_PER_JOULE * PI4 * gm.value() * v[0] * mp.value() * cl.value() * mu.value() / st.value();
    Core {
        value,
        grad: [value / v[0]],
        sets: rel(
            value,
            &[(gm, 1.0), (mp, 1.0), (cl, 1.0), (mu, 1.0), (st, -1.0)],
        ),
    }
}

const LIM_A: [Limit; 1] = [lim("mass_msun")];

/// Eddington luminosity of a mass for electron scattering, in erg/s:
/// `4 pi G M m_p c mu_e / sigma_T` (record `eddington_pure_h`).
///
/// `mass_msun` is above 0 (solar masses). The value for 1 solar mass is about 1.26e38 erg/s with
/// `mu_e` = 1 (pure ionized hydrogen). Use `eddington_luminosity_erg_s_u` for the check of limits.
///
/// # Errors
/// `Error::OutOfRange` when `mass_msun` is not finite and above 0.
///
/// ```
/// let l = ricemath_agn::eddington::eddington_luminosity_erg_s(1.0e8).unwrap();
/// assert!((l / 1.26e46 - 1.0).abs() < 0.01);
/// ```
///
/// # References
///
/// Method: `docs/methods/eddington.md#eddington_luminosity_erg_s`.
/// - No published source: derived.
pub fn eddington_luminosity_erg_s(mass_msun: f64) -> Result<f64, Error> {
    eddington_luminosity_erg_s_with(&Settings::DEFAULT, mass_msun)
}

/// `eddington_luminosity_erg_s` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let mut s = Settings::DEFAULT;
/// s.set_fraction("electron_mean_molecular_weight", 6, 5).unwrap();
/// let l = ricemath_agn::eddington::eddington_luminosity_erg_s_with(&s, 1.0).unwrap();
/// assert!(l > 1.5e38);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_luminosity_erg_s`.
pub fn eddington_luminosity_erg_s_with(s: &Settings, mass_msun: f64) -> Result<f64, Error> {
    plain(s, &LIM_A, &[mass_msun], a_core, "mass_msun")
}

/// `eddington_luminosity_erg_s` with a standard deviation of the mass and of the settings.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let m = Measured::new(1.0e8, 1.0e7).unwrap();
/// let r = ricemath_agn::eddington::eddington_luminosity_erg_s_u(&Settings::DEFAULT, m).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-6);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_luminosity_erg_s`.
pub fn eddington_luminosity_erg_s_u(
    s: &Settings,
    mass_msun: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(s, &LIM_A, [mass_msun], a_core, "mass_msun")
}

/// The low-level form of `eddington_luminosity_erg_s`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::eddington_luminosity_erg_s_propagate(
///     &Settings::DEFAULT, &[2.0], &[0.0], None).unwrap();
/// assert!((p.gradient[0] * 2.0 / p.output.value - 1.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_luminosity_erg_s`.
pub fn eddington_luminosity_erg_s_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    propagate(
        s,
        &LIM_A,
        values,
        std_devs,
        correlation,
        a_core,
        "mass_msun",
    )
}

fn b_core(s: &Settings, v: &[f64; 2]) -> Core<2> {
    let c = &s.constants;
    let (gm, cl) = (c.solar_mass_parameter, c.speed_of_light);
    // kappa in cm^2/g is 0.1 kappa m^2/kg, so 4 pi G M c / kappa carries a factor 10.
    let value = ERG_PER_JOULE * 10.0 * PI4 * gm.value() * v[0] * cl.value() / v[1];
    Core {
        value,
        grad: [value / v[0], -value / v[1]],
        sets: rel(value, &[(gm, 1.0), (cl, 1.0)]),
    }
}

const LIM_B: [Limit; 2] = [lim("mass_msun"), lim("opacity_cm2_g")];

/// Eddington luminosity for a given opacity, in erg/s: `4 pi G M c / kappa`
/// (record `eddington_kappa`).
///
/// `mass_msun` and `opacity_cm2_g` are above 0. The opacity has no default.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite and above 0.
///
/// ```
/// let l = ricemath_agn::eddington::eddington_luminosity_opacity_erg_s(1.0, 0.4).unwrap();
/// assert!((l / 1.257e38 - 1.0).abs() < 0.01);
/// ```
///
/// # References
///
/// Method: `docs/methods/eddington.md#eddington_luminosity_opacity_erg_s`.
/// - No published source: derived.
pub fn eddington_luminosity_opacity_erg_s(
    mass_msun: f64,
    opacity_cm2_g: f64,
) -> Result<f64, Error> {
    eddington_luminosity_opacity_erg_s_with(&Settings::DEFAULT, mass_msun, opacity_cm2_g)
}

/// `eddington_luminosity_opacity_erg_s` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let l = ricemath_agn::eddington::eddington_luminosity_opacity_erg_s_with(
///     &Settings::DEFAULT, 1.0, 0.4).unwrap();
/// assert!(l > 1.0e38);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_luminosity_opacity_erg_s`.
pub fn eddington_luminosity_opacity_erg_s_with(
    s: &Settings,
    mass_msun: f64,
    opacity_cm2_g: f64,
) -> Result<f64, Error> {
    plain(s, &LIM_B, &[mass_msun, opacity_cm2_g], b_core, "mass_msun")
}

/// `eddington_luminosity_opacity_erg_s` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::eddington_luminosity_opacity_erg_s_u(
///     &Settings::DEFAULT, Measured::exact(1.0), Measured::new(0.4, 0.04).unwrap()).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-6);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_luminosity_opacity_erg_s`.
pub fn eddington_luminosity_opacity_erg_s_u(
    s: &Settings,
    mass_msun: Measured<f64>,
    opacity_cm2_g: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(s, &LIM_B, [mass_msun, opacity_cm2_g], b_core, "mass_msun")
}

/// The low-level form of `eddington_luminosity_opacity_erg_s`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::eddington_luminosity_opacity_erg_s_propagate(
///     &Settings::DEFAULT, &[1.0, 0.4], &[0.0, 0.0], None).unwrap();
/// assert!(p.gradient[1] < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_luminosity_opacity_erg_s`.
pub fn eddington_luminosity_opacity_erg_s_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    propagate(
        s,
        &LIM_B,
        values,
        std_devs,
        correlation,
        b_core,
        "mass_msun",
    )
}

fn c_core(s: &Settings, v: &[f64; 1]) -> Core<1> {
    let c = &s.constants;
    let (st, mu) = (c.thomson_cross_section, c.atomic_mass_constant);
    let k = 10.0 * st.value() / (2.0 * mu.value());
    let value = k * (1.0 + v[0]);
    Core {
        value,
        grad: [k],
        sets: rel(value, &[(st, 1.0), (mu, -1.0)]),
    }
}

const LIM_C: [Limit; 1] = [Limit {
    name: "hydrogen_mass_fraction",
    lo: 0.0,
    lo_open: false,
    hi: 1.0,
}];

/// Electron scattering opacity in cm^2/g of fully ionized hydrogen and helium:
/// `sigma_T (1 + X) / (2 m_u)` (derived from the definition: electrons per unit mass).
///
/// `hydrogen_mass_fraction` X is from 0 to 1. X = 1 gives about 0.40 cm^2/g.
///
/// # Errors
/// `Error::OutOfRange` when X is outside 0 to 1.
///
/// ```
/// let k = ricemath_agn::eddington::electron_scattering_opacity_cm2_g(1.0).unwrap();
/// assert!((k - 0.4).abs() < 0.01);
/// ```
///
/// # References
///
/// Method: `docs/methods/eddington.md#electron_scattering_opacity_cm2_g`.
/// - No published source: derived.
pub fn electron_scattering_opacity_cm2_g(hydrogen_mass_fraction: f64) -> Result<f64, Error> {
    electron_scattering_opacity_cm2_g_with(&Settings::DEFAULT, hydrogen_mass_fraction)
}

/// `electron_scattering_opacity_cm2_g` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let k = ricemath_agn::eddington::electron_scattering_opacity_cm2_g_with(
///     &Settings::DEFAULT, 0.0).unwrap();
/// assert!((k - 0.2).abs() < 0.01);
/// ```
///
/// # References
///
/// Same method and sources as `electron_scattering_opacity_cm2_g`.
pub fn electron_scattering_opacity_cm2_g_with(
    s: &Settings,
    hydrogen_mass_fraction: f64,
) -> Result<f64, Error> {
    plain(
        s,
        &LIM_C,
        &[hydrogen_mass_fraction],
        c_core,
        "hydrogen_mass_fraction",
    )
}

/// `electron_scattering_opacity_cm2_g` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::electron_scattering_opacity_cm2_g_u(
///     &Settings::DEFAULT, Measured::new(0.7, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `electron_scattering_opacity_cm2_g`.
pub fn electron_scattering_opacity_cm2_g_u(
    s: &Settings,
    hydrogen_mass_fraction: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(
        s,
        &LIM_C,
        [hydrogen_mass_fraction],
        c_core,
        "hydrogen_mass_fraction",
    )
}

/// The low-level form of `electron_scattering_opacity_cm2_g`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::electron_scattering_opacity_cm2_g_propagate(
///     &Settings::DEFAULT, &[0.7], &[0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `electron_scattering_opacity_cm2_g`.
pub fn electron_scattering_opacity_cm2_g_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    propagate(
        s,
        &LIM_C,
        values,
        std_devs,
        correlation,
        c_core,
        "hydrogen_mass_fraction",
    )
}

fn d_core(s: &Settings, v: &[f64; 2]) -> Core<2> {
    // v = [luminosity, mass]
    let a = a_core(s, &[v[1]]);
    let value = v[0] / a.value;
    let mut sets = [NO_SET; 9];
    for (o, i) in sets.iter_mut().zip(&a.sets) {
        // d(L/a)/dx = -(value / a) da/dx
        *o = (i.0, -value / a.value * i.1);
    }
    Core {
        value,
        grad: [value / v[0], -value / v[1]],
        sets,
    }
}

const LIM_D: [Limit; 2] = [lim("luminosity_bol_erg_s"), lim("mass_msun")];

/// Eddington ratio: the bolometric luminosity divided by `eddington_luminosity_erg_s`.
///
/// Both arguments are above 0. The result has no unit.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite and above 0.
///
/// ```
/// let r = ricemath_agn::eddington::eddington_ratio(1.26e45, 1.0e7).unwrap();
/// assert!((r - 1.0).abs() < 0.01);
/// ```
///
/// # References
///
/// Method: `docs/methods/eddington.md#eddington_ratio`.
/// - No published source: definition.
pub fn eddington_ratio(luminosity_bol_erg_s: f64, mass_msun: f64) -> Result<f64, Error> {
    eddington_ratio_with(&Settings::DEFAULT, luminosity_bol_erg_s, mass_msun)
}

/// `eddington_ratio` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let r = ricemath_agn::eddington::eddington_ratio_with(&Settings::DEFAULT, 1.0e45, 1.0e7).unwrap();
/// assert!(r < 1.0);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_ratio`.
pub fn eddington_ratio_with(
    s: &Settings,
    luminosity_bol_erg_s: f64,
    mass_msun: f64,
) -> Result<f64, Error> {
    plain(
        s,
        &LIM_D,
        &[luminosity_bol_erg_s, mass_msun],
        d_core,
        "luminosity_bol_erg_s",
    )
}

/// `eddington_ratio` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::eddington_ratio_u(
///     &Settings::DEFAULT, Measured::new(1.0e45, 1.0e44).unwrap(), Measured::exact(1.0e7)).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-6);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_ratio`.
pub fn eddington_ratio_u(
    s: &Settings,
    luminosity_bol_erg_s: Measured<f64>,
    mass_msun: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(
        s,
        &LIM_D,
        [luminosity_bol_erg_s, mass_msun],
        d_core,
        "luminosity_bol_erg_s",
    )
}

/// The low-level form of `eddington_ratio`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::eddington_ratio_propagate(
///     &Settings::DEFAULT, &[1.0e45, 1.0e7], &[0.0; 2], None).unwrap();
/// assert!(p.gradient[1] < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_ratio`.
pub fn eddington_ratio_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    propagate(
        s,
        &LIM_D,
        values,
        std_devs,
        correlation,
        d_core,
        "luminosity_bol_erg_s",
    )
}

/// Solar masses per Julian year for a power in erg/s: `power / (eff c^2)`. The solar mass is
/// `solar_mass_parameter / gravitational_constant`.
fn rate_value(s: &Settings, power_erg_s: f64, eff: Measured<f64>) -> f64 {
    let c = &s.constants;
    let cl = c.speed_of_light.value();
    let msun = c.solar_mass().value();
    power_erg_s / ERG_PER_JOULE * c.julian_year.value() / (eff.value() * cl * cl * msun)
}

fn e_core(s: &Settings, v: &[f64; 1]) -> Core<1> {
    let c = &s.constants;
    let eta = s.radiative_efficiency;
    let value = rate_value(s, v[0], eta);
    Core {
        value,
        grad: [value / v[0]],
        sets: rel(
            value,
            &[
                (eta, -1.0),
                (c.speed_of_light, -2.0),
                (c.julian_year, 1.0),
                (c.gravitational_constant, 1.0),
                (c.solar_mass_parameter, -1.0),
            ],
        ),
    }
}

const LIM_E: [Limit; 1] = [lim("luminosity_bol_erg_s")];

/// Accretion rate in solar masses per Julian year for a bolometric luminosity:
/// `L / (eta c^2)` with `eta` = `radiative_efficiency` (derived from the definition of `eta`).
///
/// The black hole grows by `(1 - eta)` times this rate; the rest leaves as radiation.
///
/// # Errors
/// `Error::OutOfRange` when the luminosity is not finite and above 0.
///
/// ```
/// let m = ricemath_agn::eddington::accretion_rate_msun_yr(1.0e46).unwrap();
/// assert!((m / 1.78 - 1.0).abs() < 0.01);
/// ```
///
/// # References
///
/// Method: `docs/methods/eddington.md#accretion_rate_msun_yr`.
/// - No published source: derived.
pub fn accretion_rate_msun_yr(luminosity_bol_erg_s: f64) -> Result<f64, Error> {
    accretion_rate_msun_yr_with(&Settings::DEFAULT, luminosity_bol_erg_s)
}

/// `accretion_rate_msun_yr` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let m = ricemath_agn::eddington::accretion_rate_msun_yr_with(&Settings::DEFAULT, 1.0e45).unwrap();
/// assert!(m > 0.1);
/// ```
///
/// # References
///
/// Same method and sources as `accretion_rate_msun_yr`.
pub fn accretion_rate_msun_yr_with(s: &Settings, luminosity_bol_erg_s: f64) -> Result<f64, Error> {
    plain(
        s,
        &LIM_E,
        &[luminosity_bol_erg_s],
        e_core,
        "luminosity_bol_erg_s",
    )
}

/// `accretion_rate_msun_yr` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::accretion_rate_msun_yr_u(
///     &Settings::DEFAULT, Measured::new(1.0e45, 1.0e44).unwrap()).unwrap();
/// assert!((r.std_dev / r.value - 0.1).abs() < 1e-6);
/// ```
///
/// # References
///
/// Same method and sources as `accretion_rate_msun_yr`.
pub fn accretion_rate_msun_yr_u(
    s: &Settings,
    luminosity_bol_erg_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(
        s,
        &LIM_E,
        [luminosity_bol_erg_s],
        e_core,
        "luminosity_bol_erg_s",
    )
}

/// The low-level form of `accretion_rate_msun_yr`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::accretion_rate_msun_yr_propagate(
///     &Settings::DEFAULT, &[1.0e45], &[0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `accretion_rate_msun_yr`.
pub fn accretion_rate_msun_yr_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    propagate(
        s,
        &LIM_E,
        values,
        std_devs,
        correlation,
        e_core,
        "luminosity_bol_erg_s",
    )
}

fn f_core(s: &Settings, v: &[f64; 1]) -> Core<1> {
    let c = &s.constants;
    let kappa = s.eddington_rate_efficiency;
    let power = a_core(s, v).value;
    let value = rate_value(s, power, kappa);
    // Net exponents of each setting in G M m_p c mu_e / sigma_T / (k c^2 GM/G) * yr:
    // the solar mass parameter cancels.
    Core {
        value,
        grad: [value / v[0]],
        sets: rel(
            value,
            &[
                (kappa, -1.0),
                (c.speed_of_light, -1.0),
                (c.julian_year, 1.0),
                (c.gravitational_constant, 1.0),
                (c.proton_mass, 1.0),
                (s.electron_mean_molecular_weight, 1.0),
                (c.thomson_cross_section, -1.0),
            ],
        ),
    }
}

const LIM_F: [Limit; 1] = [lim("mass_msun")];

/// Eddington accretion rate in solar masses per Julian year:
/// `eddington_luminosity_erg_s / (k c^2)` with `k` = `eddington_rate_efficiency`
/// (derived from the definition). `k` = 1 gives the other usual form, `L_Edd / c^2`.
///
/// # Errors
/// `Error::OutOfRange` when the mass is not finite and above 0.
///
/// ```
/// let m = ricemath_agn::eddington::eddington_accretion_rate_msun_yr(1.0e8).unwrap();
/// assert!((m / 2.2 - 1.0).abs() < 0.05);
/// ```
///
/// # References
///
/// Method: `docs/methods/eddington.md#eddington_accretion_rate_msun_yr`.
/// - No published source: derived.
pub fn eddington_accretion_rate_msun_yr(mass_msun: f64) -> Result<f64, Error> {
    eddington_accretion_rate_msun_yr_with(&Settings::DEFAULT, mass_msun)
}

/// `eddington_accretion_rate_msun_yr` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let m = ricemath_agn::eddington::eddington_accretion_rate_msun_yr_with(&Settings::DEFAULT, 1.0e8).unwrap();
/// assert!(m > 1.0);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_accretion_rate_msun_yr`.
pub fn eddington_accretion_rate_msun_yr_with(s: &Settings, mass_msun: f64) -> Result<f64, Error> {
    plain(s, &LIM_F, &[mass_msun], f_core, "mass_msun")
}

/// `eddington_accretion_rate_msun_yr` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::eddington_accretion_rate_msun_yr_u(
///     &Settings::DEFAULT, Measured::new(1.0e8, 1.0e7).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_accretion_rate_msun_yr`.
pub fn eddington_accretion_rate_msun_yr_u(
    s: &Settings,
    mass_msun: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(s, &LIM_F, [mass_msun], f_core, "mass_msun")
}

/// The low-level form of `eddington_accretion_rate_msun_yr`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::eddington_accretion_rate_msun_yr_propagate(
///     &Settings::DEFAULT, &[1.0e8], &[0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `eddington_accretion_rate_msun_yr`.
pub fn eddington_accretion_rate_msun_yr_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    propagate(
        s,
        &LIM_F,
        values,
        std_devs,
        correlation,
        f_core,
        "mass_msun",
    )
}

/// The Salpeter time at Eddington ratio 1, in years, and `(sd, dln/dx)` of its settings:
/// `eta sigma_T c / ((1 - eta) 4 pi G m_p mu_e)`.
fn tau0(s: &Settings) -> (f64, [(f64, f64); 9]) {
    let c = &s.constants;
    let (st, cl, g, mp, yr) = (
        c.thomson_cross_section,
        c.speed_of_light,
        c.gravitational_constant,
        c.proton_mass,
        c.julian_year,
    );
    let (eta, mu) = (s.radiative_efficiency, s.electron_mean_molecular_weight);
    let e = eta.value();
    let value = e / (1.0 - e) * st.value() * cl.value()
        / (PI4 * g.value() * mp.value() * mu.value() * yr.value());
    let mut out = [NO_SET; 9];
    let d = [
        (eta, 1.0 / (e * (1.0 - e))),
        (st, 1.0 / st.value()),
        (cl, 1.0 / cl.value()),
        (g, -1.0 / g.value()),
        (mp, -1.0 / mp.value()),
        (mu, -1.0 / mu.value()),
        (yr, -1.0 / yr.value()),
    ];
    for (o, (m, dln)) in out.iter_mut().zip(&d) {
        *o = (m.std_dev(), *dln);
    }
    (value, out)
}

fn g_core(s: &Settings, v: &[f64; 1]) -> Core<1> {
    let (t0, d) = tau0(s);
    let value = t0 / v[0];
    let mut sets = [NO_SET; 9];
    for (o, i) in sets.iter_mut().zip(&d) {
        *o = (i.0, value * i.1);
    }
    Core {
        value,
        grad: [-value / v[0]],
        sets,
    }
}

const LIM_G: [Limit; 1] = [lim("eddington_ratio")];

/// E-folding time of the black hole mass in years, at a given Eddington ratio:
/// `eta sigma_T c / ((1 - eta) 4 pi G m_p mu_e) / ratio` (form of record `yutremaine02_salpeter`).
///
/// For `eta` = 0.1 and ratio 1 the value is about 5.0e7 yr. The record prints
/// `4.5e7 yr * eta / (0.1 (1 - eta))`, which is 5.0e7 yr for `eta` = 0.1 (agreement within 2 %).
///
/// # Errors
/// `Error::OutOfRange` when the ratio is not finite and above 0.
///
/// ```
/// let t = ricemath_agn::eddington::salpeter_time_yr(1.0).unwrap();
/// assert!((t / 5.0e7 - 1.0).abs() < 0.02);
/// ```
///
/// # References
///
/// Method: `docs/methods/eddington.md#salpeter_time_yr`.
/// - No published source: derived.
pub fn salpeter_time_yr(eddington_ratio: f64) -> Result<f64, Error> {
    salpeter_time_yr_with(&Settings::DEFAULT, eddington_ratio)
}

/// `salpeter_time_yr` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let t = ricemath_agn::eddington::salpeter_time_yr_with(&Settings::DEFAULT, 0.5).unwrap();
/// assert!(t > 8.0e7);
/// ```
///
/// # References
///
/// Same method and sources as `salpeter_time_yr`.
pub fn salpeter_time_yr_with(s: &Settings, eddington_ratio: f64) -> Result<f64, Error> {
    plain(s, &LIM_G, &[eddington_ratio], g_core, "eddington_ratio")
}

/// `salpeter_time_yr` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::salpeter_time_yr_u(
///     &Settings::DEFAULT, Measured::new(0.5, 0.05).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `salpeter_time_yr`.
pub fn salpeter_time_yr_u(
    s: &Settings,
    eddington_ratio: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(s, &LIM_G, [eddington_ratio], g_core, "eddington_ratio")
}

/// The low-level form of `salpeter_time_yr`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::salpeter_time_yr_propagate(
///     &Settings::DEFAULT, &[1.0], &[0.0], None).unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `salpeter_time_yr`.
pub fn salpeter_time_yr_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    propagate(
        s,
        &LIM_G,
        values,
        std_devs,
        correlation,
        g_core,
        "eddington_ratio",
    )
}

fn h_core(s: &Settings, v: &[f64; 3]) -> Core<3> {
    // v = [mass, ratio, time]
    let (t0, d) = tau0(s);
    let q = v[2] * v[1] / t0;
    let growth = libm::exp(q);
    let value = v[0] * growth;
    let mut sets = [NO_SET; 9];
    for (o, i) in sets.iter_mut().zip(&d) {
        // q goes as 1/tau0: dln(value)/dx = -q dln(tau0)/dx
        *o = (i.0, value * -q * i.1);
    }
    Core {
        value,
        grad: [growth, value * v[2] / t0, value * v[1] / t0],
        sets,
    }
}

const LIM_H: [Limit; 3] = [
    lim("mass_msun"),
    lim("eddington_ratio"),
    Limit {
        name: "time_yr",
        lo: 0.0,
        lo_open: false,
        hi: f64::INFINITY,
    },
];

/// Black hole mass after growth at a constant Eddington ratio:
/// `mass * exp(time / salpeter_time_yr(ratio))`. A time of 0 gives the mass.
///
/// Derived from the definition of the e-folding time.
///
/// # Errors
/// `Error::OutOfRange` for a mass or ratio that is not above 0, or a negative time;
/// `Error::NotFinite` when the result overflows.
///
/// ```
/// let m = ricemath_agn::eddington::mass_after_growth_msun(1.0e6, 1.0, 5.0e7).unwrap();
/// assert!((m / 1.0e6 - 1.0f64.exp()).abs() < 0.05);
/// ```
///
/// # References
///
/// Method: `docs/methods/eddington.md#mass_after_growth_msun`.
/// - No published source: derived.
pub fn mass_after_growth_msun(
    mass_msun: f64,
    eddington_ratio: f64,
    time_yr: f64,
) -> Result<f64, Error> {
    mass_after_growth_msun_with(&Settings::DEFAULT, mass_msun, eddington_ratio, time_yr)
}

/// `mass_after_growth_msun` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting; `Error::NotFinite` on overflow.
///
/// ```
/// use ricemath_agn::Settings;
/// let m = ricemath_agn::eddington::mass_after_growth_msun_with(&Settings::DEFAULT, 1.0e6, 1.0, 0.0).unwrap();
/// assert_eq!(m, 1.0e6);
/// ```
///
/// # References
///
/// Same method and sources as `mass_after_growth_msun`.
pub fn mass_after_growth_msun_with(
    s: &Settings,
    mass_msun: f64,
    eddington_ratio: f64,
    time_yr: f64,
) -> Result<f64, Error> {
    plain(
        s,
        &LIM_H,
        &[mass_msun, eddington_ratio, time_yr],
        h_core,
        "mass_msun",
    )
}

/// `mass_after_growth_msun` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::mass_after_growth_msun_u(
///     &Settings::DEFAULT, Measured::new(1.0e6, 1.0e5).unwrap(), Measured::exact(1.0),
///     Measured::exact(1.0e7)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `mass_after_growth_msun`.
pub fn mass_after_growth_msun_u(
    s: &Settings,
    mass_msun: Measured<f64>,
    eddington_ratio: Measured<f64>,
    time_yr: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(
        s,
        &LIM_H,
        [mass_msun, eddington_ratio, time_yr],
        h_core,
        "mass_msun",
    )
}

/// The low-level form of `mass_after_growth_msun`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::mass_after_growth_msun_propagate(
///     &Settings::DEFAULT, &[1.0e6, 1.0, 0.0], &[0.0; 3], None).unwrap();
/// assert_eq!(p.gradient[0], 1.0);
/// ```
///
/// # References
///
/// Same method and sources as `mass_after_growth_msun`.
pub fn mass_after_growth_msun_propagate(
    s: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    propagate(
        s,
        &LIM_H,
        values,
        std_devs,
        correlation,
        h_core,
        "mass_msun",
    )
}

// ---- i. thin-disc accretion rate from the optical luminosity (a calibration set) ----

fn i_core(s: &Settings, v: &[f64; 3]) -> Core<3> {
    thin_core(&s.thin_disc_rate, v)
}

fn thin_core(r: &ThinDiscRate, v: &[f64; 3]) -> Core<3> {
    let (a, b) = (r.luminosity_exponent.value(), r.mass_exponent.value());
    let x = v[0] / r.reference_luminosity.value() / v[2];
    let y = v[1] / r.reference_mass.value();
    let value = r.coefficient.value() * libm::pow(x, a) * libm::pow(y, b);
    let mut sets = [NO_SET; 9];
    sets[0] = (r.coefficient.std_dev(), value / r.coefficient.value());
    sets[1] = (r.luminosity_exponent.std_dev(), value * libm::log(x));
    sets[2] = (r.mass_exponent.std_dev(), value * libm::log(y));
    sets[3] = (
        r.reference_luminosity.std_dev(),
        -a * value / r.reference_luminosity.value(),
    );
    sets[4] = (
        r.reference_mass.std_dev(),
        -b * value / r.reference_mass.value(),
    );
    Core {
        value,
        grad: [a * value / v[0], b * value / v[1], -a * value / v[2]],
        sets,
    }
}

const LIM_I: [Limit; 3] = [
    lim("luminosity_opt_erg_s"),
    lim("mass_msun"),
    Limit {
        name: "cos_inclination",
        lo: 0.0,
        lo_open: true,
        hi: 1.0,
    },
];

/// Accretion rate of a thin disc in solar masses per Julian year from the optical luminosity
/// `nu L_nu` at 4861 Angstrom, with the default set `davislaor11_mdot` (Davis & Laor 2011, Eq. 7):
/// `2.6 (L_opt / 1e45 erg/s / cos i)^(3/2) (M / 1e8 Msun)^-1`.
///
/// The default set is a choice: change `Settings::thin_disc_rate`. The set has no scatter, so the
/// budget has no scatter term. Valid for a thin disc, on the part of the spectrum with
/// `nu L_nu` proportional to `nu^(1/3)`. All arguments are above 0; `cos_inclination` is at most 1.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite or outside its range.
///
/// ```
/// let m = ricemath_agn::eddington::accretion_rate_thin_disc_msun_yr(1.0e45, 1.0e8, 1.0).unwrap();
/// assert!((m - 2.6).abs() < 1e-12);
/// ```
pub fn accretion_rate_thin_disc_msun_yr(
    luminosity_opt_erg_s: f64,
    mass_msun: f64,
    cos_inclination: f64,
) -> Result<f64, Error> {
    accretion_rate_thin_disc_msun_yr_with(
        &Settings::DEFAULT,
        luminosity_opt_erg_s,
        mass_msun,
        cos_inclination,
    )
}

/// `accretion_rate_thin_disc_msun_yr` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let m = ricemath_agn::eddington::accretion_rate_thin_disc_msun_yr_with(
///     &Settings::DEFAULT, 4.0e45, 1.0e8, 1.0).unwrap();
/// assert!((m - 2.6 * 8.0).abs() < 1e-9);
/// ```
pub fn accretion_rate_thin_disc_msun_yr_with(
    s: &Settings,
    luminosity_opt_erg_s: f64,
    mass_msun: f64,
    cos_inclination: f64,
) -> Result<f64, Error> {
    plain(
        s,
        &LIM_I,
        &[luminosity_opt_erg_s, mass_msun, cos_inclination],
        i_core,
        "luminosity_opt_erg_s",
    )
}

/// `accretion_rate_thin_disc_msun_yr` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::accretion_rate_thin_disc_msun_yr_u(
///     &Settings::DEFAULT, Measured::new(1.0e45, 1.0e44).unwrap(),
///     Measured::exact(1.0e8), Measured::exact(1.0)).unwrap();
/// assert!((r.std_dev / r.value - 0.15).abs() < 1e-6);
/// ```
pub fn accretion_rate_thin_disc_msun_yr_u(
    s: &Settings,
    luminosity_opt_erg_s: Measured<f64>,
    mass_msun: Measured<f64>,
    cos_inclination: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(
        s,
        &LIM_I,
        [luminosity_opt_erg_s, mass_msun, cos_inclination],
        i_core,
        "luminosity_opt_erg_s",
    )
}

/// The low-level form of `accretion_rate_thin_disc_msun_yr`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::accretion_rate_thin_disc_msun_yr_propagate(
///     &Settings::DEFAULT, &[1.0e45, 1.0e8, 1.0], &[0.0; 3], None).unwrap();
/// assert!(p.gradient[1] < 0.0);
/// ```
pub fn accretion_rate_thin_disc_msun_yr_propagate(
    s: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    propagate(
        s,
        &LIM_I,
        values,
        std_devs,
        correlation,
        i_core,
        "luminosity_opt_erg_s",
    )
}

/// The budget of `accretion_rate_thin_disc_msun_yr`: the part from the inputs, the part from the
/// coefficients of the set, and the scatter part (0 for a set with no scatter).
///
/// # Errors
/// `UncertainError` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let b = ricemath_agn::eddington::accretion_rate_thin_disc_msun_yr_budget(
///     &Settings::DEFAULT, Measured::new(1.0e45, 1.0e44).unwrap(),
///     Measured::exact(1.0e8), Measured::exact(1.0)).unwrap();
/// assert_eq!(b.scatter, 0.0);
/// assert!(b.from_settings == 0.0 && b.from_inputs > 0.0);
/// ```
pub fn accretion_rate_thin_disc_msun_yr_budget(
    s: &Settings,
    luminosity_opt_erg_s: Measured<f64>,
    mass_msun: Measured<f64>,
    cos_inclination: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    let inputs = [luminosity_opt_erg_s, mass_msun, cos_inclination];
    let v = inputs.map(|m| m.value());
    let u = inputs.map(|m| m.std_dev());
    let full = propagate(s, &LIM_I, &v, &u, None, i_core, "luminosity_opt_erg_s")?;
    let mut exact_set = *s;
    for r in [
        &mut exact_set.thin_disc_rate.coefficient,
        &mut exact_set.thin_disc_rate.luminosity_exponent,
        &mut exact_set.thin_disc_rate.mass_exponent,
        &mut exact_set.thin_disc_rate.reference_luminosity,
        &mut exact_set.thin_disc_rate.reference_mass,
    ] {
        *r = Measured::exact(r.value());
    }
    let only_inputs = propagate(
        &exact_set,
        &LIM_I,
        &v,
        &u,
        None,
        i_core,
        "luminosity_opt_erg_s",
    )?;
    let from_inputs = only_inputs.output.std_dev;
    let from_settings = libm::sqrt(
        (full.output.std_dev * full.output.std_dev - from_inputs * from_inputs).max(0.0),
    );
    let scatter = linear_scatter(full.output.value, s.thin_disc_rate.scatter);
    Ok(Budget::from_parts(
        full.output.value,
        from_inputs,
        from_settings,
        scatter,
        full.output.warning,
    ))
}

// ---- j. dimensionless thin-disc accretion rate from the 5100 A luminosity (a calibration set) ----

fn j_core(s: &Settings, v: &[f64; 3]) -> Core<3> {
    thin_core(&s.thin_disc_dimensionless_rate, v)
}

const LIM_J: [Limit; 3] = [
    lim("luminosity_5100_erg_s"),
    lim("mass_msun"),
    Limit {
        name: "cos_inclination",
        lo: 0.0,
        lo_open: true,
        hi: 1.0,
    },
];

/// Dimensionless accretion rate of a thin disc (`Mdot c^2 / L_Edd`, no unit) from the 5100 Angstrom
/// luminosity `nu L_nu`, with the default set `du16_dimensionless_mdot` (Du et al. 2016, Eq. 3):
/// `20.1 (L_5100 / 1e44 erg/s / cos i)^(3/2) (M / 1e7 Msun)^-2`.
///
/// The paper series uses `cos i = 0.75` (a mean inclination for a type 1 AGN); the function has no
/// default for it. The default set is a choice: change `Settings::thin_disc_dimensionless_rate`.
/// The set has no scatter, so the budget has no scatter term. Valid for a thin disc. All arguments
/// are above 0; `cos_inclination` is at most 1.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite or outside its range.
///
/// ```
/// let m = ricemath_agn::eddington::dimensionless_accretion_rate_thin_disc(1.0e44, 1.0e7, 1.0).unwrap();
/// assert!((m - 20.1).abs() < 1e-12);
/// ```
pub fn dimensionless_accretion_rate_thin_disc(
    luminosity_5100_erg_s: f64,
    mass_msun: f64,
    cos_inclination: f64,
) -> Result<f64, Error> {
    dimensionless_accretion_rate_thin_disc_with(
        &Settings::DEFAULT,
        luminosity_5100_erg_s,
        mass_msun,
        cos_inclination,
    )
}

/// `dimensionless_accretion_rate_thin_disc` with the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let m = ricemath_agn::eddington::dimensionless_accretion_rate_thin_disc_with(
///     &Settings::DEFAULT, 4.0e44, 1.0e7, 1.0).unwrap();
/// assert!((m - 20.1 * 8.0).abs() < 1e-9);
/// ```
pub fn dimensionless_accretion_rate_thin_disc_with(
    s: &Settings,
    luminosity_5100_erg_s: f64,
    mass_msun: f64,
    cos_inclination: f64,
) -> Result<f64, Error> {
    plain(
        s,
        &LIM_J,
        &[luminosity_5100_erg_s, mass_msun, cos_inclination],
        j_core,
        "luminosity_5100_erg_s",
    )
}

/// `dimensionless_accretion_rate_thin_disc` with standard deviations.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::eddington::dimensionless_accretion_rate_thin_disc_u(
///     &Settings::DEFAULT, Measured::new(1.0e44, 1.0e43).unwrap(),
///     Measured::exact(1.0e7), Measured::exact(1.0)).unwrap();
/// assert!((r.std_dev / r.value - 0.15).abs() < 1e-6);
/// ```
pub fn dimensionless_accretion_rate_thin_disc_u(
    s: &Settings,
    luminosity_5100_erg_s: Measured<f64>,
    mass_msun: Measured<f64>,
    cos_inclination: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    from_measured(
        s,
        &LIM_J,
        [luminosity_5100_erg_s, mass_msun, cos_inclination],
        j_core,
        "luminosity_5100_erg_s",
    )
}

/// The low-level form of `dimensionless_accretion_rate_thin_disc`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation or correlation matrix.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::eddington::dimensionless_accretion_rate_thin_disc_propagate(
///     &Settings::DEFAULT, &[1.0e44, 1.0e7, 1.0], &[0.0; 3], None).unwrap();
/// assert!(p.gradient[1] < 0.0);
/// ```
pub fn dimensionless_accretion_rate_thin_disc_propagate(
    s: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    propagate(
        s,
        &LIM_J,
        values,
        std_devs,
        correlation,
        j_core,
        "luminosity_5100_erg_s",
    )
}

/// The budget of `dimensionless_accretion_rate_thin_disc`: the part from the inputs, the part from the
/// coefficients of the set, and the scatter part (0 for a set with no scatter).
///
/// # Errors
/// `UncertainError` for a bad argument.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let b = ricemath_agn::eddington::dimensionless_accretion_rate_thin_disc_budget(
///     &Settings::DEFAULT, Measured::new(1.0e44, 1.0e43).unwrap(),
///     Measured::exact(1.0e7), Measured::exact(1.0)).unwrap();
/// assert_eq!(b.scatter, 0.0);
/// assert!(b.from_settings == 0.0 && b.from_inputs > 0.0);
/// ```
pub fn dimensionless_accretion_rate_thin_disc_budget(
    s: &Settings,
    luminosity_5100_erg_s: Measured<f64>,
    mass_msun: Measured<f64>,
    cos_inclination: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    let inputs = [luminosity_5100_erg_s, mass_msun, cos_inclination];
    let v = inputs.map(|m| m.value());
    let u = inputs.map(|m| m.std_dev());
    let full = propagate(s, &LIM_J, &v, &u, None, j_core, "luminosity_5100_erg_s")?;
    let mut exact_set = *s;
    for r in [
        &mut exact_set.thin_disc_dimensionless_rate.coefficient,
        &mut exact_set.thin_disc_dimensionless_rate.luminosity_exponent,
        &mut exact_set.thin_disc_dimensionless_rate.mass_exponent,
        &mut exact_set.thin_disc_dimensionless_rate.reference_luminosity,
        &mut exact_set.thin_disc_dimensionless_rate.reference_mass,
    ] {
        *r = Measured::exact(r.value());
    }
    let only_inputs = propagate(
        &exact_set,
        &LIM_J,
        &v,
        &u,
        None,
        j_core,
        "luminosity_5100_erg_s",
    )?;
    let from_inputs = only_inputs.output.std_dev;
    let from_settings = libm::sqrt(
        (full.output.std_dev * full.output.std_dev - from_inputs * from_inputs).max(0.0),
    );
    let scatter = linear_scatter(full.output.value, s.thin_disc_dimensionless_rate.scatter);
    Ok(Budget::from_parts(
        full.output.value,
        from_inputs,
        from_settings,
        scatter,
        full.output.warning,
    ))
}

#[rustfmt::skip]
#[path = "generated/eddington.rs"]
mod forms;
pub use forms::*;
