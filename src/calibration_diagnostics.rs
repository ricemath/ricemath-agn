//! The kinds `DemarcationHyperbola`, `DemarcationLine`, `DoubletDensity` and `OiiiTemperature` and their named sets.
//!
//! The sets are in `spec/calibrations/shipped.tsv`. Each source is in `docs/pages/calibrations.md`.
//! Each kind has settings fields (see `diagnostics`). The valid range of `log_x` of a curve is infinite, because
//! the records give none, and `scatter` is 0 (the records give none).

use crate::uncertain::Measured;

/// One coefficient that has no standard deviation: exact.
const fn ex(v: f64) -> Measured<f64> {
    Measured::<f64>::constant(v, 0.0)
}

const fn exact_ratio(v: f64) -> Measured<f64> {
    ex(v)
}

/// The diagram of a demarcation curve: the line of the numerator of x over H-alpha.
///
/// ```
/// use ricemath_agn::settings::LineDiagram;
/// assert_ne!(LineDiagram::Nii, LineDiagram::Oi);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineDiagram {
    /// x is log10 of [N II] 6584 over H-alpha.
    Nii,
    /// x is log10 of [S II] 6716+6731 over H-alpha.
    Sii,
    /// x is log10 of [O I] 6300 over H-alpha.
    Oi,
}

/// The doublet of an electron density set.
///
/// ```
/// use ricemath_agn::settings::DensityDoublet;
/// assert_ne!(DensityDoublet::Sii, DensityDoublet::Oii);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DensityDoublet {
    /// [S II] 6716/6731.
    Sii,
    /// [O II] 3729/3726.
    Oii,
}

/// A demarcation hyperbola `y = a / (x + b) + c`, with `y = log10([O III] 5007 / H-beta)` and `x = log10(line / H-alpha)`.
/// The curve exists only on the left of its pole, `x < -b`. `b` has the sign of the records.
///
/// ```
/// use ricemath_agn::settings::DemarcationHyperbola;
/// assert_eq!(DemarcationHyperbola::KA03_SF_NII.b.value(), -0.05);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DemarcationHyperbola {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The diagram.
    pub diagram: LineDiagram,
    /// The numerator.
    pub a: Measured<f64>,
    /// The offset of the pole (the pole is at `-b`).
    pub b: Measured<f64>,
    /// The constant term.
    pub c: Measured<f64>,
    /// The intrinsic scatter (0: the source gives none; the documentation of the k01 sets gives the model error range).
    pub scatter: f64,
    /// Smallest `log_x` of the fit (`-inf`: the records give none).
    pub valid_min_log_x: f64,
    /// Largest `log_x` of the fit (`inf`: the records give none).
    pub valid_max_log_x: f64,
}

/// A demarcation line `y = slope x + intercept`.
///
/// ```
/// use ricemath_agn::settings::DemarcationLine;
/// assert_eq!(DemarcationLine::SCHAWINSKI07_NII.slope.value(), 1.05);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DemarcationLine {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The diagram.
    pub diagram: LineDiagram,
    /// The slope.
    pub slope: Measured<f64>,
    /// The intercept.
    pub intercept: Measured<f64>,
    /// The intrinsic scatter (0: the source gives none).
    pub scatter: f64,
    /// Smallest `log_x` of the fit (`-inf`: the records give none).
    pub valid_min_log_x: f64,
    /// Largest `log_x` of the fit (`inf`: the records give none).
    pub valid_max_log_x: f64,
}

/// A density-sensitive doublet: `ratio = a (b + n) / (c + n)`, `n` in cm^-3.
/// A ratio at or below `ratio_min`, or at or above `ratio_max`, does not measure a density.
///
/// ```
/// use ricemath_agn::settings::DoubletDensity;
/// assert_eq!(DoubletDensity::SANDERS16_SII.ratio_max.value(), 1.4484);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoubletDensity {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The doublet.
    pub doublet: DensityDoublet,
    /// The ratio at high density.
    pub a: Measured<f64>,
    /// The first density term in cm^-3.
    pub b: Measured<f64>,
    /// The second density term in cm^-3.
    pub c: Measured<f64>,
    /// Smallest ratio that measures a density.
    pub ratio_min: Measured<f64>,
    /// Largest ratio that measures a density.
    pub ratio_max: Measured<f64>,
    /// The intrinsic scatter (0: the source gives none).
    pub scatter: f64,
}

