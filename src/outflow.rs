//! Line profile measures and outflow energetics.
//!
//! Two functions measure the percentile velocities of a line profile (`profile_velocities` from samples,
//! `gaussian_sum_velocities` from Gaussian components). The others give the maximum outflow velocity, the
//! ionised gas mass of a line luminosity, the mass outflow rate, the kinetic power and the momentum rate.
//!
//! The mass of an ionised gas is proportional to 1 / density. A rate that is made from such a mass has the same
//! dependence, and it depends on the geometry factor (`outflow_geometry_factor`). The density and the geometry
//! factor are choices of the user.

#![expect(
    clippy::needless_range_loop,
    clippy::indexing_slicing,
    reason = "numeric code: the form of the formula"
)]

use crate::error::Error;
use crate::form_util::{prop_of, u_of};
use crate::settings::{GasMassLine, LineGasMass, Settings};
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};
use crate::virial::{Core, Limit, NO_SET, above0, any_finite, check_settings, from0, plain};

const ERG_PER_JOULE: f64 = 10_000_000.0; // exact: 1 W = 1e7 erg/s
const DYN_PER_NEWTON: f64 = 100_000.0; // exact: 1 N = 1e5 dyn
const M_PER_KM: f64 = 1_000.0; // exact
/// The fractions of the line flux of the five percentile velocities.
const PCT: [f64; 5] = [1.0 / 20.0, 1.0 / 10.0, 1.0 / 2.0, 9.0 / 10.0, 19.0 / 20.0];

fn sets_of(list: &[(Measured<f64>, f64)]) -> [(f64, f64); 8] {
    let mut out = [NO_SET; 8];
    for (o, (m, d)) in out.iter_mut().zip(list) {
        *o = (m.std_dev(), *d);
    }
    out
}

fn with_n<const N: usize>(
    s: &Settings,
    lim: &[Limit; N],
    v: &[f64; N],
    core: impl Fn(&Settings, &[f64; N]) -> Core<N>,
    out: &'static str,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(lim, v, |x| core(s, x), out)
}

fn u_n<const N: usize>(
    s: &Settings,
    lim: &[Limit; N],
    v: [Measured<f64>; N],
    core: impl Fn(&Settings, &[f64; N]) -> Core<N>,
    out: &'static str,
) -> Result<Uncertain<f64>, UncertainError> {
    check_settings(s)?;
    u_of(lim, v, |x| core(s, x), out)
}

fn prop_n<const N: usize>(
    s: &Settings,
    lim: &[Limit; N],
    values: &[f64; N],
    sd: &[f64; N],
    cor: Option<&[[f64; N]; N]>,
    core: impl Fn(&Settings, &[f64; N]) -> Core<N>,
    out: &'static str,
) -> Result<Propagated<f64, N>, UncertainError> {
    check_settings(s)?;
    prop_of(lim, values, sd, cor, |x| core(s, x), out)
}

// ---------------------------------------------------------------- c: maximum velocity

fn c_core(s: &Settings, v: &[f64; 2]) -> Core<2> {
    let k = s.outflow_velocity_sigma_factor;
    let sign = if v[0] < 0.0 { -1.0 } else { 1.0 };
    Core {
        value: libm::fabs(v[0]) + k.value() * v[1],
        grad: [sign, k.value()],
        sets: sets_of(&[(k, v[1])]),
    }
}
const LIM_C: [Limit; 2] = [any_finite("velocity_shift_km_s"), from0("sigma_km_s")];

/// The maximum outflow velocity `|shift| + outflow_velocity_sigma_factor sigma` in km/s (Fiore et al. 2017).
///
/// `velocity_shift_km_s` is any finite number, `sigma_km_s` is at least 0.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::outflow::outflow_max_velocity_km_s;
/// assert_eq!(outflow_max_velocity_km_s(-500.0, 100.0).unwrap(), 700.0);
/// ```
pub fn outflow_max_velocity_km_s(velocity_shift_km_s: f64, sigma_km_s: f64) -> Result<f64, Error> {
    outflow_max_velocity_km_s_with(&Settings::DEFAULT, velocity_shift_km_s, sigma_km_s)
}

/// The same with the settings of the caller.
///
/// # Errors
/// As `outflow_max_velocity_km_s`; `OutOfRange` for a bad setting.
pub fn outflow_max_velocity_km_s_with(
    s: &Settings,
    velocity_shift_km_s: f64,
    sigma_km_s: f64,
) -> Result<f64, Error> {
    with_n(
        s,
        &LIM_C,
        &[velocity_shift_km_s, sigma_km_s],
        c_core,
        "velocity_shift_km_s",
    )
}

/// The same with a standard deviation. A shift within 2 standard deviations of 0 is near the bend of
/// `|shift|`: the result has the warning `near_limit` for `velocity_shift_km_s` (the step across the bend is 0).
///
/// # Errors
/// As `outflow_max_velocity_km_s`; `BadStdDev` for a bad standard deviation.
pub fn outflow_max_velocity_km_s_u(
    s: &Settings,
    velocity_shift_km_s: Measured<f64>,
    sigma_km_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    Ok(outflow_max_velocity_km_s_propagate(
        s,
        &[velocity_shift_km_s.value(), sigma_km_s.value()],
        &[velocity_shift_km_s.std_dev(), sigma_km_s.std_dev()],
        None,
    )?
    .output)
}

/// The low-level form: correlated inputs and the gradient.
///
/// # Errors
/// As `outflow_max_velocity_km_s_u`, and `BadCorrelation`.
pub fn outflow_max_velocity_km_s_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let mut p = prop_n(
        s,
        &LIM_C,
        values,
        std_devs,
        correlation,
        c_core,
        "velocity_shift_km_s",
    )?;
    if p.output.warning.is_none() && std_devs[0] > 0.0 && libm::fabs(values[0]) <= 2.0 * std_devs[0]
    {
        p.output.warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "velocity_shift_km_s",
        });
    }
    Ok(p)
}

