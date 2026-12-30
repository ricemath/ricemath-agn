//! The kinds `VirialCalibration` and `RadiusLuminosity` and their named sets.
//!
//! The sets are in `spec/calibrations/shipped.tsv`. Each source is in `docs/pages/calibrations.md`.
//! These kinds have settings fields (`virial_hbeta`, `virial_mgii`, `virial_civ`, `virial_halpha`,
//! `radius_luminosity_hbeta`); a function can also take a set as an argument.

use crate::exact::ratio;
use crate::uncertain::Measured;

/// One coefficient of a set that has no standard deviation: exact.
const fn ex(v: f64) -> Measured<f64> {
    Measured::<f64>::constant(v, 0.0)
}

/// The kind of set for a single-epoch virial mass:
/// log10 of the mass is the sum of `zero_point`, `log10(coefficient)`, `log_virial_factor`,
/// `luminosity_exponent` times `log10(L / reference_luminosity_erg_s)` and
/// `width_exponent` times `log10(W / reference_width_km_s)`.
///
/// A coefficient that a source does not have is exact and neutral: `coefficient` 1, `log_virial_factor` 0.
/// The ranges: a coefficient and a reference are above 0; an exponent is -10 to 10; a zero point and a
/// `log_virial_factor` are -100 to 100.
///
/// ```
/// use ricemath_agn::settings::VirialCalibration;
/// assert_eq!(VirialCalibration::VP06_HBETA_FWHM_L5100.key, "vp06_hbeta_fwhm_l5100");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VirialCalibration {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The zero point (log10).
    pub zero_point: Measured<f64>,
    /// A linear coefficient (1 when the source has none).
    pub coefficient: Measured<f64>,
    /// log10 of the virial factor (0 when it is inside the zero point).
    pub log_virial_factor: Measured<f64>,
    /// The exponent of the luminosity.
    pub luminosity_exponent: Measured<f64>,
    /// The exponent of the line width.
    pub width_exponent: Measured<f64>,
    /// The reference luminosity in erg/s.
    pub reference_luminosity_erg_s: Measured<f64>,
    /// The reference line width in km/s.
    pub reference_width_km_s: Measured<f64>,
    /// The intrinsic scatter in dex (0: the source gives none).
    pub scatter: f64,
    /// Smallest log10 of the luminosity (erg/s) of the fit (`-inf`: no limit).
    pub valid_min_log_luminosity_erg_s: f64,
    /// Largest log10 of the luminosity (erg/s) of the fit (`inf`: no limit).
    pub valid_max_log_luminosity_erg_s: f64,
    /// Smallest log10 of the width (km/s) of the fit (`-inf`: no limit).
    pub valid_min_log_width_km_s: f64,
    /// Largest log10 of the width (km/s) of the fit (`inf`: no limit).
    pub valid_max_log_width_km_s: f64,
}

/// The kind of set for a radius-luminosity relation:
/// log10 of the radius in light-days is the sum of `zero_point`, `log10(coefficient * radius_unit_light_days)` and
/// `luminosity_exponent` times `log10(L / reference_luminosity_erg_s)`.
///
/// ```
/// use ricemath_agn::settings::RadiusLuminosity;
/// assert_eq!(RadiusLuminosity::BENTZ13_RL_ALL.key, "bentz13_rl_all");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadiusLuminosity {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The zero point (log10 of the radius in light-days at the reference luminosity).
    pub zero_point: Measured<f64>,
    /// A linear coefficient (1 when the source has none).
    pub coefficient: Measured<f64>,
    /// The exponent of the luminosity.
    pub luminosity_exponent: Measured<f64>,
    /// The reference luminosity in erg/s.
    pub reference_luminosity_erg_s: Measured<f64>,
    /// The unit of the radius in light-days (1 when the source has none).
    pub radius_unit_light_days: Measured<f64>,
    /// The scatter in dex (see the documentation of each set).
    pub scatter: f64,
    /// Smallest log10 of the luminosity (erg/s) of the fit (`-inf`: no limit).
    pub valid_min_log_luminosity_erg_s: f64,
    /// Largest log10 of the luminosity (erg/s) of the fit (`inf`: no limit).
    pub valid_max_log_luminosity_erg_s: f64,
}

