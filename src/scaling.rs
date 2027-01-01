//! Scaling relations of the black hole mass with the host galaxy, and the sphere of influence.
//!
//! The kind `HostScaling` has one named set for each relation of the sources in
//! `spec/calibrations/shipped.tsv`. With x the property of the host galaxy, the form is
//! `log10(M / Msun) = zero_point + log10(coefficient mass_unit_msun) + exponent log10(x / reference)`.
//! The unit of `reference` is the unit of x: km/s for a velocity dispersion, solar masses for a mass, solar
//! luminosities of the band for a luminosity. These records give a sample and no numeric range of x, so both
//! limits of a set are infinite and the documentation of the set (`docs/pages/calibrations.md`) describes the
//! sample.
//!
//! A relation is a fit of M on x. Solved for x it is not the best estimate of x from M, so this module has no
//! inverse function.
//!
//! | Set | Property x | Unit of x |
//! |---|---|---|
//! | `kh13_msigma`, `mm13_msigma_*`, `gultekin09_msigma_all`, `gsh20_msigma_*`, `vdbosch16_msigma` | stellar velocity dispersion | km/s |
//! | `kh13_mbulge`, `mm13_mbulge_dyn` | bulge mass | Msun |
//! | `kh13_mlk` | K-band bulge luminosity | Lsun (K band) |
//! | `mm13_ml_early`, `gultekin09_ml_v` | V-band luminosity | Lsun (V band) |
//! | `gsh20_mstar_*`, `rv15_*` | total stellar mass of the galaxy | Msun |
//!
//! A total stellar mass and a bulge mass are different inputs.

use crate::error::Error;
use crate::exact::ratio;
use crate::settings::Settings;
use crate::uncertain::{Budget, Measured, Propagated, Uncertain, UncertainError};
use crate::virial::{
    Core, Limit, NO_SET, above0, budget, check_settings, parts, plain, propagated, split,
};
use core::f64::consts::{LN_10, PI};

/// One coefficient of a set that has no standard deviation: exact.
const fn ex(v: f64) -> Measured<f64> {
    Measured::<f64>::constant(v, 0.0)
}

/// The kind of set for the scaling of the black hole mass with a property x of the host galaxy:
/// `log10(M / Msun) = zero_point + log10(coefficient mass_unit_msun) + exponent log10(x / reference)`.
///
/// A coefficient that a source does not print is exact and neutral: `zero_point` 0, `coefficient` 1,
/// `mass_unit_msun` 1. The ranges: `coefficient`, `mass_unit_msun` and `reference` are above 0; `exponent` is
/// -10 to 10; `zero_point` is -100 to 100.
///
/// ```
/// use ricemath_agn::settings::HostScaling;
/// assert_eq!(HostScaling::KH13_MSIGMA.key, "kh13_msigma");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostScaling {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The zero point (log10).
    pub zero_point: Measured<f64>,
    /// A linear coefficient (1 when the source has none).
    pub coefficient: Measured<f64>,
    /// The unit of the mass in solar masses (1 when the source has none).
    pub mass_unit_msun: Measured<f64>,
    /// The exponent of the host property.
    pub exponent: Measured<f64>,
    /// The reference value of the host property, in the unit of the property.
    pub reference: Measured<f64>,
    /// The intrinsic scatter in dex of the record.
    pub scatter: f64,
    /// Smallest log10 of the host property of the fit (`-inf`: no limit).
    pub valid_min_log_host_property: f64,
    /// Largest log10 of the host property of the fit (`inf`: no limit).
    pub valid_max_log_host_property: f64,
}

/// One named set: exact reference, no limit of the range.
const fn host(
    names: (&'static str, &'static str),
    zero_point: Measured<f64>,
    coefficient: Measured<f64>,
    mass_unit_msun: f64,
    exponent: Measured<f64>,
    reference: f64,
    scatter: f64,
) -> HostScaling {
    let (key, citation) = names;
    HostScaling {
        key,
        citation,
        zero_point,
        coefficient,
        mass_unit_msun: ex(mass_unit_msun),
        exponent,
        reference: ex(reference),
        scatter,
        valid_min_log_host_property: f64::NEG_INFINITY,
        valid_max_log_host_property: f64::INFINITY,
    }
}