// ---------------------------------------------------------------- d, e: ionised gas mass

fn mass_value(set: &LineGasMass, c: Measured<f64>, l: f64, n: f64, x: f64) -> (f64, f64) {
    let ten = libm::pow(10.0, x);
    let value = set.mass_msun.value() * c.value() * l * set.density_ref_cm3.value()
        / (set.luminosity_ref_erg_s.value() * n * ten);
    (value, ten)
}

fn sets_mass(set: &LineGasMass, c: Measured<f64>, value: f64) -> [(f64, f64); 8] {
    sets_of(&[
        (set.mass_msun, value / set.mass_msun.value()),
        (
            set.luminosity_ref_erg_s,
            -value / set.luminosity_ref_erg_s.value(),
        ),
        (set.density_ref_cm3, value / set.density_ref_cm3.value()),
        (c, value / c.value()),
    ])
}

fn balmer_set(s: &Settings, line: GasMassLine) -> Result<LineGasMass, Error> {
    match line {
        GasMassLine::Hbeta => Ok(s.gas_mass_hbeta),
        GasMassLine::Halpha => Ok(s.gas_mass_halpha),
        _ => Err(Error::OutOfRange { argument: "line" }),
    }
}

fn d_core(set: LineGasMass) -> impl Fn(&Settings, &[f64; 2]) -> Core<2> {
    move |s, v| {
        let c = s.density_condensation_factor;
        let (value, _) = mass_value(&set, c, v[0], v[1], 0.0);
        Core {
            value,
            grad: [value / v[0], -value / v[1]],
            sets: sets_mass(&set, c, value),
        }
    }
}
const LIM_D: [Limit; 2] = [above0("luminosity_erg_s"), above0("density_cm3")];

/// The ionised gas mass in solar masses from a Balmer line luminosity: the set of `gas_mass_hbeta` or
/// `gas_mass_halpha` (for `line` = `Hbeta` or `Halpha`), times `density_condensation_factor`.
///
/// `luminosity_erg_s` (corrected for dust) and `density_cm3` are above 0. The mass is proportional to
/// 1 / density: the density is a choice of the user.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range, and for `line` = `Oiii5007` (use
/// `ionised_gas_mass_oiii_msun`).
///
/// ```
/// use ricemath_agn::{outflow::ionised_gas_mass_balmer_msun, settings::GasMassLine};
/// let m = ionised_gas_mass_balmer_msun(GasMassLine::Hbeta, 1.0e44, 500.0).unwrap();
/// assert!((m / 1.7e9 - 1.0).abs() < 1e-12);
/// ```
pub fn ionised_gas_mass_balmer_msun(
    line: GasMassLine,
    luminosity_erg_s: f64,
    density_cm3: f64,
) -> Result<f64, Error> {
    ionised_gas_mass_balmer_msun_with(&Settings::DEFAULT, line, luminosity_erg_s, density_cm3)
}

/// The same with the settings of the caller.
///
/// # Errors
/// As `ionised_gas_mass_balmer_msun`.
pub fn ionised_gas_mass_balmer_msun_with(
    s: &Settings,
    line: GasMassLine,
    luminosity_erg_s: f64,
    density_cm3: f64,
) -> Result<f64, Error> {
    let set = balmer_set(s, line)?;
    with_n(
        s,
        &LIM_D,
        &[luminosity_erg_s, density_cm3],
        |t, v| d_core(set)(t, v),
        "luminosity_erg_s",
    )
}

/// The same with standard deviations (the coefficients of the set and the condensation factor count).
///
/// # Errors
/// As `ionised_gas_mass_balmer_msun`; `BadStdDev` for a bad standard deviation.
pub fn ionised_gas_mass_balmer_msun_u(
    s: &Settings,
    line: GasMassLine,
    luminosity_erg_s: Measured<f64>,
    density_cm3: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let set = balmer_set(s, line)?;
    u_n(
        s,
        &LIM_D,
        [luminosity_erg_s, density_cm3],
        |t, v| d_core(set)(t, v),
        "luminosity_erg_s",
    )
}

/// The low-level form: correlated inputs and the gradient.
///
/// # Errors
/// As `ionised_gas_mass_balmer_msun_u`, and `BadCorrelation`.
pub fn ionised_gas_mass_balmer_msun_propagate(
    s: &Settings,
    line: GasMassLine,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let set = balmer_set(s, line)?;
    prop_n(
        s,
        &LIM_D,
        values,
        std_devs,
        correlation,
        |t, v| d_core(set)(t, v),
        "luminosity_erg_s",
    )
}

fn e_core(s: &Settings, v: &[f64; 3]) -> Core<3> {
    let set = s.gas_mass_oiii;
    let c = s.density_condensation_factor;
    let (value, _) = mass_value(&set, c, v[0], v[1], v[2]);
    Core {
        value,
        grad: [
            value / v[0],
            -value / v[1],
            -value * core::f64::consts::LN_10,
        ],
        sets: sets_mass(&set, c, value),
    }
}
const LIM_E: [Limit; 3] = [
    above0("luminosity_erg_s"),
    above0("density_cm3"),
    any_finite("log_oxygen_to_solar"),
];

/// The ionised gas mass in solar masses from the [O III] 5007 luminosity: the set of `gas_mass_oiii` times
/// `density_condensation_factor`, divided by `10^log_oxygen_to_solar`.
///
/// `log_oxygen_to_solar` is log10 of the oxygen abundance in units of the solar one (0 for solar); it is any
/// finite number. `luminosity_erg_s` (corrected for dust) and `density_cm3` are above 0. The mass is
/// proportional to 1 / density: the density is a choice of the user.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::outflow::ionised_gas_mass_oiii_msun;
/// let m = ionised_gas_mass_oiii_msun(1.0e44, 500.0, 0.0).unwrap();
/// assert!((m / 0.8e8 - 1.0).abs() < 1e-12);
/// ```
pub fn ionised_gas_mass_oiii_msun(
    luminosity_erg_s: f64,
    density_cm3: f64,
    log_oxygen_to_solar: f64,
) -> Result<f64, Error> {
    ionised_gas_mass_oiii_msun_with(
        &Settings::DEFAULT,
        luminosity_erg_s,
        density_cm3,
        log_oxygen_to_solar,
    )
}