/// One virial set: exact width exponent and references unless the caller says otherwise.
const fn virial(
    key: &'static str,
    citation: &'static str,
    zero_point: Measured<f64>,
    log_virial_factor: Measured<f64>,
    (luminosity_exponent, reference_luminosity): (f64, f64),
    (width_exponent, reference_width): (f64, f64),
    scatter: f64,
) -> VirialCalibration {
    VirialCalibration {
        key,
        citation,
        zero_point,
        coefficient: ex(1.0),
        log_virial_factor,
        luminosity_exponent: ex(luminosity_exponent),
        width_exponent: ex(width_exponent),
        reference_luminosity_erg_s: ex(reference_luminosity),
        reference_width_km_s: ex(reference_width),
        scatter,
        valid_min_log_luminosity_erg_s: f64::NEG_INFINITY,
        valid_max_log_luminosity_erg_s: f64::INFINITY,
        valid_min_log_width_km_s: f64::NEG_INFINITY,
        valid_max_log_width_km_s: f64::INFINITY,
    }
}

/// One radius-luminosity set.
const fn radius(
    key: &'static str,
    citation: &'static str,
    zero_point: Measured<f64>,
    luminosity_exponent: Measured<f64>,
    reference_luminosity: f64,
    scatter: f64,
) -> RadiusLuminosity {
    RadiusLuminosity {
        key,
        citation,
        zero_point,
        coefficient: ex(1.0),
        luminosity_exponent,
        reference_luminosity_erg_s: ex(reference_luminosity),
        radius_unit_light_days: ex(1.0),
        scatter,
        valid_min_log_luminosity_erg_s: f64::NEG_INFINITY,
        valid_max_log_luminosity_erg_s: f64::INFINITY,
    }
}

const KM_S: f64 = ratio(1000, 1); // the reference width of the papers that scale by 1000 km/s
const L44: f64 = 1.0e44;
const L42: f64 = 1.0e42;
const L45: f64 = 1.0e45;

impl VirialCalibration {
    /// `vp06_hbeta_fwhm_l5100`: H-beta FWHM and `lambda L_lambda` at 5100 A (Vestergaard & Peterson 2006, Eq. 5).
    pub const VP06_HBETA_FWHM_L5100: Self = virial(
        "vp06_hbeta_fwhm_l5100",
        "Vestergaard & Peterson 2006, arXiv:astro-ph/0601303 Eq. 5; read: direct",
        Measured::<f64>::constant(6.91, 0.02),
        ex(0.0),
        (0.50, L44),
        (2.0, KM_S),
        0.43,
    );
    /// `vp06_hbeta_fwhm_lhbeta`: H-beta FWHM and the H-beta line luminosity (Eq. 6).
    pub const VP06_HBETA_FWHM_LHBETA: Self = virial(
        "vp06_hbeta_fwhm_lhbeta",
        "Vestergaard & Peterson 2006, arXiv:astro-ph/0601303 Eq. 6; read: direct",
        Measured::<f64>::constant(6.67, 0.03),
        ex(0.0),
        (0.63, L42),
        (2.0, KM_S),
        0.43,
    );
    /// `vp06_civ_fwhm_l1350`: C IV FWHM and `lambda L_lambda` at 1350 A (Eq. 7).
    pub const VP06_CIV_FWHM_L1350: Self = virial(
        "vp06_civ_fwhm_l1350",
        "Vestergaard & Peterson 2006, arXiv:astro-ph/0601303 Eq. 7; read: direct",
        Measured::<f64>::constant(6.66, 0.01),
        ex(0.0),
        (0.53, L44),
        (2.0, KM_S),
        0.36,
    );
    /// `vp06_civ_sigma_l1350`: C IV line dispersion and `lambda L_lambda` at 1350 A (Eq. 8).
    pub const VP06_CIV_SIGMA_L1350: Self = virial(
        "vp06_civ_sigma_l1350",
        "Vestergaard & Peterson 2006, arXiv:astro-ph/0601303 Eq. 8; read: direct",
        Measured::<f64>::constant(6.73, 0.01),
        ex(0.0),
        (0.53, L44),
        (2.0, KM_S),
        0.33,
    );
    /// `vo09_mgii_fwhm_l3000`: Mg II FWHM and `lambda L_lambda` at 3000 A (Vestergaard & Osmer 2009, Eq. 1).
    pub const VO09_MGII_FWHM_L3000: Self = virial(
        "vo09_mgii_fwhm_l3000",
        "Vestergaard & Osmer 2009, arXiv:0904.3348 Eq. 1; read: direct",
        ex(6.86),
        ex(0.0),
        (0.5, L44),
        (2.0, KM_S),
        0.55,
    );
    /// `shen11_mgii`: Mg II FWHM and `lambda L_lambda` at 3000 A (Shen et al. 2011, Eq. 8, `(a, b) = (0.740, 0.62)`).
    pub const SHEN11_MGII: Self = virial(
        "shen11_mgii",
        "Shen et al. 2011, arXiv:1006.5178 Eq. 8; read: direct",
        ex(0.740),
        ex(0.0),
        (0.62, L44),
        (2.0, 1.0),
        0.0,
    );
    /// `shen11_eq10_halpha`: H-alpha FWHM and the total H-alpha line luminosity (Shen et al. 2011, Eq. 10).
    pub const SHEN11_EQ10_HALPHA: Self = virial(
        "shen11_eq10_halpha",
        "Shen et al. 2011, arXiv:1006.5178 Eq. 10; read: direct",
        ex(0.379),
        ex(0.0),
        (0.43, L42),
        (2.1, 1.0),
        0.0,
    );
    /// `woo15_halpha_fwhm`: H-alpha FWHM and the H-alpha line luminosity (Woo et al. 2015, Eq. 5, `log f = 0.05`).
    pub const WOO15_HALPHA_FWHM: Self = virial(
        "woo15_halpha_fwhm",
        "Woo et al. 2015, arXiv:1412.7225 Eq. 5; read: direct",
        ex(6.544),
        Measured::<f64>::constant(0.05, 0.12),
        (0.46, L42),
        (2.06, KM_S),
        0.0,
    );
    /// `woo15_halpha_sigma`: H-alpha line dispersion and the H-alpha line luminosity (Eq. 6, `log f = 0.65`).
    pub const WOO15_HALPHA_SIGMA: Self = virial(
        "woo15_halpha_sigma",
        "Woo et al. 2015, arXiv:1412.7225 Eq. 6; read: direct",
        ex(6.561),
        Measured::<f64>::constant(0.65, 0.12),
        (0.46, L42),
        (2.06, KM_S),
        0.0,
    );