impl HostScaling {
    /// `kh13_msigma`: Section 6.6, Eq. 3 (log form).
    pub const KH13_MSIGMA: Self = host(
        (
            "kh13_msigma",
            "Kormendy & Ho 2013, arXiv:1304.7762 Section 6.6, Eq. 3 (log form); read: direct",
        ),
        Measured::<f64>::constant(-0.510, 0.049), // exact-ok: a printed negative number of the source (shipped.tsv holds -0.510)
        ex(1.0),
        1e9,
        Measured::<f64>::constant(4.377, 0.290),
        200.0,
        0.29,
    );
    /// `kh13_mbulge`: Section 6.6.1, Eq. 10 (linear form.
    pub const KH13_MBULGE: Self = host(
        (
            "kh13_mbulge",
            "Kormendy & Ho 2013, arXiv:1304.7762 Section 6.6.1, Eq. 10 (linear form; A is +0.06/-0.05); read: direct",
        ),
        ex(0.0),
        Measured::<f64>::constant(0.49, 0.06),
        1e9,
        Measured::<f64>::constant(1.16, 0.08),
        1e11,
        0.29,
    );
    /// `kh13_mlk`: Section 6.6, Eq. 6 (linear form.
    pub const KH13_MLK: Self = host(
        (
            "kh13_mlk",
            "Kormendy & Ho 2013, arXiv:1304.7762 Section 6.6, Eq. 6 (linear form; A is +0.069/-0.061); read: direct",
        ),
        ex(0.0),
        Measured::<f64>::constant(0.542, 0.069),
        1e9,
        Measured::<f64>::constant(1.21, 0.09),
        1e11,
        0.31,
    );
    /// `mm13_msigma_all`: Table 2, all galaxies.
    pub const MM13_MSIGMA_ALL: Self = host(
        (
            "mm13_msigma_all",
            "McConnell & Ma 2013, arXiv:1211.2816 Table 2, all galaxies; read: direct",
        ),
        Measured::<f64>::constant(8.32, 0.05),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(5.64, 0.32),
        200.0,
        0.38,
    );
    /// `mm13_msigma_early`: Table 2, early-type.
    pub const MM13_MSIGMA_EARLY: Self = host(
        (
            "mm13_msigma_early",
            "McConnell & Ma 2013, arXiv:1211.2816 Table 2, early-type; read: direct",
        ),
        Measured::<f64>::constant(8.39, 0.06),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(5.20, 0.36),
        200.0,
        0.34,
    );
    /// `mm13_msigma_late`: Table 2, late-type.
    pub const MM13_MSIGMA_LATE: Self = host(
        (
            "mm13_msigma_late",
            "McConnell & Ma 2013, arXiv:1211.2816 Table 2, late-type; read: direct",
        ),
        Measured::<f64>::constant(8.07, 0.21),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(5.06, 1.16),
        200.0,
        0.46,
    );
    /// `mm13_ml_early`: Table 2, M-L_V early-type.
    pub const MM13_ML_EARLY: Self = host(
        (
            "mm13_ml_early",
            "McConnell & Ma 2013, arXiv:1211.2816 Table 2, M-L_V early-type; read: direct",
        ),
        Measured::<f64>::constant(9.23, 0.10),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(1.11, 0.13),
        1e11,
        0.49,
    );
    /// `mm13_mbulge_dyn`: Table 2, dynamical bulge masses.
    pub const MM13_MBULGE_DYN: Self = host(
        (
            "mm13_mbulge_dyn",
            "McConnell & Ma 2013, arXiv:1211.2816 Table 2, dynamical bulge masses; read: direct",
        ),
        Measured::<f64>::constant(8.46, 0.08),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(1.05, 0.11),
        1e11,
        0.34,
    );
    /// `gultekin09_msigma_all`: Eq. 7 and the table of fits, full sample.
    pub const GULTEKIN09_MSIGMA_ALL: Self = host(
        (
            "gultekin09_msigma_all",
            "Gultekin et al. 2009, arXiv:0903.4897 Eq. 7 and the table of fits, full sample; read: direct",
        ),
        Measured::<f64>::constant(8.12, 0.08),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(4.24, 0.41),
        200.0,
        0.44,
    );
    /// `gultekin09_ml_v`: Eq. 8, early-type galaxies.
    pub const GULTEKIN09_ML_V: Self = host(
        (
            "gultekin09_ml_v",
            "Gultekin et al. 2009, arXiv:0903.4897 Eq. 8, early-type galaxies; read: direct",
        ),
        Measured::<f64>::constant(8.95, 0.11),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(1.11, 0.18),
        1e11,
        0.38,
    );
    /// `gsh20_msigma_all_lim`: Table 9, M-sigma, all, limits.
    pub const GSH20_MSIGMA_ALL_LIM: Self = host(
        (
            "gsh20_msigma_all_lim",
            "Greene, Strader & Ho 2020, arXiv:1911.09678 Table 9, M-sigma, all, limits; read: direct",
        ),
        Measured::<f64>::constant(7.87, 0.06),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(4.55, 0.23),
        160.0,
        0.55,
    );
    /// `gsh20_msigma_early`: Table 9, M-sigma, early.
    pub const GSH20_MSIGMA_EARLY: Self = host(
        (
            "gsh20_msigma_early",
            "Greene, Strader & Ho 2020, arXiv:1911.09678 Table 9, M-sigma, early; read: direct",
        ),
        Measured::<f64>::constant(8.03, 0.06),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(4.24, 0.25),
        160.0,
        0.43,
    );
    /// `gsh20_msigma_late_lim`: Table 9, M-sigma, late, limits.
    pub const GSH20_MSIGMA_LATE_LIM: Self = host(
        (
            "gsh20_msigma_late_lim",
            "Greene, Strader & Ho 2020, arXiv:1911.09678 Table 9, M-sigma, late, limits; read: direct",
        ),
        Measured::<f64>::constant(7.44, 0.12),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(3.61, 0.50),
        160.0,
        0.58,
    );
    /// `gsh20_mstar_all_lim`: Table 9, M-M_star, all, limits.
    pub const GSH20_MSTAR_ALL_LIM: Self = host(
        (
            "gsh20_mstar_all_lim",
            "Greene, Strader & Ho 2020, arXiv:1911.09678 Table 9, M-M_star, all, limits; read: direct",
        ),
        Measured::<f64>::constant(7.43, 0.09),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(1.61, 0.12),
        3e10,
        0.81,
    );
    /// `gsh20_mstar_early`: Table 9, M-M_star, early.
    pub const GSH20_MSTAR_EARLY: Self = host(
        (
            "gsh20_mstar_early",
            "Greene, Strader & Ho 2020, arXiv:1911.09678 Table 9, M-M_star, early; read: direct",
        ),
        Measured::<f64>::constant(7.89, 0.09),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(1.33, 0.12),
        3e10,
        0.65,
    );
    /// `gsh20_mstar_late_lim`: Table 9, M-M_star, late, limits.
    pub const GSH20_MSTAR_LATE_LIM: Self = host(
        (
            "gsh20_mstar_late_lim",
            "Greene, Strader & Ho 2020, arXiv:1911.09678 Table 9, M-M_star, late, limits; read: direct",
        ),
        Measured::<f64>::constant(6.70, 0.13),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(1.61, 0.24),
        3e10,
        0.65,
    );
    /// `rv15_mbh_mstar_agn`: Eqs. 4 and 5.
    pub const RV15_MBH_MSTAR_AGN: Self = host(
        (
            "rv15_mbh_mstar_agn",
            "Reines & Volonteri 2015, arXiv:1508.06274 Eqs. 4 and 5; read: direct",
        ),
        Measured::<f64>::constant(7.45, 0.08),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(1.05, 0.11),
        1e11,
        0.24,
    );
    /// `rv15_mbh_mstar_ellipticals`: Eqs. 4 and 6.
    pub const RV15_MBH_MSTAR_ELLIPTICALS: Self = host(
        (
            "rv15_mbh_mstar_ellipticals",
            "Reines & Volonteri 2015, arXiv:1508.06274 Eqs. 4 and 6; read: direct",
        ),
        Measured::<f64>::constant(8.95, 0.09),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(1.40, 0.21),
        1e11,
        0.47,
    );
    /// `vdbosch16_msigma`: Eq. 2.
    pub const VDBOSCH16_MSIGMA: Self = host(
        (
            "vdbosch16_msigma",
            "van den Bosch 2016, arXiv:1606.01246 Eq. 2; read: direct",
        ),
        Measured::<f64>::constant(8.32, 0.04),
        ex(1.0),
        1.0,
        Measured::<f64>::constant(5.35, 0.23),
        200.0,
        0.49,
    );

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "kh13_msigma",
        "kh13_mbulge",
        "kh13_mlk",
        "mm13_msigma_all",
        "mm13_msigma_early",
        "mm13_msigma_late",
        "mm13_ml_early",
        "mm13_mbulge_dyn",
        "gultekin09_msigma_all",
        "gultekin09_ml_v",
        "gsh20_msigma_all_lim",
        "gsh20_msigma_early",
        "gsh20_msigma_late_lim",
        "gsh20_mstar_all_lim",
        "gsh20_mstar_early",
        "gsh20_mstar_late_lim",
        "rv15_mbh_mstar_agn",
        "rv15_mbh_mstar_ellipticals",
        "vdbosch16_msigma",
    ];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::HostScaling;
    /// assert!(HostScaling::by_key("kh13_mbulge").is_some());
    /// assert!(HostScaling::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#HostScaling::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        let all = [
            Self::KH13_MSIGMA,
            Self::KH13_MBULGE,
            Self::KH13_MLK,
            Self::MM13_MSIGMA_ALL,
            Self::MM13_MSIGMA_EARLY,
            Self::MM13_MSIGMA_LATE,
            Self::MM13_ML_EARLY,
            Self::MM13_MBULGE_DYN,
            Self::GULTEKIN09_MSIGMA_ALL,
            Self::GULTEKIN09_ML_V,
            Self::GSH20_MSIGMA_ALL_LIM,
            Self::GSH20_MSIGMA_EARLY,
            Self::GSH20_MSIGMA_LATE_LIM,
            Self::GSH20_MSTAR_ALL_LIM,
            Self::GSH20_MSTAR_EARLY,
            Self::GSH20_MSTAR_LATE_LIM,
            Self::RV15_MBH_MSTAR_AGN,
            Self::RV15_MBH_MSTAR_ELLIPTICALS,
            Self::VDBOSCH16_MSIGMA,
        ];
        all.into_iter().find(|s| s.key == key)
    }

    /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "zero_point" => self.zero_point,
            "coefficient" => self.coefficient,
            "mass_unit_msun" => self.mass_unit_msun,
            "exponent" => self.exponent,
            "reference" => self.reference,
            "scatter" => ex(self.scatter),
            "valid_min.log_host_property" => ex(self.valid_min_log_host_property),
            "valid_max.log_host_property" => ex(self.valid_max_log_host_property),
            _ => return None,
        })
    }

    /// True when each coefficient is in its range (see the type).
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#HostScaling::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let pos = |m: Measured<f64>| m.value().is_finite() && m.value() > 0.0;
        let within = |m: Measured<f64>, lim: f64| m.value().is_finite() && m.value().abs() <= lim;
        let sd = |m: Measured<f64>| m.std_dev().is_finite() && m.std_dev() >= 0.0;
        within(self.zero_point, 100.0)
            && within(self.exponent, 10.0)
            && pos(self.coefficient)
            && pos(self.mass_unit_msun)
            && pos(self.reference)
            && [
                self.zero_point,
                self.coefficient,
                self.mass_unit_msun,
                self.exponent,
                self.reference,
            ]
            .into_iter()
            .all(sd)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}

