//! The kinds `BolometricLf`, `LddeLf` and `IracWedge` and their named sets.
//!
//! The sets are in `spec/calibrations/shipped.tsv`. Each source is in `docs/pages/calibrations.md`.
//! The records give no intrinsic scatter and no valid range: `scatter` is 0 and the ranges are infinite.
//! A parameter that the paper fixed has a standard deviation of 0.

use crate::uncertain::Measured;

const fn ex(v: f64) -> Measured<f64> {
    Measured::<f64>::constant(v, 0.0)
}

const fn m(v: f64, sd: f64) -> Measured<f64> {
    Measured::<f64>::constant(v, sd)
}

fn finite_sd(m: Measured<f64>) -> bool {
    m.value().is_finite() && m.std_dev().is_finite() && m.std_dev() >= 0.0
}

macro_rules! lf_kind {
    ($(#[$meta:meta])* $name:ident { $($f:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            /// The key of the named set.
            pub key: &'static str,
            /// The citation of the set.
            pub citation: &'static str,
            $(
                #[doc = concat!("The coefficient `", stringify!($f), "`.")]
                pub $f: Measured<f64>,
            )+
            /// The intrinsic scatter (0: the record gives none).
            pub scatter: f64,
        }

        impl $name {
            /// The coefficient or field `name` (the names of `spec/calibrations/shipped.tsv`).
            pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
                Some(match name {
                    $(stringify!($f) => self.$f,)+
                    "scatter" => ex(self.scatter),
                    _ => return None,
                })
            }

            fn all_finite(&self) -> bool {
                [$(self.$f),+].into_iter().all(finite_sd)
                    && self.scatter.is_finite()
                    && self.scatter >= 0.0
            }
        }
    };
}

lf_kind!(
    /// The bolometric quasar luminosity function of Hopkins et al. 2007: a double power law whose break
    /// luminosity and slopes evolve with redshift (the "Full" fit).
    ///
    /// ```
    /// use ricemath_agn::settings::BolometricLf;
    /// assert_eq!(BolometricLf::HOPKINS2007_FULL_FIT_PARAMETERS.reference_redshift.value(), 2.0);
    /// ```
    BolometricLf {
        log_phi_star,
        log_luminosity_star_0,
        k_l1,
        k_l2,
        k_l3,
        gamma_1_0,
        k_gamma_1,
        gamma_2_0,
        k_gamma_2_1,
        k_gamma_2_2,
        reference_redshift,
        luminosity_unit_erg_s,
    }
);

lf_kind!(
    /// The luminosity-dependent density evolution (LDDE) X-ray luminosity function of Ueda et al. 2014
    /// (2-10 keV, Compton-thin AGN). Luminosities are log10 of erg/s.
    ///
    /// ```
    /// use ricemath_agn::settings::LddeLf;
    /// assert_eq!(LddeLf::UEDA2014_PARAMETERS.gamma_1.value(), 0.96);
    /// ```
    LddeLf {
        density,
        log_luminosity_star,
        gamma_1,
        gamma_2,
        p1,
        beta_1,
        p2,
        p3,
        log_luminosity_p,
        redshift_1,
        log_luminosity_a1,
        alpha_1,
        redshift_2,
        log_luminosity_a2,
        alpha_2,
    }
);

lf_kind!(
    /// The IRAC AGN selection wedge of Donley et al. 2012, with `x = log10(f5.8/f3.6)` and `y = log10(f8.0/f4.5)`.
    ///
    /// ```
    /// use ricemath_agn::settings::IracWedge;
    /// assert_eq!(IracWedge::DONLEY2012_IRAC_WEDGE.slope.value(), 1.21);
    /// ```
    IracWedge {
        x_min,
        y_min,
        slope,
        offset_lower,
        offset_upper
    }
);