    /// `shen24_se_hbeta`: H-beta FWHM of the mean spectrum and the host-corrected `lambda L_lambda` at 5100 A; MCMC fit C = 0.75 (sd 0.05, +0.05/-0.05) (Shen et al. 2024, Eq. 3). `zero_point` is the printed C; the exponents
    /// are fixed by the paper (exact). The width is the FWHM of the mean spectrum, in km/s (reference 1).
    pub const SHEN24_SE_HBETA: Self = virial(
        "shen24_se_hbeta",
        "Shen et al. 2024, arXiv:2305.01014 Eq. 3; read: page image",
        ex(0.85),
        ex(0.0),
        (0.5, L44),
        (2.0, 1.0),
        0.45,
    );
    /// `shen24_se_mgii`: Mg II FWHM of the mean spectrum and `lambda L_lambda` at 3000 A; MCMC fit C = -1.97 (sd 0.04, +0.04/-0.04) (Shen et al. 2024, Eq. 4). `zero_point` is the printed C; the exponents
    /// are fixed by the paper (exact). The width is the FWHM of the mean spectrum, in km/s (reference 1).
    pub const SHEN24_SE_MGII: Self = virial(
        "shen24_se_mgii",
        "Shen et al. 2024, arXiv:2305.01014 Eq. 4; read: page image",
        ex(-2.05), // exact-ok: the constant C printed in Shen et al. 2024, Eq. 4
        ex(0.0),
        (0.6, L45),
        (3.0, 1.0),
        0.47,
    );
    /// `shen24_se_civ`: C IV FWHM of the mean spectrum and `lambda L_lambda` at 1350 A; MCMC fit C = 1.31 (sd 0.06, +0.06/-0.06) (Shen et al. 2024, Eq. 5). `zero_point` is the printed C; the exponents
    /// are fixed by the paper (exact). The width is the FWHM of the mean spectrum, in km/s (reference 1).
    pub const SHEN24_SE_CIV: Self = virial(
        "shen24_se_civ",
        "Shen et al. 2024, arXiv:2305.01014 Eq. 5; read: page image",
        ex(1.40),
        ex(0.0),
        (0.5, L45),
        (2.0, 1.0),
        0.58,
    );

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "vp06_hbeta_fwhm_l5100",
        "vp06_hbeta_fwhm_lhbeta",
        "vp06_civ_fwhm_l1350",
        "vp06_civ_sigma_l1350",
        "vo09_mgii_fwhm_l3000",
        "shen11_mgii",
        "shen11_eq10_halpha",
        "woo15_halpha_fwhm",
        "woo15_halpha_sigma",
        "shen24_se_hbeta",
        "shen24_se_mgii",
        "shen24_se_civ",
    ];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::VirialCalibration;
    /// assert!(VirialCalibration::by_key("shen11_mgii").is_some());
    /// assert!(VirialCalibration::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/calibration.md#VirialCalibration::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        let all = [
            Self::VP06_HBETA_FWHM_L5100,
            Self::VP06_HBETA_FWHM_LHBETA,
            Self::VP06_CIV_FWHM_L1350,
            Self::VP06_CIV_SIGMA_L1350,
            Self::VO09_MGII_FWHM_L3000,
            Self::SHEN11_MGII,
            Self::SHEN11_EQ10_HALPHA,
            Self::WOO15_HALPHA_FWHM,
            Self::WOO15_HALPHA_SIGMA,
            Self::SHEN24_SE_HBETA,
            Self::SHEN24_SE_MGII,
            Self::SHEN24_SE_CIV,
        ];
        all.into_iter().find(|s| s.key == key)
    }

    /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "zero_point" => self.zero_point,
            "coefficient" => self.coefficient,
            "log_virial_factor" => self.log_virial_factor,
            "luminosity_exponent" => self.luminosity_exponent,
            "width_exponent" => self.width_exponent,
            "reference_luminosity_erg_s" => self.reference_luminosity_erg_s,
            "reference_width_km_s" => self.reference_width_km_s,
            "scatter" => ex(self.scatter),
            "valid_min.log_luminosity_erg_s" => ex(self.valid_min_log_luminosity_erg_s),
            "valid_max.log_luminosity_erg_s" => ex(self.valid_max_log_luminosity_erg_s),
            "valid_min.log_width_km_s" => ex(self.valid_min_log_width_km_s),
            "valid_max.log_width_km_s" => ex(self.valid_max_log_width_km_s),
            _ => return None,
        })
    }

    /// True when each coefficient is in its range (see the type).
    ///
    /// # References
    ///
    /// Method: `docs/methods/calibration.md#VirialCalibration::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let pos = |m: Measured<f64>| m.value().is_finite() && m.value() > 0.0;
        let within = |m: Measured<f64>, lim: f64| m.value().is_finite() && m.value().abs() <= lim;
        let sd = |m: Measured<f64>| m.std_dev().is_finite() && m.std_dev() >= 0.0;
        within(self.zero_point, 100.0)
            && within(self.log_virial_factor, 100.0)
            && within(self.luminosity_exponent, 10.0)
            && within(self.width_exponent, 10.0)
            && pos(self.coefficient)
            && pos(self.reference_luminosity_erg_s)
            && pos(self.reference_width_km_s)
            && [
                self.zero_point,
                self.coefficient,
                self.log_virial_factor,
                self.luminosity_exponent,
                self.width_exponent,
                self.reference_luminosity_erg_s,
                self.reference_width_km_s,
            ]
            .into_iter()
            .all(sd)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}