// ---------------------------------------------------------------- a: the form for a set

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "numeric code: the form of the formula"
)]
fn core_a(set: &HostScaling, v: &[f64; 1]) -> Core<1> {
    let x = v[0];
    let (zp, co, un) = (set.zero_point, set.coefficient, set.mass_unit_msun);
    let (e, r) = (set.exponent, set.reference);
    let lx = libm::log10(x / r.value());
    let value = zp.value() + libm::log10(co.value() * un.value()) + e.value() * lx;
    let mut sets = [NO_SET; 8];
    sets[0] = (zp.std_dev(), 1.0);
    sets[1] = (co.std_dev(), 1.0 / (co.value() * LN_10));
    sets[2] = (un.std_dev(), 1.0 / (un.value() * LN_10));
    sets[3] = (e.std_dev(), lx);
    sets[4] = (r.std_dev(), -e.value() / (r.value() * LN_10));
    Core {
        value,
        grad: [e.value() / (x * LN_10)],
        sets,
    }
}

const LIM_A: [Limit; 1] = [above0("host_property")];

fn calibration_a(set: &HostScaling) -> [(f64, f64); 1] {
    [(
        set.valid_min_log_host_property,
        set.valid_max_log_host_property,
    )]
}

fn check_set(set: &HostScaling) -> Result<(), Error> {
    if set.is_valid() {
        Ok(())
    } else {
        Err(Error::OutOfRange { argument: "set" })
    }
}