/// The same with the settings of the caller.
///
/// # Errors
/// As `ionised_gas_mass_oiii_msun`.
pub fn ionised_gas_mass_oiii_msun_with(
    s: &Settings,
    luminosity_erg_s: f64,
    density_cm3: f64,
    log_oxygen_to_solar: f64,
) -> Result<f64, Error> {
    with_n(
        s,
        &LIM_E,
        &[luminosity_erg_s, density_cm3, log_oxygen_to_solar],
        e_core,
        "luminosity_erg_s",
    )
}

/// The same with standard deviations.
///
/// # Errors
/// As `ionised_gas_mass_oiii_msun`; `BadStdDev` for a bad standard deviation.
pub fn ionised_gas_mass_oiii_msun_u(
    s: &Settings,
    luminosity_erg_s: Measured<f64>,
    density_cm3: Measured<f64>,
    log_oxygen_to_solar: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    u_n(
        s,
        &LIM_E,
        [luminosity_erg_s, density_cm3, log_oxygen_to_solar],
        e_core,
        "luminosity_erg_s",
    )
}

/// The low-level form: correlated inputs and the gradient.
///
/// # Errors
/// As `ionised_gas_mass_oiii_msun_u`, and `BadCorrelation`.
pub fn ionised_gas_mass_oiii_msun_propagate(
    s: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    prop_n(
        s,
        &LIM_E,
        values,
        std_devs,
        correlation,
        e_core,
        "luminosity_erg_s",
    )
}

// ---------------------------------------------------------------- f, g, h: rates and power

fn f_core(s: &Settings, v: &[f64; 3]) -> Core<3> {
    let b = s.outflow_geometry_factor;
    let (pc, jy) = (s.constants.parsec, s.constants.julian_year);
    // km/s over kpc: the factors 1e3 of km and of kpc cancel.
    let k = b.value() * jy.value() / pc.value();
    let value = k * v[0] * v[1] / v[2];
    Core {
        value,
        grad: [k * v[1] / v[2], k * v[0] / v[2], -value / v[2]],
        sets: sets_of(&[
            (b, value / b.value()),
            (pc, -value / pc.value()),
            (jy, value / jy.value()),
        ]),
    }
}
const LIM_F: [Limit; 3] = [
    from0("mass_msun"),
    from0("velocity_km_s"),
    above0("radius_kpc"),
];

/// The mass outflow rate `B M v / R` in solar masses per year, with `B` = `outflow_geometry_factor` (3: the
/// local rate of a filled sphere or cone, Fiore et al. 2017; 1: the mass divided by the flow time,
/// Carniani et al. 2015).
///
/// `mass_msun` and `velocity_km_s` are at least 0, `radius_kpc` is above 0. A mass from a line luminosity is
/// proportional to 1 / density, and so is this rate; it also depends on the geometry factor. Both are choices
/// of the user.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::outflow::mass_outflow_rate_msun_yr;
/// let rate = mass_outflow_rate_msun_yr(1.0e8, 1000.0, 1.0).unwrap();
/// assert!(rate > 0.0);
/// ```
pub fn mass_outflow_rate_msun_yr(
    mass_msun: f64,
    velocity_km_s: f64,
    radius_kpc: f64,
) -> Result<f64, Error> {
    mass_outflow_rate_msun_yr_with(&Settings::DEFAULT, mass_msun, velocity_km_s, radius_kpc)
}

/// The same with the settings of the caller.
///
/// # Errors
/// As `mass_outflow_rate_msun_yr`.
pub fn mass_outflow_rate_msun_yr_with(
    s: &Settings,
    mass_msun: f64,
    velocity_km_s: f64,
    radius_kpc: f64,
) -> Result<f64, Error> {
    with_n(
        s,
        &LIM_F,
        &[mass_msun, velocity_km_s, radius_kpc],
        f_core,
        "mass_msun",
    )
}

/// The same with standard deviations.
///
/// # Errors
/// As `mass_outflow_rate_msun_yr`; `BadStdDev` for a bad standard deviation.
pub fn mass_outflow_rate_msun_yr_u(
    s: &Settings,
    mass_msun: Measured<f64>,
    velocity_km_s: Measured<f64>,
    radius_kpc: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    u_n(
        s,
        &LIM_F,
        [mass_msun, velocity_km_s, radius_kpc],
        f_core,
        "mass_msun",
    )
}

/// The low-level form: correlated inputs and the gradient.
///
/// # Errors
/// As `mass_outflow_rate_msun_yr_u`, and `BadCorrelation`.
pub fn mass_outflow_rate_msun_yr_propagate(
    s: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    prop_n(
        s,
        &LIM_F,
        values,
        std_devs,
        correlation,
        f_core,
        "mass_msun",
    )
}

fn g_core(s: &Settings, v: &[f64; 3]) -> Core<3> {
    let m = s.constants.solar_mass();
    let jy = s.constants.julian_year;
    let k = ERG_PER_JOULE * m.value() / jy.value() * M_PER_KM * M_PER_KM / 2.0;
    let q = v[1] * v[1] + 3.0 * v[2] * v[2];
    let value = k * v[0] * q;
    Core {
        value,
        grad: [k * q, k * v[0] * 2.0 * v[1], k * v[0] * 6.0 * v[2]],
        sets: sets_of(&[(m, value / m.value()), (jy, -value / jy.value())]),
    }
}
const LIM_G: [Limit; 3] = [
    from0("mass_rate_msun_yr"),
    from0("velocity_km_s"),
    from0("sigma_km_s"),
];