/// The form `T = a / (r - b) + c - d r + e r^2` with `r = log10(ratio)`, `T` in kelvin.
///
/// ```
/// use ricemath_agn::settings::OiiiTemperature;
/// assert_eq!(OiiiTemperature::PROXAUF14_OIII_TEMPERATURE.a.value(), 5294.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OiiiTemperature {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The numerator of the pole term in K.
    pub a: Measured<f64>,
    /// The pole (in `r`).
    pub b: Measured<f64>,
    /// The constant term in K.
    pub c: Measured<f64>,
    /// The coefficient of `r` (with a minus sign in the form), in K.
    pub d: Measured<f64>,
    /// The coefficient of `r^2` in K.
    pub e: Measured<f64>,
    /// The intrinsic scatter (0: the source gives none).
    pub scatter: f64,
    /// Smallest result in kelvin of the fit.
    pub valid_min_temperature_k: f64,
    /// Largest result in kelvin of the fit.
    pub valid_max_temperature_k: f64,
}

const fn hyperbola(
    key: &'static str,
    citation: &'static str,
    diagram: LineDiagram,
    (a, b, c): (f64, f64, f64),
) -> DemarcationHyperbola {
    DemarcationHyperbola {
        key,
        citation,
        diagram,
        a: ex(a),
        b: ex(b),
        c: ex(c),
        scatter: 0.0,
        valid_min_log_x: f64::NEG_INFINITY,
        valid_max_log_x: f64::INFINITY,
    }
}

const fn line(
    key: &'static str,
    citation: &'static str,
    diagram: LineDiagram,
    (slope, intercept): (f64, f64),
) -> DemarcationLine {
    DemarcationLine {
        key,
        citation,
        diagram,
        slope: ex(slope),
        intercept: ex(intercept),
        scatter: 0.0,
        valid_min_log_x: f64::NEG_INFINITY,
        valid_max_log_x: f64::INFINITY,
    }
}

const fn density(
    key: &'static str,
    citation: &'static str,
    doublet: DensityDoublet,
    (a, b, c): (f64, f64, f64),
    (ratio_min, ratio_max): (f64, f64),
) -> DoubletDensity {
    DoubletDensity {
        key,
        citation,
        doublet,
        a: ex(a),
        b: ex(b),
        c: ex(c),
        ratio_min: exact_ratio(ratio_min),
        ratio_max: exact_ratio(ratio_max),
        scatter: 0.0,
    }
}

fn finite_sd(m: Measured<f64>) -> bool {
    m.value().is_finite() && m.std_dev().is_finite() && m.std_dev() >= 0.0
}