/// log10 of the black hole mass in solar masses for the set of the caller:
/// `zero_point + log10(coefficient mass_unit_msun) + exponent log10(x / reference)`.
///
/// Units: `host_property` is x in the unit of the `reference` of the set (km/s, solar masses or solar
/// luminosities of the band; see the table of this module), above 0. The plain call gives no warning: use
/// `host_log_mass_msun_u`. The settings are not used: the coefficients of the set are the settings part of the
/// uncertainty. The relation is a fit of M on x; solved for x it is not the best estimate of x from M, so the
/// library has no inverse function.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range or a set with a coefficient outside its range.
///
/// ```
/// use ricemath_agn::settings::HostScaling;
/// let m = ricemath_agn::scaling::host_log_mass_msun(&HostScaling::KH13_MSIGMA, 200.0).unwrap();
/// assert!((m - (-0.510 + 9.0)).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/scaling.md#host_log_mass_msun`.
/// - No published source: definition.
pub fn host_log_mass_msun(set: &HostScaling, host_property: f64) -> Result<f64, Error> {
    check_set(set)?;
    plain(
        &LIM_A,
        &[host_property],
        |v| core_a(set, v),
        "host_property",
    )
}

/// `host_log_mass_msun` with a standard deviation of the host property and of the coefficients of the set.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad set.
///
/// ```
/// use ricemath_agn::{Measured, settings::HostScaling};
/// let r = ricemath_agn::scaling::host_log_mass_msun_u(
///     &HostScaling::KH13_MSIGMA, Measured::exact(200.0)).unwrap();
/// assert!((r.std_dev - 0.049).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `host_log_mass_msun`.
pub fn host_log_mass_msun_u(
    set: &HostScaling,
    host_property: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([host_property]);
    Ok(host_log_mass_msun_propagate(set, &v, &u, None)?.output)
}

/// The low-level form of `host_log_mass_msun`: correlation and the gradient `exponent / (x ln 10)`.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation, correlation matrix or set.
///
/// ```
/// use ricemath_agn::settings::HostScaling;
/// let p = ricemath_agn::scaling::host_log_mass_msun_propagate(
///     &HostScaling::KH13_MSIGMA, &[200.0], &[0.0], None).unwrap();
/// assert!((p.gradient[0] * 200.0 * std::f64::consts::LN_10 - 4.377).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `host_log_mass_msun`.
pub fn host_log_mass_msun_propagate(
    set: &HostScaling,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_set(set)?;
    let p = parts(
        &LIM_A,
        &calibration_a(set),
        values,
        std_devs,
        correlation,
        |v| core_a(set, v),
        "host_property",
    )?;
    propagated(&p, "host_property")
}