/// The kinetic power `(Mdot / 2) (v^2 + 3 sigma^2)` in erg/s, with `sigma` the velocity dispersion along one
/// axis. For `sigma` 0 it is `Mdot v^2 / 2`. All three arguments are at least 0.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::outflow::outflow_kinetic_power_erg_s;
/// let p = outflow_kinetic_power_erg_s(100.0, 1000.0, 0.0).unwrap();
/// assert!(p > 1.0e43 && p < 1.0e45);
/// ```
///
/// # References
///
/// Method: `docs/methods/outflow.md#outflow_kinetic_power_erg_s`.
/// - No published source: derived.
pub fn outflow_kinetic_power_erg_s(
    mass_rate_msun_yr: f64,
    velocity_km_s: f64,
    sigma_km_s: f64,
) -> Result<f64, Error> {
    outflow_kinetic_power_erg_s_with(
        &Settings::DEFAULT,
        mass_rate_msun_yr,
        velocity_km_s,
        sigma_km_s,
    )
}

/// The same with the settings of the caller.
///
/// # Errors
/// As `outflow_kinetic_power_erg_s`.
///
/// # References
///
/// Same method and sources as `outflow_kinetic_power_erg_s`.
pub fn outflow_kinetic_power_erg_s_with(
    s: &Settings,
    mass_rate_msun_yr: f64,
    velocity_km_s: f64,
    sigma_km_s: f64,
) -> Result<f64, Error> {
    with_n(
        s,
        &LIM_G,
        &[mass_rate_msun_yr, velocity_km_s, sigma_km_s],
        g_core,
        "mass_rate_msun_yr",
    )
}

/// The same with standard deviations.
///
/// # Errors
/// As `outflow_kinetic_power_erg_s`; `BadStdDev` for a bad standard deviation.
///
/// # References
///
/// Same method and sources as `outflow_kinetic_power_erg_s`.
pub fn outflow_kinetic_power_erg_s_u(
    s: &Settings,
    mass_rate_msun_yr: Measured<f64>,
    velocity_km_s: Measured<f64>,
    sigma_km_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    u_n(
        s,
        &LIM_G,
        [mass_rate_msun_yr, velocity_km_s, sigma_km_s],
        g_core,
        "mass_rate_msun_yr",
    )
}

/// The low-level form: correlated inputs and the gradient.
///
/// # Errors
/// As `outflow_kinetic_power_erg_s_u`, and `BadCorrelation`.
///
/// # References
///
/// Same method and sources as `outflow_kinetic_power_erg_s`.
pub fn outflow_kinetic_power_erg_s_propagate(
    s: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    prop_n(
        s,
        &LIM_G,
        values,
        std_devs,
        correlation,
        g_core,
        "mass_rate_msun_yr",
    )
}

fn h_core(s: &Settings, v: &[f64; 2]) -> Core<2> {
    let m = s.constants.solar_mass();
    let jy = s.constants.julian_year;
    let k = DYN_PER_NEWTON * m.value() / jy.value() * M_PER_KM;
    let value = k * v[0] * v[1];
    Core {
        value,
        grad: [k * v[1], k * v[0]],
        sets: sets_of(&[(m, value / m.value()), (jy, -value / jy.value())]),
    }
}
const LIM_H: [Limit; 2] = [from0("mass_rate_msun_yr"), from0("velocity_km_s")];

/// The momentum rate `Mdot v` in dyn. Both arguments are at least 0.
///
/// To compare it with the radiation momentum rate, divide it by `L / c` with `L` in erg/s and `c` in cm/s
/// (`constants.speed_of_light` times 100).
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::outflow::outflow_momentum_rate_dyn;
/// let p = outflow_momentum_rate_dyn(100.0, 1000.0).unwrap();
/// let l_over_c = 1.0e46 / 2.99792458e10;
/// assert!(p / l_over_c > 0.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/outflow.md#outflow_momentum_rate_dyn`.
/// - No published source: definition.
pub fn outflow_momentum_rate_dyn(mass_rate_msun_yr: f64, velocity_km_s: f64) -> Result<f64, Error> {
    outflow_momentum_rate_dyn_with(&Settings::DEFAULT, mass_rate_msun_yr, velocity_km_s)
}

/// The same with the settings of the caller.
///
/// # Errors
/// As `outflow_momentum_rate_dyn`.
///
/// # References
///
/// Same method and sources as `outflow_momentum_rate_dyn`.
pub fn outflow_momentum_rate_dyn_with(
    s: &Settings,
    mass_rate_msun_yr: f64,
    velocity_km_s: f64,
) -> Result<f64, Error> {
    with_n(
        s,
        &LIM_H,
        &[mass_rate_msun_yr, velocity_km_s],
        h_core,
        "mass_rate_msun_yr",
    )
}

/// The same with standard deviations.
///
/// # Errors
/// As `outflow_momentum_rate_dyn`; `BadStdDev` for a bad standard deviation.
///
/// # References
///
/// Same method and sources as `outflow_momentum_rate_dyn`.
pub fn outflow_momentum_rate_dyn_u(
    s: &Settings,
    mass_rate_msun_yr: Measured<f64>,
    velocity_km_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    u_n(
        s,
        &LIM_H,
        [mass_rate_msun_yr, velocity_km_s],
        h_core,
        "mass_rate_msun_yr",
    )
}

/// The low-level form: correlated inputs and the gradient.
///
/// # Errors
/// As `outflow_momentum_rate_dyn_u`, and `BadCorrelation`.
///
/// # References
///
/// Same method and sources as `outflow_momentum_rate_dyn`.
pub fn outflow_momentum_rate_dyn_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    prop_n(
        s,
        &LIM_H,
        values,
        std_devs,
        correlation,
        h_core,
        "mass_rate_msun_yr",
    )
}