impl DemarcationHyperbola {
    /// `k01_maxsb_nii`: theoretical maximum starburst line, [N II] (Kewley et al. 2001, Eq. 5). The model error range is +/-0.1 dex about the line (Fig. 16).
    pub const K01_MAXSB_NII: Self = hyperbola(
        "k01_maxsb_nii",
        "Kewley et al. 2001, arXiv:astro-ph/0106324 Eq. 5; read: direct",
        LineDiagram::Nii,
        (0.61, -0.47, 1.19),
    );
    /// `k01_maxsb_sii`: the same for [S II] (Eq. 6).
    pub const K01_MAXSB_SII: Self = hyperbola(
        "k01_maxsb_sii",
        "Kewley et al. 2001, arXiv:astro-ph/0106324 Eq. 6; read: direct",
        LineDiagram::Sii,
        (0.72, -0.32, 1.30),
    );
    /// `k01_maxsb_oi`: the same for [O I] (Eq. 7); `b` is +0.59.
    pub const K01_MAXSB_OI: Self = hyperbola(
        "k01_maxsb_oi",
        "Kewley et al. 2001, arXiv:astro-ph/0106324 Eq. 7; read: direct",
        LineDiagram::Oi,
        (0.73, 0.59, 1.33),
    );
    /// `ka03_sf_nii`: empirical star-forming limit on the [N II] diagram (Kauffmann et al. 2003, Eq. 1).
    pub const KA03_SF_NII: Self = hyperbola(
        "ka03_sf_nii",
        "Kauffmann et al. 2003, arXiv:astro-ph/0304239 Eq. 1; read: direct",
        LineDiagram::Nii,
        (0.61, -0.05, 1.3),
    );

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "k01_maxsb_nii",
        "k01_maxsb_sii",
        "k01_maxsb_oi",
        "ka03_sf_nii",
    ];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::DemarcationHyperbola;
    /// assert!(DemarcationHyperbola::by_key("ka03_sf_nii").is_some());
    /// assert!(DemarcationHyperbola::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#DemarcationHyperbola::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [
            Self::K01_MAXSB_NII,
            Self::K01_MAXSB_SII,
            Self::K01_MAXSB_OI,
            Self::KA03_SF_NII,
        ]
        .into_iter()
        .find(|s| s.key == key)
    }

    /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "a" => self.a,
            "b" => self.b,
            "c" => self.c,
            "scatter" => ex(self.scatter),
            "valid_min.log_x" => ex(self.valid_min_log_x),
            "valid_max.log_x" => ex(self.valid_max_log_x),
            _ => return None,
        })
    }

    /// True when each coefficient is finite with a standard deviation of 0 or more.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#DemarcationHyperbola::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        [self.a, self.b, self.c].into_iter().all(finite_sd)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}

impl DemarcationLine {
    /// `schawinski07_nii`: Seyfert / LINER division on the [N II] diagram (Schawinski et al. 2007, Eq. 1).
    pub const SCHAWINSKI07_NII: Self = line(
        "schawinski07_nii",
        "Schawinski et al. 2007, arXiv:0709.3015 Eq. 1; read: direct",
        LineDiagram::Nii,
        (1.05, 0.45),
    );
    /// `ke06_seyfert_liner_sii`: Seyfert / LINER division on the [S II] diagram (Kewley et al. 2006, Eq. 10).
    pub const KE06_SEYFERT_LINER_SII: Self = line(
        "ke06_seyfert_liner_sii",
        "Kewley et al. 2006, arXiv:astro-ph/0605681 Eq. 10; read: direct",
        LineDiagram::Sii,
        (1.89, 0.76),
    );
    /// `ke06_seyfert_liner_oi`: Seyfert / LINER division on the [O I] diagram (Eq. 11). The `x_asymptote` of the record is the pole of `k01_maxsb_oi`: it is no coefficient.
    pub const KE06_SEYFERT_LINER_OI: Self = line(
        "ke06_seyfert_liner_oi",
        "Kewley et al. 2006, arXiv:astro-ph/0605681 Eq. 11; read: direct",
        LineDiagram::Oi,
        (1.18, 1.30),
    );

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "schawinski07_nii",
        "ke06_seyfert_liner_sii",
        "ke06_seyfert_liner_oi",
    ];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::DemarcationLine;
    /// assert!(DemarcationLine::by_key("schawinski07_nii").is_some());
    /// assert!(DemarcationLine::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#DemarcationLine::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [
            Self::SCHAWINSKI07_NII,
            Self::KE06_SEYFERT_LINER_SII,
            Self::KE06_SEYFERT_LINER_OI,
        ]
        .into_iter()
        .find(|s| s.key == key)
    }

    /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "slope" => self.slope,
            "intercept" => self.intercept,
            "scatter" => ex(self.scatter),
            "valid_min.log_x" => ex(self.valid_min_log_x),
            "valid_max.log_x" => ex(self.valid_max_log_x),
            _ => return None,
        })
    }

    /// True when each coefficient is finite with a standard deviation of 0 or more.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#DemarcationLine::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        [self.slope, self.intercept].into_iter().all(finite_sd)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}