/// The budget of `host_log_mass_msun`: the part from the input, the part from the coefficients of the set, the
/// intrinsic scatter of the set (dex) and the total. The total is never smaller than the scatter.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad set.
///
/// ```
/// use ricemath_agn::{Measured, settings::HostScaling};
/// let b = ricemath_agn::scaling::host_log_mass_msun_budget(
///     &HostScaling::KH13_MSIGMA, Measured::exact(200.0)).unwrap();
/// assert_eq!(b.scatter, 0.29);
/// ```
///
/// # References
///
/// Same method and sources as `host_log_mass_msun`.
pub fn host_log_mass_msun_budget(
    set: &HostScaling,
    host_property: Measured<f64>,
) -> Result<Budget<f64>, UncertainError> {
    check_set(set)?;
    let (v, u) = split([host_property]);
    let p = parts(
        &LIM_A,
        &calibration_a(set),
        &v,
        &u,
        None,
        |x| core_a(set, x),
        "host_property",
    )?;
    Ok(budget(&p, set.scatter))
}

// ---------------------------------------------------------------- b to f: the default sets

macro_rules! host_forms {
    (
        $field:ident, $arg:literal, $x:literal, $lo:literal, $hi:literal,
        $plain:ident, $with:ident, $u:ident, $prop:ident, $bud:ident
    ) => {
        #[doc = concat!("`", stringify!($plain), "` with the settings of the caller.\n\n",
            "# Errors\n`Error::OutOfRange` for a bad argument or a bad setting.\n\n",
            "```\nuse ricemath_agn::Settings;\nlet m = ricemath_agn::scaling::", stringify!($with),
            "(&Settings::DEFAULT, ", $x, ").unwrap();\nassert!(m > ", $lo, " && m < ", $hi, ");\n```")]
        pub fn $with(s: &Settings, host_property: f64) -> Result<f64, Error> {
            check_settings(s)?;
            check_set(&s.$field)?;
            plain(&[above0($arg)], &[host_property], |v| core_a(&s.$field, v), $arg)
        }

        #[doc = concat!("`", stringify!($plain), "` with a standard deviation of the input and of the coefficients.\n\n",
            "# Errors\n`UncertainError::Plain` for a bad argument or a bad setting.\n\n",
            "```\nuse ricemath_agn::{Measured, Settings};\nlet r = ricemath_agn::scaling::", stringify!($u),
            "(&Settings::DEFAULT, Measured::exact(", $x, ")).unwrap();\nassert!(r.std_dev > 0.0);\n```")]
        pub fn $u(s: &Settings, host_property: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
            check_settings(s)?;
            host_log_mass_msun_u(&s.$field, host_property)
        }

        #[doc = concat!("The low-level form of `", stringify!($plain), "`: correlation and the gradient `exponent / (x ln 10)`.\n\n",
            "# Errors\n`UncertainError` for a bad argument, standard deviation, correlation matrix or setting.\n\n",
            "```\nuse ricemath_agn::Settings;\nlet p = ricemath_agn::scaling::", stringify!($prop),
            "(&Settings::DEFAULT, &[", $x, "], &[0.0], None).unwrap();\nassert!(p.gradient[0] > 0.0);\n```")]
        pub fn $prop(
            s: &Settings,
            values: &[f64; 1],
            std_devs: &[f64; 1],
            correlation: Option<&[[f64; 1]; 1]>,
        ) -> Result<Propagated<f64, 1>, UncertainError> {
            check_settings(s)?;
            host_log_mass_msun_propagate(&s.$field, values, std_devs, correlation)
        }

        #[doc = concat!("The budget of `", stringify!($plain), "`: input, coefficients of the set, scatter and total.\n\n",
            "# Errors\n`UncertainError::Plain` for a bad argument or a bad setting.\n\n",
            "```\nuse ricemath_agn::{Measured, Settings};\nlet b = ricemath_agn::scaling::", stringify!($bud),
            "(&Settings::DEFAULT, Measured::exact(", $x, ")).unwrap();\nassert!(b.total >= b.scatter);\n```")]
        pub fn $bud(s: &Settings, host_property: Measured<f64>) -> Result<Budget<f64>, UncertainError> {
            check_settings(s)?;
            host_log_mass_msun_budget(&s.$field, host_property)
        }
    };
}