// ---------------------------------------------------------------- a, b: line profile measures

/// The percentile velocities and the widths of a line profile. Velocities increase to the red.
///
/// ```
/// use ricemath_agn::outflow::LineVelocities;
/// let v = LineVelocities { v05_km_s: -2.0, v10_km_s: -1.0, v50_km_s: 0.0, v90_km_s: 1.0, v95_km_s: 2.0,
///     w80_km_s: 2.0, w90_km_s: 4.0, offset_km_s: 0.0, asymmetry: 0.0 };
/// assert_eq!(v.w80_km_s, v.v90_km_s - v.v10_km_s);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineVelocities {
    /// The velocity below which 5 per cent of the line flux lies.
    pub v05_km_s: f64,
    /// 10 per cent.
    pub v10_km_s: f64,
    /// 50 per cent.
    pub v50_km_s: f64,
    /// 90 per cent.
    pub v90_km_s: f64,
    /// 95 per cent.
    pub v95_km_s: f64,
    /// `v90 - v10`.
    pub w80_km_s: f64,
    /// `v95 - v05`.
    pub w90_km_s: f64,
    /// `(v05 + v95) / 2`.
    pub offset_km_s: f64,
    /// `((v90 - v50) - (v50 - v10)) / w80`; a blue wing gives a negative value.
    pub asymmetry: f64,
}

/// The same fields as `LineVelocities`, each with a standard deviation (or `Unavailable`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineVelocitiesU {
    /// See `LineVelocities::v05_km_s`.
    pub v05_km_s: Field<f64>,
    /// See `LineVelocities::v10_km_s`.
    pub v10_km_s: Field<f64>,
    /// See `LineVelocities::v50_km_s`.
    pub v50_km_s: Field<f64>,
    /// See `LineVelocities::v90_km_s`.
    pub v90_km_s: Field<f64>,
    /// See `LineVelocities::v95_km_s`.
    pub v95_km_s: Field<f64>,
    /// See `LineVelocities::w80_km_s`.
    pub w80_km_s: Field<f64>,
    /// See `LineVelocities::w90_km_s`.
    pub w90_km_s: Field<f64>,
    /// See `LineVelocities::offset_km_s`.
    pub offset_km_s: Field<f64>,
    /// See `LineVelocities::asymmetry`.
    pub asymmetry: Field<f64>,
}

fn derived(v: [f64; 5]) -> LineVelocities {
    let w80 = v[3] - v[1];
    LineVelocities {
        v05_km_s: v[0],
        v10_km_s: v[1],
        v50_km_s: v[2],
        v90_km_s: v[3],
        v95_km_s: v[4],
        w80_km_s: w80,
        w90_km_s: v[4] - v[0],
        offset_km_s: f64::midpoint(v[0], v[4]),
        asymmetry: ((v[3] - v[2]) - (v[2] - v[1])) / w80,
    }
}

/// Coefficients of the nine outputs as linear forms of the five percentile velocities (the asymmetry
/// is linearised at the nominal point).
fn coefficients(v: &LineVelocities) -> [[f64; 5]; 9] {
    let (w, a) = (v.w80_km_s, v.asymmetry);
    [
        [1.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 1.0],
        [0.0, -1.0, 0.0, 1.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0, 1.0],
        [0.5, 0.0, 0.0, 0.0, 0.5],
        [0.0, (1.0 + a) / w, -2.0 / w, (1.0 - a) / w, 0.0],
    ]
}

/// Builds the `_u` result from the covariance of the five percentile velocities. The derivatives of one
/// output are combined for all inputs before they are squared.
fn finish_u(v: [f64; 5], cov: &[[f64; 5]; 5], ok: [bool; 5]) -> LineVelocitiesU {
    let d = derived(v);
    let co = coefficients(&d);
    let vals = [
        d.v05_km_s,
        d.v10_km_s,
        d.v50_km_s,
        d.v90_km_s,
        d.v95_km_s,
        d.w80_km_s,
        d.w90_km_s,
        d.offset_km_s,
        d.asymmetry,
    ];
    let field = |o: usize| -> Field<f64> {
        let mut var = 0.0;
        let mut scales = [0.0; 5];
        for a in 0..5 {
            scales[a] = co[o][a] * libm::sqrt(cov[a][a].max(0.0));
        }
        for a in 0..5 {
            if co[o][a] != 0.0 && !ok[a] {
                return Err(Unavailable {
                    reason: "the line flux is 0 at a percentile velocity: no finite derivative",
                });
            }
            for b in 0..5 {
                if co[o][a] != 0.0 && co[o][b] != 0.0 && cov[a][b] != 0.0 {
                    var += co[o][a] * co[o][b] * cov[a][b];
                }
            }
        }
        Ok(Uncertain {
            value: vals[o],
            std_dev: if var.is_finite() {
                libm::sqrt(var.max(0.0))
            } else {
                let scale = scales.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
                if !scale.is_finite() || scale == 0.0 {
                    return Err(Unavailable {
                        reason: "covariance overflow has no finite scale",
                    });
                }
                let mut normalized_variance = 0.0;
                for a in 0..5 {
                    for b in 0..5 {
                        if scales[a] != 0.0 && scales[b] != 0.0 && cov[a][b] != 0.0 {
                            normalized_variance += (co[o][a] * libm::sqrt(cov[a][a].max(0.0))
                                / scale)
                                * (co[o][b] * libm::sqrt(cov[b][b].max(0.0)) / scale)
                                * (cov[a][b]
                                    / (libm::sqrt(cov[a][a].max(0.0))
                                        * libm::sqrt(cov[b][b].max(0.0))));
                        }
                    }
                }
                if !normalized_variance.is_finite() {
                    return Err(Unavailable {
                        reason: "scaled covariance is not finite",
                    });
                }
                scale * libm::sqrt(normalized_variance.max(0.0))
            },
            warning: None,
        })
    };
    LineVelocitiesU {
        v05_km_s: field(0),
        v10_km_s: field(1),
        v50_km_s: field(2),
        v90_km_s: field(3),
        v95_km_s: field(4),
        w80_km_s: field(5),
        w90_km_s: field(6),
        offset_km_s: field(7),
        asymmetry: field(8),
    }
}