#[expect(
    clippy::unreadable_literal,
    reason = "numeric code: the form of the formula"
)]
impl RadiusLuminosity {
    /// `bentz13_rl_all`: H-beta radius from `lambda L_lambda` at 5100 A, fit "All" (Bentz et al. 2013, Table 14).
    pub const BENTZ13_RL_ALL: Self = radius(
        "bentz13_rl_all",
        "Bentz et al. 2013, arXiv:1303.1742 Table 14, row All; read: direct",
        Measured::<f64>::constant(1.527, 0.031),
        Measured::<f64>::constant(0.533, 0.035),
        L44,
        0.18973665961010275,
    );
    /// `bentz13_rl_clean`: the fit "Clean" of the same table.
    pub const BENTZ13_RL_CLEAN: Self = radius(
        "bentz13_rl_clean",
        "Bentz et al. 2013, arXiv:1303.1742 Table 14, row Clean; read: direct",
        Measured::<f64>::constant(1.555, 0.024),
        Measured::<f64>::constant(0.542, 0.027),
        L44,
        0.1341640786499874,
    );

    /// `shen24_rl_hbeta`: H-beta rest lag from the host-corrected `lambda L_lambda` at 5100 A (pivot 1e44), N = 80 (Shen et al. 2024, Table 4, first row of the line). The standard
    /// deviation of each coefficient is the larger side (a +0.038/-0.038, b +0.07/-0.07). A rest-frame lag in days is a radius in light-days.
    pub const SHEN24_RL_HBETA: Self = RadiusLuminosity {
        valid_min_log_luminosity_erg_s: 42.87,
        valid_max_log_luminosity_erg_s: 45.40,
        ..radius(
            "shen24_rl_hbeta",
            "Shen et al. 2024, arXiv:2305.01014 Table 4; read: page image",
            Measured::<f64>::constant(1.458, 0.038),
            Measured::<f64>::constant(0.41, 0.07),
            L44,
            0.32,
        )
    };
    /// `shen24_rl_mgii`: Mg II rest lag from `lambda L_lambda` at 3000 A (pivot 1e45), N = 124 (Shen et al. 2024, Table 4, first row of the line). The standard
    /// deviation of each coefficient is the larger side (a +0.030/-0.031, b +0.06/-0.06). A rest-frame lag in days is a radius in light-days.
    pub const SHEN24_RL_MGII: Self = RadiusLuminosity {
        valid_min_log_luminosity_erg_s: 43.58,
        valid_max_log_luminosity_erg_s: 46.28,
        ..radius(
            "shen24_rl_mgii",
            "Shen et al. 2024, arXiv:2305.01014 Table 4; read: page image",
            Measured::<f64>::constant(2.086, 0.031),
            Measured::<f64>::constant(0.31, 0.06),
            L45,
            0.32,
        )
    };
    /// `shen24_rl_civ`: C IV rest lag from `lambda L_lambda` at 1350 A (pivot 1e45), N = 89 (Shen et al. 2024, Table 4, first row of the line). The standard
    /// deviation of each coefficient is the larger side (a +0.075/-0.073, b +0.11/-0.11). A rest-frame lag in days is a radius in light-days.
    pub const SHEN24_RL_CIV: Self = RadiusLuminosity {
        valid_min_log_luminosity_erg_s: 44.22,
        valid_max_log_luminosity_erg_s: 46.95,
        ..radius(
            "shen24_rl_civ",
            "Shen et al. 2024, arXiv:2305.01014 Table 4; read: page image",
            Measured::<f64>::constant(1.840, 0.075),
            Measured::<f64>::constant(0.32, 0.11),
            L45,
            0.51,
        )
    };

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "bentz13_rl_all",
        "bentz13_rl_clean",
        "shen24_rl_hbeta",
        "shen24_rl_mgii",
        "shen24_rl_civ",
    ];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::RadiusLuminosity;
    /// assert!(RadiusLuminosity::by_key("bentz13_rl_clean").is_some());
    /// assert!(RadiusLuminosity::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/calibration.md#RadiusLuminosity::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [
            Self::BENTZ13_RL_ALL,
            Self::BENTZ13_RL_CLEAN,
            Self::SHEN24_RL_HBETA,
            Self::SHEN24_RL_MGII,
            Self::SHEN24_RL_CIV,
        ]
        .into_iter()
        .find(|s| s.key == key)
    }

    /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "zero_point" => self.zero_point,
            "coefficient" => self.coefficient,
            "luminosity_exponent" => self.luminosity_exponent,
            "reference_luminosity_erg_s" => self.reference_luminosity_erg_s,
            "radius_unit_light_days" => self.radius_unit_light_days,
            "scatter" => ex(self.scatter),
            "valid_min.log_luminosity_erg_s" => ex(self.valid_min_log_luminosity_erg_s),
            "valid_max.log_luminosity_erg_s" => ex(self.valid_max_log_luminosity_erg_s),
            _ => return None,
        })
    }

    /// True when each coefficient is in its range (see `VirialCalibration`).
    ///
    /// # References
    ///
    /// Method: `docs/methods/calibration.md#RadiusLuminosity::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let pos = |m: Measured<f64>| m.value().is_finite() && m.value() > 0.0;
        let within = |m: Measured<f64>, lim: f64| m.value().is_finite() && m.value().abs() <= lim;
        let sd = |m: Measured<f64>| m.std_dev().is_finite() && m.std_dev() >= 0.0;
        within(self.zero_point, 100.0)
            && within(self.luminosity_exponent, 10.0)
            && pos(self.coefficient)
            && pos(self.reference_luminosity_erg_s)
            && pos(self.radius_unit_light_days)
            && [
                self.zero_point,
                self.coefficient,
                self.luminosity_exponent,
                self.reference_luminosity_erg_s,
                self.radius_unit_light_days,
            ]
            .into_iter()
            .all(sd)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}