host_forms!(
    scaling_velocity_dispersion,
    "velocity_dispersion_km_s",
    "200.0",
    "8.4",
    "8.6",
    log_mass_msun_from_velocity_dispersion,
    log_mass_msun_from_velocity_dispersion_with,
    log_mass_msun_from_velocity_dispersion_u,
    log_mass_msun_from_velocity_dispersion_propagate,
    log_mass_msun_from_velocity_dispersion_budget
);
host_forms!(
    scaling_bulge_mass,
    "bulge_mass_msun",
    "1.0e11",
    "8.6",
    "8.8",
    log_mass_msun_from_bulge_mass,
    log_mass_msun_from_bulge_mass_with,
    log_mass_msun_from_bulge_mass_u,
    log_mass_msun_from_bulge_mass_propagate,
    log_mass_msun_from_bulge_mass_budget
);
host_forms!(
    scaling_bulge_luminosity_k,
    "luminosity_k_lsun",
    "1.0e11",
    "8.7",
    "8.8",
    log_mass_msun_from_bulge_luminosity_k,
    log_mass_msun_from_bulge_luminosity_k_with,
    log_mass_msun_from_bulge_luminosity_k_u,
    log_mass_msun_from_bulge_luminosity_k_propagate,
    log_mass_msun_from_bulge_luminosity_k_budget
);
host_forms!(
    scaling_bulge_luminosity_v,
    "luminosity_v_lsun",
    "1.0e11",
    "9.2",
    "9.3",
    log_mass_msun_from_bulge_luminosity_v,
    log_mass_msun_from_bulge_luminosity_v_with,
    log_mass_msun_from_bulge_luminosity_v_u,
    log_mass_msun_from_bulge_luminosity_v_propagate,
    log_mass_msun_from_bulge_luminosity_v_budget
);
host_forms!(
    scaling_stellar_mass,
    "stellar_mass_msun",
    "1.0e11",
    "7.4",
    "7.5",
    log_mass_msun_from_stellar_mass,
    log_mass_msun_from_stellar_mass_with,
    log_mass_msun_from_stellar_mass_u,
    log_mass_msun_from_stellar_mass_propagate,
    log_mass_msun_from_stellar_mass_budget
);

/// log10 of the black hole mass in solar masses from `velocity_dispersion_km_s`, with the set of `Settings::scaling_velocity_dispersion`
/// (form `a`: `host_log_mass_msun`).
///
/// Units: `velocity_dispersion_km_s`, above 0, in the unit of the property of the set (see the table of this module). The plain call
/// gives no warning: use `log_mass_msun_from_velocity_dispersion_u`. The relation is a fit of M on x and has no inverse.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let m = ricemath_agn::scaling::log_mass_msun_from_velocity_dispersion(200.0).unwrap();
/// assert!(m > 8.4 && m < 8.6);
/// ```
///
/// # References
///
/// Method: `docs/methods/scaling.md#log_mass_msun_from_velocity_dispersion`.
/// - No published source: constants.
pub fn log_mass_msun_from_velocity_dispersion(host_property: f64) -> Result<f64, Error> {
    log_mass_msun_from_velocity_dispersion_with(&Settings::DEFAULT, host_property)
}

/// log10 of the black hole mass in solar masses from `bulge_mass_msun`, with the set of `Settings::scaling_bulge_mass`
/// (form `a`: `host_log_mass_msun`).
///
/// Units: `bulge_mass_msun`, above 0, in the unit of the property of the set (see the table of this module). The plain call
/// gives no warning: use `log_mass_msun_from_bulge_mass_u`. The relation is a fit of M on x and has no inverse.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let m = ricemath_agn::scaling::log_mass_msun_from_bulge_mass(1.0e11).unwrap();
/// assert!(m > 8.6 && m < 8.8);
/// ```
///
/// # References
///
/// Method: `docs/methods/scaling.md#log_mass_msun_from_bulge_mass`.
/// - No published source: constants.
pub fn log_mass_msun_from_bulge_mass(host_property: f64) -> Result<f64, Error> {
    log_mass_msun_from_bulge_mass_with(&Settings::DEFAULT, host_property)
}

/// log10 of the black hole mass in solar masses from `luminosity_k_lsun`, with the set of `Settings::scaling_bulge_luminosity_k`
/// (form `a`: `host_log_mass_msun`).
///
/// Units: `luminosity_k_lsun`, above 0, in the unit of the property of the set (see the table of this module). The plain call
/// gives no warning: use `log_mass_msun_from_bulge_luminosity_k_u`. The relation is a fit of M on x and has no inverse.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let m = ricemath_agn::scaling::log_mass_msun_from_bulge_luminosity_k(1.0e11).unwrap();
/// assert!(m > 8.7 && m < 8.8);
/// ```
///
/// # References
///
/// Method: `docs/methods/scaling.md#log_mass_msun_from_bulge_luminosity_k`.
/// - No published source: constants.
pub fn log_mass_msun_from_bulge_luminosity_k(host_property: f64) -> Result<f64, Error> {
    log_mass_msun_from_bulge_luminosity_k_with(&Settings::DEFAULT, host_property)
}

/// log10 of the black hole mass in solar masses from `luminosity_v_lsun`, with the set of `Settings::scaling_bulge_luminosity_v`
/// (form `a`: `host_log_mass_msun`).
///
/// Units: `luminosity_v_lsun`, above 0, in the unit of the property of the set (see the table of this module). The plain call
/// gives no warning: use `log_mass_msun_from_bulge_luminosity_v_u`. The relation is a fit of M on x and has no inverse.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let m = ricemath_agn::scaling::log_mass_msun_from_bulge_luminosity_v(1.0e11).unwrap();
/// assert!(m > 9.2 && m < 9.3);
/// ```
///
/// # References
///
/// Method: `docs/methods/scaling.md#log_mass_msun_from_bulge_luminosity_v`.
/// - No published source: constants.
pub fn log_mass_msun_from_bulge_luminosity_v(host_property: f64) -> Result<f64, Error> {
    log_mass_msun_from_bulge_luminosity_v_with(&Settings::DEFAULT, host_property)
}