fn add_outer(cov: &mut [[f64; 5]; 5], dv: &[f64; 5], sd: f64) {
    for a in 0..5 {
        for b in 0..5 {
            cov[a][b] += dv[a] * dv[b] * sd * sd;
        }
    }
}

struct Loc {
    i: usize,
    t: f64,
    flux: f64,
    v: f64,
}

fn check_profile(velocity: &[f64], flux: &[f64]) -> Result<f64, Error> {
    let n = flux.len();
    if n < 2 || velocity.len() != n {
        return Err(Error::OutOfRange {
            argument: "velocity_km_s",
        });
    }
    let mut total = 0.0;
    for k in 0..n {
        if !velocity[k].is_finite() || (k > 0 && velocity[k] <= velocity[k - 1]) {
            return Err(Error::OutOfRange {
                argument: "velocity_km_s",
            });
        }
        if !(flux[k].is_finite() && flux[k] >= 0.0) {
            return Err(Error::OutOfRange { argument: "flux" });
        }
        if k > 0 {
            total += 0.5 * (velocity[k] - velocity[k - 1]) * (flux[k - 1] + flux[k]);
        }
    }
    if total.is_finite() && total > 0.0 {
        Ok(total)
    } else {
        Err(Error::OutOfRange { argument: "flux" })
    }
}

/// Pass 2: the interval and the offset of each percentile (a quadratic in the interval).
fn locate(velocity: &[f64], flux: &[f64], total: f64) -> [Loc; 5] {
    let n = flux.len();
    let last = n - 2;
    let end = |_: usize| Loc {
        i: last,
        t: velocity[n - 1] - velocity[last],
        flux: flux[n - 1],
        v: velocity[n - 1],
    };
    let mut locs = [end(0), end(1), end(2), end(3), end(4)];
    let (mut cum, mut k) = (0.0, 0);
    for i in 0..=last {
        let h = velocity[i + 1] - velocity[i];
        let (g0, g1) = (flux[i], flux[i + 1]);
        let d = 0.5 * h * (g0 + g1);
        while k < 5 && cum + d >= PCT[k] * total {
            let r = (PCT[k] * total - cum).clamp(0.0, d);
            let a = (g1 - g0) / (2.0 * h);
            let den = g0 + libm::sqrt((g0 * g0 + 4.0 * a * r).max(0.0));
            let t = if r > 0.0 && den > 0.0 {
                (2.0 * r / den).min(h)
            } else {
                0.0
            };
            locs[k] = Loc {
                i,
                t,
                flux: g0 + (g1 - g0) * t / h,
                v: velocity[i] + t,
            };
            k += 1;
        }
        cum += d;
    }
    locs
}

/// Measures the percentile velocities of a line profile that is given as samples.
///
/// The flux is linear between the samples, so the cumulative flux is the trapezium sum and is quadratic inside
/// an interval. The percentile `p` is the smallest `v` with `F(v) = p F(end)`. The profile has no continuum:
/// noise with negative samples needs a model profile. The function does not allocate memory (two passes).
/// The form `_u` is `profile_velocities_u`; there is no `_propagate` form (the number of inputs is not fixed).
///
/// `velocity_km_s` is strictly increasing, `flux` has the same length (at least 2), each flux is at least 0
/// and the total is above 0.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::outflow::profile_velocities;
/// let v = [-2.0, -1.0, 0.0, 1.0, 2.0];
/// let f = [0.0, 1.0, 2.0, 1.0, 0.0];
/// let r = profile_velocities(&v, &f).unwrap();
/// assert!(r.v50_km_s.abs() < 1e-12 && r.asymmetry.abs() < 1e-12);
/// ```
pub fn profile_velocities(velocity_km_s: &[f64], flux: &[f64]) -> Result<LineVelocities, Error> {
    let total = check_profile(velocity_km_s, flux)?;
    let l = locate(velocity_km_s, flux, total);
    checked_velocities(derived(l.map(|location| location.v)))
}

/// Reject overflow or a collapsed percentile interval before returning a plain result.
fn checked_velocities(value: LineVelocities) -> Result<LineVelocities, Error> {
    for component in [
        value.v05_km_s,
        value.v10_km_s,
        value.v50_km_s,
        value.v90_km_s,
        value.v95_km_s,
        value.w80_km_s,
        value.w90_km_s,
        value.offset_km_s,
        value.asymmetry,
    ] {
        if component.is_nan() {
            return Err(Error::NotFinite {
                argument: "velocity_km_s",
            });
        }
    }
    Ok(value)
}

/// Check the inputs of `profile_velocities_u` and return the total flux integral.
fn validated_total(velocity_km_s: &[f64], flux: &[Measured<f64>]) -> Result<f64, UncertainError> {
    let n = flux.len();
    if n != velocity_km_s.len() || n < 2 {
        return Err(Error::OutOfRange {
            argument: "velocity_km_s",
        }
        .into());
    }
    for m in flux {
        let s = m.std_dev();
        if !(s.is_finite() && s >= 0.0) {
            return Err(UncertainError::BadStdDev { input: "flux" });
        }
    }
    // The flux values are read one by one: no allocation.
    let total = {
        let mut t = 0.0;
        for k in 0..n {
            let (f0, f1) = (
                if k > 0 { flux[k - 1].value() } else { 0.0 },
                flux[k].value(),
            );
            if !velocity_km_s[k].is_finite() || (k > 0 && velocity_km_s[k] <= velocity_km_s[k - 1])
            {
                return Err(Error::OutOfRange {
                    argument: "velocity_km_s",
                }
                .into());
            }
            if !(f1.is_finite() && f1 >= 0.0) {
                return Err(Error::OutOfRange { argument: "flux" }.into());
            }
            if k > 0 {
                t += 0.5 * (velocity_km_s[k] - velocity_km_s[k - 1]) * (f0 + f1);
            }
        }
        t
    };
    if !(total.is_finite() && total > 0.0) {
        return Err(Error::OutOfRange { argument: "flux" }.into());
    }
    Ok(total)
}

