//! The kind `LineGasMass` and its named sets: the ionised gas mass from the luminosity of one line.
//!
//! The sets are in `spec/calibrations/shipped.tsv`. Each source is in `docs/pages/calibrations.md`.
//! The valid ranges are infinite and `scatter` is 0, because the records give none.

use crate::uncertain::Measured;

const fn ex(v: f64) -> Measured<f64> {
    Measured::<f64>::constant(v, 0.0)
}

/// The line of a gas mass set.
///
/// ```
/// use ricemath_agn::settings::GasMassLine;
/// assert_ne!(GasMassLine::Hbeta, GasMassLine::Oiii5007);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GasMassLine {
    /// H-beta.
    Hbeta,
    /// H-alpha.
    Halpha,
    /// [O III] 5007.
    Oiii5007,
}

/// The relation `M = mass_msun C (L / luminosity_ref_erg_s) / (n / density_ref_cm3)`.
///
/// ```
/// use ricemath_agn::settings::LineGasMass;
/// assert_eq!(LineGasMass::CARNIANI15_MASS_OIII.mass_msun.value(), 0.8e8);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineGasMass {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The line of the luminosity.
    pub line: GasMassLine,
    /// The mass in solar masses at the reference luminosity and density (with C = 1).
    pub mass_msun: Measured<f64>,
    /// The reference luminosity in erg/s.
    pub luminosity_ref_erg_s: Measured<f64>,
    /// The reference electron density in cm^-3.
    pub density_ref_cm3: Measured<f64>,
    /// The intrinsic scatter (0: the source gives none).
    pub scatter: f64,
    /// Smallest luminosity of the fit in erg/s (the records give none).
    pub valid_min_luminosity_erg_s: f64,
    /// Largest luminosity of the fit in erg/s (the records give none).
    pub valid_max_luminosity_erg_s: f64,
    /// Smallest density of the fit in cm^-3 (the records give none).
    pub valid_min_density_cm3: f64,
    /// Largest density of the fit in cm^-3 (the records give none).
    pub valid_max_density_cm3: f64,
}

const fn set(
    key: &'static str,
    citation: &'static str,
    line: GasMassLine,
    (m, l0, n0): (f64, f64, f64),
) -> LineGasMass {
    LineGasMass {
        key,
        citation,
        line,
        mass_msun: ex(m),
        luminosity_ref_erg_s: ex(l0),
        density_ref_cm3: ex(n0),
        scatter: 0.0,
        valid_min_luminosity_erg_s: f64::NEG_INFINITY,
        valid_max_luminosity_erg_s: f64::INFINITY,
        valid_min_density_cm3: f64::NEG_INFINITY,
        valid_max_density_cm3: f64::INFINITY,
    }
}

impl LineGasMass {
    /// `carniani15_mass_hbeta`: Eq. 7 of Carniani et al. 2015, for T = 10^4 K.
    pub const CARNIANI15_MASS_HBETA: Self = set(
        "carniani15_mass_hbeta",
        "Carniani et al. 2015, arXiv:1506.03096 Eq. 7; read: direct",
        GasMassLine::Hbeta,
        (1.7e9, 1.0e44, 500.0),
    );
    /// `fiore17_mass_hbeta`: Eq. B.4 of Fiore et al. 2017, for T = 10^4 K.
    pub const FIORE17_MASS_HBETA: Self = set(
        "fiore17_mass_hbeta",
        "Fiore et al. 2017, arXiv:1702.04507 Eq. B.4; read: direct",
        GasMassLine::Hbeta,
        (7.8e8, 1.0e44, 1000.0),
    );
    /// `nesvadba17_mass_hbeta`: Eq. 2 of Nesvadba et al. 2017 (no C: the same as C = 1).
    pub const NESVADBA17_MASS_HBETA: Self = set(
        "nesvadba17_mass_hbeta",
        "Nesvadba et al. 2017, arXiv:1610.02057 Eq. 2; read: direct",
        GasMassLine::Hbeta,
        (9.5e8, 1.0e43, 100.0),
    );
    /// `nesvadba17_mass_halpha`: Eq. 1 of Nesvadba et al. 2017 (no C: the same as C = 1).
    pub const NESVADBA17_MASS_HALPHA: Self = set(
        "nesvadba17_mass_halpha",
        "Nesvadba et al. 2017, arXiv:1610.02057 Eq. 1; read: direct",
        GasMassLine::Halpha,
        (3.3e8, 1.0e43, 100.0),
    );
    /// `carniani15_mass_oiii`: Eq. 5 of Carniani et al. 2015, for T = 10^4 K.
    pub const CARNIANI15_MASS_OIII: Self = set(
        "carniani15_mass_oiii",
        "Carniani et al. 2015, arXiv:1506.03096 Eq. 5; read: direct",
        GasMassLine::Oiii5007,
        (0.8e8, 1.0e44, 500.0),
    );
    /// `fiore17_mass_oiii`: Eq. B.3 of Fiore et al. 2017, for T = 10^4 K.
    pub const FIORE17_MASS_OIII: Self = set(
        "fiore17_mass_oiii",
        "Fiore et al. 2017, arXiv:1702.04507 Eq. B.3; read: direct",
        GasMassLine::Oiii5007,
        (4.0e7, 1.0e44, 1000.0),
    );
    /// `canodiaz12_mass_oiii`: Eq. B.5 of Cano-Diaz et al. 2012 (main text: 5.3e7).
    pub const CANODIAZ12_MASS_OIII: Self = set(
        "canodiaz12_mass_oiii",
        "Cano-Diaz et al. 2012, arXiv:1112.3071 Eq. B.5; read: direct",
        GasMassLine::Oiii5007,
        (5.33e7, 1.0e44, 1000.0),
    );

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "carniani15_mass_hbeta",
        "fiore17_mass_hbeta",
        "nesvadba17_mass_hbeta",
        "nesvadba17_mass_halpha",
        "carniani15_mass_oiii",
        "fiore17_mass_oiii",
        "canodiaz12_mass_oiii",
    ];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::LineGasMass;
    /// assert!(LineGasMass::by_key("fiore17_mass_oiii").is_some());
    /// assert!(LineGasMass::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LineGasMass::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [
            Self::CARNIANI15_MASS_HBETA,
            Self::FIORE17_MASS_HBETA,
            Self::NESVADBA17_MASS_HBETA,
            Self::NESVADBA17_MASS_HALPHA,
            Self::CARNIANI15_MASS_OIII,
            Self::FIORE17_MASS_OIII,
            Self::CANODIAZ12_MASS_OIII,
        ]
        .into_iter()
        .find(|s| s.key == key)
    }

    /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "mass_msun" => self.mass_msun,
            "luminosity_ref_erg_s" => self.luminosity_ref_erg_s,
            "density_ref_cm3" => self.density_ref_cm3,
            "scatter" => ex(self.scatter),
            "valid_min.luminosity_erg_s" => ex(self.valid_min_luminosity_erg_s),
            "valid_max.luminosity_erg_s" => ex(self.valid_max_luminosity_erg_s),
            "valid_min.density_cm3" => ex(self.valid_min_density_cm3),
            "valid_max.density_cm3" => ex(self.valid_max_density_cm3),
            _ => return None,
        })
    }
}