/// log10 of the black hole mass in solar masses from `stellar_mass_msun`, with the set of `Settings::scaling_stellar_mass`
/// (form `a`: `host_log_mass_msun`).
///
/// Units: `stellar_mass_msun`, above 0, in the unit of the property of the set (see the table of this module). The plain call
/// gives no warning: use `log_mass_msun_from_stellar_mass_u`. The relation is a fit of M on x and has no inverse.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let m = ricemath_agn::scaling::log_mass_msun_from_stellar_mass(1.0e11).unwrap();
/// assert!(m > 7.4 && m < 7.5);
/// ```
///
/// # References
///
/// Method: `docs/methods/scaling.md#log_mass_msun_from_stellar_mass`.
/// - No published source: constants.
pub fn log_mass_msun_from_stellar_mass(host_property: f64) -> Result<f64, Error> {
    log_mass_msun_from_stellar_mass_with(&Settings::DEFAULT, host_property)
}

// ---------------------------------------------------------------- g, h: the sphere of influence

const M_PER_KM: f64 = ratio(1000, 1); // exact
const PC_PER_MPC: f64 = ratio(1_000_000, 1); // exact
const ARCSEC_PER_RAD_OVER_PI: f64 = ratio(648_000, 1); // exact: 180 * 3600; the angle is this over pi

fn core_g(s: &Settings, v: &[f64; 2]) -> Core<2> {
    let (m, sigma) = (v[0], v[1]);
    let (gm, pc) = (s.constants.solar_mass_parameter, s.constants.parsec);
    let sigma_si = sigma * M_PER_KM;
    let r = gm.value() * m / (sigma_si * sigma_si * pc.value());
    let mut sets = [NO_SET; 8];
    sets[0] = (gm.std_dev(), r / gm.value());
    sets[1] = (pc.std_dev(), -r / pc.value());
    Core {
        value: r,
        grad: [r / m, -2.0 * r / sigma],
        sets,
    }
}

const LIM_G: [Limit; 2] = [above0("mass_msun"), above0("velocity_dispersion_km_s")];

/// The radius of the sphere of influence in parsec: `G M / sigma^2`, with `G M` the `solar_mass_parameter` of the
/// constants times the mass, divided by the `parsec` of the constants.
///
/// Units: `mass_msun` in solar masses and `velocity_dispersion_km_s` in km/s, both above 0. Another usual
/// definition is the radius that holds a stellar mass of two times M; it needs a mass profile and is not this
/// function. The plain call gives no warning: use `sphere_of_influence_radius_pc_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let r = ricemath_agn::scaling::sphere_of_influence_radius_pc(1.0e8, 200.0).unwrap();
/// assert!(r > 10.0 && r < 11.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/scaling.md#sphere_of_influence_radius_pc`.
/// - No published source: definition.
pub fn sphere_of_influence_radius_pc(
    mass_msun: f64,
    velocity_dispersion_km_s: f64,
) -> Result<f64, Error> {
    sphere_of_influence_radius_pc_with(&Settings::DEFAULT, mass_msun, velocity_dispersion_km_s)
}

/// `sphere_of_influence_radius_pc` with the constants of the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let r = ricemath_agn::scaling::sphere_of_influence_radius_pc_with(&Settings::DEFAULT, 1.0e8, 200.0).unwrap();
/// assert!(r > 10.0 && r < 11.0);
/// ```
///
/// # References
///
/// Same method and sources as `sphere_of_influence_radius_pc`.
pub fn sphere_of_influence_radius_pc_with(
    s: &Settings,
    mass_msun: f64,
    velocity_dispersion_km_s: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(
        &LIM_G,
        &[mass_msun, velocity_dispersion_km_s],
        |v| core_g(s, v),
        "mass_msun",
    )
}