/// `profile_velocities` with a standard deviation for each flux sample (the velocities are exact).
///
/// An output with a flux of 0 at a percentile velocity is `Unavailable`.
///
/// # Errors
/// As `profile_velocities`; `BadStdDev` for a bad standard deviation; the two slices have the same length.
pub fn profile_velocities_u(
    velocity_km_s: &[f64],
    flux: &[Measured<f64>],
) -> Result<LineVelocitiesU, UncertainError> {
    let n = flux.len();
    let total = validated_total(velocity_km_s, flux)?;
    // `locate` takes plain slices: the values are copied into the stack in chunks is not possible, so the
    // percentile search is repeated on the measured values with the same arithmetic.
    let l = locate_measured(velocity_km_s, flux, total);
    let h = |k: usize| {
        if k + 1 < n {
            velocity_km_s[k + 1] - velocity_km_s[k]
        } else {
            0.0
        }
    };
    let hp = |k: usize| {
        if k > 0 {
            velocity_km_s[k] - velocity_km_s[k - 1]
        } else {
            0.0
        }
    };
    let mut cov = [[0.0; 5]; 5];
    for k in 0..n {
        let d_end = f64::midpoint(hp(k), h(k));
        let mut dv = [0.0; 5];
        for (a, loc) in l.iter().enumerate() {
            if loc.flux <= 0.0 {
                continue;
            }
            let hi = velocity_km_s[loc.i + 1] - velocity_km_s[loc.i];
            let d_cum = if k < loc.i {
                f64::midpoint(hp(k), h(k))
            } else if k == loc.i {
                0.5 * hp(k) + loc.t - loc.t * loc.t / (2.0 * hi)
            } else if k == loc.i + 1 {
                loc.t * loc.t / (2.0 * hi)
            } else {
                0.0
            };
            dv[a] = (PCT[a] * d_end - d_cum) / loc.flux;
        }
        add_outer(&mut cov, &dv, flux[k].std_dev());
    }
    let ok = [
        l[0].flux > 0.0,
        l[1].flux > 0.0,
        l[2].flux > 0.0,
        l[3].flux > 0.0,
        l[4].flux > 0.0,
    ];
    Ok(finish_u([l[0].v, l[1].v, l[2].v, l[3].v, l[4].v], &cov, ok))
}

fn locate_measured(velocity: &[f64], flux: &[Measured<f64>], total: f64) -> [Loc; 5] {
    let n = flux.len();
    let last = n - 2;
    let end = |_: usize| Loc {
        i: last,
        t: velocity[n - 1] - velocity[last],
        flux: flux[n - 1].value(),
        v: velocity[n - 1],
    };
    let mut locs = [end(0), end(1), end(2), end(3), end(4)];
    let (mut cum, mut k) = (0.0, 0);
    for i in 0..=last {
        let h = velocity[i + 1] - velocity[i];
        let (g0, g1) = (flux[i].value(), flux[i + 1].value());
        let d = 0.5 * h * (g0 + g1);
        while k < 5 && cum + d >= PCT[k] * total {
            let r = (PCT[k] * total - cum).clamp(0.0, d);
            let a = (g1 - g0) / (2.0 * h);
            let den = g0 + libm::sqrt((g0 * g0 + 4.0 * a * r).max(0.0));
            let t = if r > 0.0 && den > 0.0 {
                (2.0 * r / den).min(h)
            } else {
                0.0
            };
            locs[k] = Loc {
                i,
                t,
                flux: g0 + (g1 - g0) * t / h,
                v: velocity[i] + t,
            };
            k += 1;
        }
        cum += d;
    }
    locs
}

/// One Gaussian component of a line profile.
///
/// ```
/// use ricemath_agn::outflow::GaussianComponent;
/// let c = GaussianComponent { flux: 1.0, velocity_km_s: 0.0, sigma_km_s: 100.0 };
/// assert!(c.sigma_km_s > 0.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaussianComponent {
    /// The integrated flux, in any unit (above 0).
    pub flux: f64,
    /// The centre in km/s (finite).
    pub velocity_km_s: f64,
    /// The standard deviation in km/s (above 0).
    pub sigma_km_s: f64,
}

/// `GaussianComponent` with a standard deviation for each field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaussianComponentU {
    /// The integrated flux.
    pub flux: Measured<f64>,
    /// The centre in km/s.
    pub velocity_km_s: Measured<f64>,
    /// The sigma in km/s.
    pub sigma_km_s: Measured<f64>,
}

fn phi(z: f64) -> f64 {
    0.5 * libm::erfc(-z * core::f64::consts::FRAC_1_SQRT_2)
}

fn pdf(z: f64) -> f64 {
    libm::exp(-0.5 * z * z) / libm::sqrt(2.0 * core::f64::consts::PI)
}