impl BolometricLf {
    /// `hopkins2007_full_fit_parameters`: the "Full" column of Table 3 of Hopkins et al. 2007 (not the PLE column).
    pub const HOPKINS2007_FULL_FIT_PARAMETERS: Self = Self {
        key: "hopkins2007_full_fit_parameters",
        citation: "Hopkins, Richards & Hernquist 2007, arXiv:astro-ph/0605678 Table 3 (Full), Sections 4, 5; read: direct",
        // exact-ok-begin: the numbers of spec/calibrations/shipped.tsv (a leading minus is not in the literal)
        log_phi_star: m(-4.825, 0.060),
        log_luminosity_star_0: m(13.036, 0.043),
        k_l1: m(0.632, 0.077),
        k_l2: m(-11.76, 0.38),
        k_l3: m(-14.25, 0.80),
        gamma_1_0: m(0.417, 0.055),
        k_gamma_1: m(-0.623, 0.132),
        gamma_2_0: m(2.174, 0.055),
        k_gamma_2_1: m(1.460, 0.096),
        k_gamma_2_2: m(-0.793, 0.057),
        reference_redshift: ex(2.0),
        luminosity_unit_erg_s: ex(3.9e33),
        // exact-ok-end
        scatter: 0.0,
    };

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &["hopkins2007_full_fit_parameters"];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::BolometricLf;
    /// assert!(BolometricLf::by_key("hopkins2007_full_fit_parameters").is_some());
    /// assert!(BolometricLf::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#BolometricLf::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        (key == Self::HOPKINS2007_FULL_FIT_PARAMETERS.key)
            .then_some(Self::HOPKINS2007_FULL_FIT_PARAMETERS)
    }

    /// True when each coefficient is finite with a standard deviation of 0 or more, `1 + reference_redshift` and
    /// the luminosity unit are above 0.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#BolometricLf::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.all_finite()
            && self.reference_redshift.value() > -1.0
            && self.luminosity_unit_erg_s.value() > 0.0
    }
}

impl LddeLf {
    /// `ueda2014_parameters`: the 2-10 keV column of Table 4 of Ueda et al. 2014 and its note (fixed: p2, p3, the
    /// second cut-off redshift, `log_luminosity_p`, `log_luminosity_a2` and `alpha_2`). The density is for h70.
    pub const UEDA2014_PARAMETERS: Self = Self {
        key: "ueda2014_parameters",
        citation: "Ueda, Akiyama, Hasinger, Miyaji & Watson 2014, arXiv:1402.1836 Table 4 and its note, Eq. 14-19; read: direct",
        density: m(2.91e-6, 7e-8),
        log_luminosity_star: m(43.97, 0.06),
        gamma_1: m(0.96, 0.04),
        gamma_2: m(2.71, 0.09),
        p1: m(4.78, 0.16),
        beta_1: m(0.84, 0.18),
        // exact-ok-begin: the numbers of spec/calibrations/shipped.tsv (a leading minus is not in the literal)
        p2: ex(-1.5),
        p3: ex(-6.2),
        log_luminosity_p: ex(44.0),
        redshift_1: m(1.86, 0.07),
        log_luminosity_a1: m(44.61, 0.07),
        alpha_1: m(0.29, 0.02),
        redshift_2: ex(3.0),
        log_luminosity_a2: ex(44.0),
        alpha_2: ex(-0.1),
        // exact-ok-end
        scatter: 0.0,
    };

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &["ueda2014_parameters"];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::LddeLf;
    /// assert!(LddeLf::by_key("ueda2014_parameters").is_some());
    /// assert!(LddeLf::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LddeLf::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        (key == Self::UEDA2014_PARAMETERS.key).then_some(Self::UEDA2014_PARAMETERS)
    }

    /// True when each coefficient is finite with a standard deviation of 0 or more and `density` is above 0.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LddeLf::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.all_finite() && self.density.value() > 0.0
    }
}

impl IracWedge {
    /// `donley2012_irac_wedge`: Eq. 1 and 2 of Donley et al. 2012. Each number is exact.
    pub const DONLEY2012_IRAC_WEDGE: Self = Self {
        key: "donley2012_irac_wedge",
        citation: "Donley et al. 2012, arXiv:1201.3899 Eq. 1, 2; read: direct",
        x_min: ex(0.08),
        y_min: ex(0.15),
        slope: ex(1.21),
        offset_lower: ex(-0.27),
        offset_upper: ex(0.27),
        scatter: 0.0,
    };

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &["donley2012_irac_wedge"];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::IracWedge;
    /// assert!(IracWedge::by_key("donley2012_irac_wedge").is_some());
    /// assert!(IracWedge::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#IracWedge::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        (key == Self::DONLEY2012_IRAC_WEDGE.key).then_some(Self::DONLEY2012_IRAC_WEDGE)
    }

    /// True when each coefficient is finite with a standard deviation of 0 or more and the lower offset is
    /// not above the upper one.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#IracWedge::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.all_finite() && self.offset_lower.value() <= self.offset_upper.value()
    }
}