impl DoubletDensity {
    /// `sanders16_sii`: [S II] 6716/6731 at 10^4 K (Sanders et al. 2016, Eq. 6, Table 1).
    /// At 7000 K the densities are 15 to 20 per cent lower at a fixed ratio (the paper text).
    pub const SANDERS16_SII: Self = density(
        "sanders16_sii",
        "Sanders et al. 2016, arXiv:1509.03636 Eq. 6, Table 1; read: direct",
        DensityDoublet::Sii,
        (0.4315, 2107.0, 627.1),
        (0.4375, 1.4484),
    );
    /// `sanders16_oii`: [O II] 3729/3726 at 10^4 K (the same table).
    pub const SANDERS16_OII: Self = density(
        "sanders16_oii",
        "Sanders et al. 2016, arXiv:1509.03636 Eq. 6, Table 1; read: direct",
        DensityDoublet::Oii,
        (0.3771, 2468.0, 638.4),
        (0.3839, 1.4558),
    );

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &["sanders16_sii", "sanders16_oii"];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::DoubletDensity;
    /// assert!(DoubletDensity::by_key("sanders16_oii").is_some());
    /// assert!(DoubletDensity::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#DoubletDensity::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [Self::SANDERS16_SII, Self::SANDERS16_OII]
            .into_iter()
            .find(|s| s.key == key)
    }

    /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "a" => self.a,
            "b" => self.b,
            "c" => self.c,
            "ratio_min" => self.ratio_min,
            "ratio_max" => self.ratio_max,
            "scatter" => ex(self.scatter),
            _ => return None,
        })
    }

    /// True when `a`, `b`, `c` are above 0 and `a < ratio_min < ratio_max`, with standard deviations of 0 or more.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#DoubletDensity::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        [self.a, self.b, self.c, self.ratio_min, self.ratio_max]
            .into_iter()
            .all(finite_sd)
            && self.a.value() > 0.0
            && self.b.value() > 0.0
            && self.c.value() > 0.0
            && self.a.value() < self.ratio_min.value()
            && self.ratio_min.value() < self.ratio_max.value()
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}

impl OiiiTemperature {
    /// `proxauf14_oiii_temperature`: the electron temperature from (4959+5007)/4363 (Proxauf et al. 2014, Eq. 1). The record holds for densities up to a few 10^4 cm^-3.
    pub const PROXAUF14_OIII_TEMPERATURE: Self = Self {
        key: "proxauf14_oiii_temperature",
        citation: "Proxauf, Oettl & Kimeswenger 2014, arXiv:1311.5041 Eq. 1; read: direct",
        a: ex(5294.0),
        b: ex(0.848),
        c: ex(19047.0),
        d: ex(7769.0),
        e: ex(944.0),
        scatter: 0.0,
        valid_min_temperature_k: 5000.0,
        valid_max_temperature_k: 24000.0,
    };

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &["proxauf14_oiii_temperature"];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::OiiiTemperature;
    /// assert!(OiiiTemperature::by_key("proxauf14_oiii_temperature").is_some());
    /// assert!(OiiiTemperature::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#OiiiTemperature::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        if key == Self::PROXAUF14_OIII_TEMPERATURE.key {
            Some(Self::PROXAUF14_OIII_TEMPERATURE)
        } else {
            None
        }
    }

    /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "a" => self.a,
            "b" => self.b,
            "c" => self.c,
            "d" => self.d,
            "e" => self.e,
            "scatter" => ex(self.scatter),
            "valid_min.temperature_k" => ex(self.valid_min_temperature_k),
            "valid_max.temperature_k" => ex(self.valid_max_temperature_k),
            _ => return None,
        })
    }

    /// True when each coefficient is finite with a standard deviation of 0 or more.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#OiiiTemperature::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        [self.a, self.b, self.c, self.d, self.e]
            .into_iter()
            .all(finite_sd)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
            && self.valid_min_temperature_k < self.valid_max_temperature_k
    }
}