/// `z` with `Phi(z) = p`, by bisection (it cannot fail).
fn probit(p: f64) -> f64 {
    let (mut lo, mut hi) = (-40.0, 40.0);
    for _ in 0..200 {
        let mid = f64::midpoint(lo, hi);
        if phi(mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    f64::midpoint(lo, hi)
}

fn check_components(n: usize, get: impl Fn(usize) -> (f64, f64, f64)) -> Result<(), Error> {
    if n == 0 {
        return Err(Error::OutOfRange {
            argument: "components",
        });
    }
    for i in 0..n {
        let (f, v, s) = get(i);
        if !(f.is_finite() && f > 0.0) {
            return Err(Error::OutOfRange { argument: "flux" });
        }
        if !v.is_finite() {
            return Err(Error::OutOfRange {
                argument: "velocity_km_s",
            });
        }
        if !(s.is_finite() && s > 0.0) {
            return Err(Error::OutOfRange {
                argument: "sigma_km_s",
            });
        }
    }
    Ok(())
}

/// The root of the sum of Gaussians for the fraction `p`: a bracketed Newton iteration (bisection when the
/// Newton step leaves the bracket), which cannot fail.
fn gauss_root(n: usize, get: &impl Fn(usize) -> (f64, f64, f64), p: f64) -> f64 {
    let z = probit(p);
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut total = 0.0;
    for i in 0..n {
        let (f, mu, s) = get(i);
        lo = lo.min(mu + z * s);
        hi = hi.max(mu + z * s);
        total += f;
    }
    let g = |v: f64| -> (f64, f64) {
        let (mut val, mut der) = (-p * total, 0.0);
        for i in 0..n {
            let (f, mu, s) = get(i);
            let zi = (v - mu) / s;
            val += f * phi(zi);
            der += f * pdf(zi) / s;
        }
        (val, der)
    };
    let mut v = f64::midpoint(lo, hi);
    for _ in 0..200 {
        let (val, der) = g(v);
        if val == 0.0 {
            return v;
        }
        if val < 0.0 {
            lo = v;
        } else {
            hi = v;
        }
        let newton = v - val / der;
        let next = if der > 0.0 && newton > lo && newton < hi {
            newton
        } else {
            f64::midpoint(lo, hi)
        };
        let done = libm::fabs(next - v) <= 4.0 * f64::EPSILON * libm::fabs(next);
        v = next;
        if done || hi - lo <= 2.0 * f64::EPSILON * libm::fabs(v) {
            break;
        }
    }
    v
}

/// Measures the percentile velocities of a profile that is a sum of Gaussians.
///
/// The percentile `p` solves `sum_i flux_i Phi((v - velocity_i) / sigma_i) = p sum_i flux_i`. The root lies
/// between the smallest and the largest value of `velocity_i + z_p sigma_i` (`Phi(z_p) = p`); a bracketed
/// iteration finds it. The form `_u` is `gaussian_sum_velocities_u`; there is no `_propagate` form.
///
/// At least 1 component; each `flux` and `sigma_km_s` is above 0 and each velocity is finite.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// use ricemath_agn::outflow::{gaussian_sum_velocities, GaussianComponent};
/// let c = [GaussianComponent { flux: 2.0, velocity_km_s: 100.0, sigma_km_s: 50.0 }];
/// let r = gaussian_sum_velocities(&c).unwrap();
/// assert!((r.v50_km_s - 100.0).abs() < 1e-9);
/// ```
pub fn gaussian_sum_velocities(components: &[GaussianComponent]) -> Result<LineVelocities, Error> {
    let get = |i: usize| {
        (
            components[i].flux,
            components[i].velocity_km_s,
            components[i].sigma_km_s,
        )
    };
    check_components(components.len(), get)?;
    let n = components.len();
    let mut v = [0.0; 5];
    for (o, &p) in v.iter_mut().zip(&PCT) {
        *o = gauss_root(n, &get, p);
    }
    checked_velocities(derived(v))
}

/// `gaussian_sum_velocities` with a standard deviation for each field of each component (implicit derivative).
///
/// # Errors
/// As `gaussian_sum_velocities`; `BadStdDev` for a bad standard deviation.
pub fn gaussian_sum_velocities_u(
    components: &[GaussianComponentU],
) -> Result<LineVelocitiesU, UncertainError> {
    let get = |i: usize| {
        (
            components[i].flux.value(),
            components[i].velocity_km_s.value(),
            components[i].sigma_km_s.value(),
        )
    };
    let n = components.len();
    check_components(n, get)?;
    for c in components {
        for m in [c.flux, c.velocity_km_s, c.sigma_km_s] {
            if !(m.std_dev().is_finite() && m.std_dev() >= 0.0) {
                return Err(UncertainError::BadStdDev {
                    input: "components",
                });
            }
        }
    }
    let mut v = [0.0; 5];
    for (o, &p) in v.iter_mut().zip(&PCT) {
        *o = gauss_root(n, &get, p);
    }
    let mut dgdv = [0.0; 5];
    for (a, dg) in dgdv.iter_mut().enumerate() {
        for i in 0..n {
            let (f, mu, s) = get(i);
            *dg += f * pdf((v[a] - mu) / s) / s;
        }
    }
    let ok = [
        dgdv[0] > 0.0,
        dgdv[1] > 0.0,
        dgdv[2] > 0.0,
        dgdv[3] > 0.0,
        dgdv[4] > 0.0,
    ];
    let mut cov = [[0.0; 5]; 5];
    for (i, c) in components.iter().enumerate() {
        let (f, mu, s) = get(i);
        let (mut df, mut dmu, mut ds) = ([0.0; 5], [0.0; 5], [0.0; 5]);
        for a in 0..5 {
            if !ok[a] {
                continue;
            }
            let z = (v[a] - mu) / s;
            let w = f * pdf(z) / s;
            df[a] = -(phi(z) - PCT[a]) / dgdv[a];
            dmu[a] = w / dgdv[a];
            ds[a] = w * z / dgdv[a];
        }
        add_outer(&mut cov, &df, c.flux.std_dev());
        add_outer(&mut cov, &dmu, c.velocity_km_s.std_dev());
        add_outer(&mut cov, &ds, c.sigma_km_s.std_dev());
    }
    Ok(finish_u(v, &cov, ok))
}

#[rustfmt::skip]
#[path = "generated/outflow.rs"]
mod forms;
pub use forms::*;