/// `sphere_of_influence_radius_pc` with a standard deviation of each input and of the constants.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let r = ricemath_agn::scaling::sphere_of_influence_radius_pc_u(
///     &Settings::DEFAULT, Measured::new(1.0e8, 1.0e7).unwrap(), Measured::exact(200.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `sphere_of_influence_radius_pc`.
pub fn sphere_of_influence_radius_pc_u(
    s: &Settings,
    mass_msun: Measured<f64>,
    velocity_dispersion_km_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([mass_msun, velocity_dispersion_km_s]);
    Ok(sphere_of_influence_radius_pc_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `sphere_of_influence_radius_pc`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation, correlation matrix or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::scaling::sphere_of_influence_radius_pc_propagate(
///     &Settings::DEFAULT, &[1.0e8, 200.0], &[0.0, 0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0 && p.gradient[1] < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `sphere_of_influence_radius_pc`.
pub fn sphere_of_influence_radius_pc_propagate(
    s: &Settings,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    check_settings(s)?;
    let p = parts(
        &LIM_G,
        &[crate::virial::NO_RANGE; 2],
        values,
        std_devs,
        correlation,
        |v| core_g(s, v),
        "mass_msun",
    )?;
    propagated(&p, "mass_msun")
}

fn core_h(s: &Settings, v: &[f64; 3]) -> Core<3> {
    let g = core_g(s, &[v[0], v[1]]);
    let k = ARCSEC_PER_RAD_OVER_PI / (PI * v[2] * PC_PER_MPC);
    let theta = g.value * k;
    let mut sets = [NO_SET; 8];
    sets[0] = (g.sets[0].0, g.sets[0].1 * k);
    sets[1] = (g.sets[1].0, g.sets[1].1 * k);
    Core {
        value: theta,
        grad: [g.grad[0] * k, g.grad[1] * k, -theta / v[2]],
        sets,
    }
}

const LIM_H: [Limit; 3] = [
    above0("mass_msun"),
    above0("velocity_dispersion_km_s"),
    above0("distance_mpc"),
];

/// The angular radius of the sphere of influence in arcsecond: the radius of `sphere_of_influence_radius_pc`
/// divided by the distance, times `648000 / pi` (small angle).
///
/// Units: `mass_msun` in solar masses, `velocity_dispersion_km_s` in km/s, `distance_mpc` in megaparsec; all
/// above 0. The distance is the angular diameter distance; the library has no cosmology. The plain call gives
/// no warning: use `sphere_of_influence_angle_arcsec_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument outside its range.
///
/// ```
/// let t = ricemath_agn::scaling::sphere_of_influence_angle_arcsec(1.0e8, 200.0, 16.5).unwrap();
/// assert!(t > 0.1 && t < 0.2);
/// ```
///
/// # References
///
/// Method: `docs/methods/scaling.md#sphere_of_influence_angle_arcsec`.
/// - No published source: derived.
pub fn sphere_of_influence_angle_arcsec(
    mass_msun: f64,
    velocity_dispersion_km_s: f64,
    distance_mpc: f64,
) -> Result<f64, Error> {
    sphere_of_influence_angle_arcsec_with(
        &Settings::DEFAULT,
        mass_msun,
        velocity_dispersion_km_s,
        distance_mpc,
    )
}

/// `sphere_of_influence_angle_arcsec` with the constants of the settings of the caller.
///
/// # Errors
/// `Error::OutOfRange` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let t = ricemath_agn::scaling::sphere_of_influence_angle_arcsec_with(&Settings::DEFAULT, 1.0e8, 200.0, 16.5).unwrap();
/// assert!(t > 0.1 && t < 0.2);
/// ```
///
/// # References
///
/// Same method and sources as `sphere_of_influence_angle_arcsec`.
pub fn sphere_of_influence_angle_arcsec_with(
    s: &Settings,
    mass_msun: f64,
    velocity_dispersion_km_s: f64,
    distance_mpc: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    plain(
        &LIM_H,
        &[mass_msun, velocity_dispersion_km_s, distance_mpc],
        |v| core_h(s, v),
        "mass_msun",
    )
}

/// `sphere_of_influence_angle_arcsec` with a standard deviation of each input and of the constants.
///
/// # Errors
/// `UncertainError::Plain` for a bad argument or a bad setting.
///
/// ```
/// use ricemath_agn::{Measured, Settings};
/// let t = ricemath_agn::scaling::sphere_of_influence_angle_arcsec_u(
///     &Settings::DEFAULT, Measured::exact(1.0e8), Measured::exact(200.0), Measured::new(16.5, 1.0).unwrap()).unwrap();
/// assert!(t.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `sphere_of_influence_angle_arcsec`.
pub fn sphere_of_influence_angle_arcsec_u(
    s: &Settings,
    mass_msun: Measured<f64>,
    velocity_dispersion_km_s: Measured<f64>,
    distance_mpc: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([mass_msun, velocity_dispersion_km_s, distance_mpc]);
    Ok(sphere_of_influence_angle_arcsec_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `sphere_of_influence_angle_arcsec`: correlation and the gradient.
///
/// # Errors
/// `UncertainError` for a bad argument, standard deviation, correlation matrix or setting.
///
/// ```
/// use ricemath_agn::Settings;
/// let p = ricemath_agn::scaling::sphere_of_influence_angle_arcsec_propagate(
///     &Settings::DEFAULT, &[1.0e8, 200.0, 16.5], &[0.0; 3], None).unwrap();
/// assert!(p.gradient[2] < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `sphere_of_influence_angle_arcsec`.
pub fn sphere_of_influence_angle_arcsec_propagate(
    s: &Settings,
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    check_settings(s)?;
    let p = parts(
        &LIM_H,
        &[crate::virial::NO_RANGE; 3],
        values,
        std_devs,
        correlation,
        |v| core_h(s, v),
        "mass_msun",
    )?;
    propagated(&p, "mass_msun")
}

#[rustfmt::skip]
#[path = "generated/scaling.rs"]
mod forms;
pub use forms::*;
