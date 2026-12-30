//! The kinds of calibration sets of the bolometric corrections (module `bolometric`).
//!
//! The sets are in `spec/calibrations/shipped.tsv`; each source is in `docs/pages/calibrations.md`.

use crate::uncertain::Measured;

/// One coefficient of a set that has no standard deviation: exact.
const fn ex(v: f64) -> Measured<f64> {
    Measured::<f64>::constant(v, 0.0)
}

const L42: f64 = 1.0e42; // the reference luminosity of Netzer 2019, Eq. 3

fn positive(m: Measured<f64>) -> bool {
    m.value().is_finite() && m.value() > 0.0 && m.std_dev().is_finite() && m.std_dev() >= 0.0
}

/// The kind of set for a constant bolometric correction: `L_bol = factor * L_band`.
///
/// ```
/// use ricemath_agn::settings::ConstantCorrection;
/// assert_eq!(ConstantCorrection::HECKMAN04_OIII.key, "heckman04_oiii");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConstantCorrection {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The factor (above 0).
    pub factor: Measured<f64>,
    /// The scatter in dex (0: the source gives none).
    pub scatter: f64,
}

/// The kind of set for a power-law bolometric correction: `L_bol = coefficient (L / reference)^exponent L`.
///
/// ```
/// use ricemath_agn::settings::PowerLawCorrection;
/// assert_eq!(PowerLawCorrection::NETZER19_5100.key, "netzer19_5100");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PowerLawCorrection {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The coefficient (above 0).
    pub coefficient: Measured<f64>,
    /// The exponent (-10 to 10).
    pub exponent: Measured<f64>,
    /// The reference luminosity in erg/s (above 0).
    pub reference_luminosity_erg_s: Measured<f64>,
}

/// The kind of set for `K(L) = a (1 + (log10(L / L_sun) / b)^c)`.
///
/// ```
/// use ricemath_agn::settings::LogPowerCorrection;
/// assert_eq!(LogPowerCorrection::DURAS20_KX_LBOL_GENERAL.key, "duras20_kx_lbol_general");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogPowerCorrection {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The factor `a` (above 0).
    pub a: Measured<f64>,
    /// The scale `b` of the logarithm (above 0).
    pub b: Measured<f64>,
    /// The exponent `c` (above 0).
    pub c: Measured<f64>,
    /// The scatter in dex.
    pub scatter: f64,
}

const fn lpc(
    key: &'static str,
    citation: &'static str,
    (a, b, c): (Measured<f64>, Measured<f64>, Measured<f64>),
    scatter: f64,
) -> LogPowerCorrection {
    LogPowerCorrection {
        key,
        citation,
        a,
        b,
        c,
        scatter,
    }
}

const fn plc(
    key: &'static str,
    citation: &'static str,
    coefficient: f64,
    exponent: f64,
) -> PowerLawCorrection {
    PowerLawCorrection {
        key,
        citation,
        coefficient: ex(coefficient),
        exponent: ex(exponent),
        reference_luminosity_erg_s: ex(L42),
    }
}

impl ConstantCorrection {
    /// `heckman04_oiii`: `L_bol = k L([O III] 5007)`, the observed line luminosity, not corrected for extinction.
    pub const HECKMAN04_OIII: Self = Self {
        key: "heckman04_oiii",
        citation: "Heckman et al. 2004, arXiv:astro-ph/0406218 Section 2.3.2; read: direct",
        factor: ex(3500.0),
        scatter: 0.38,
    };
    /// `duras20_ko_lbol`: `L_bol = k nu L_nu` at 4400 Angstrom (B band), type 1 AGN.
    pub const DURAS20_KO_LBOL: Self = Self {
        key: "duras20_ko_lbol",
        citation: "Duras et al. 2020, arXiv:2001.09984 Table 2, row K_O(L_BOL); read: direct",
        factor: Measured::<f64>::constant(5.13, 0.10),
        scatter: 0.26,
    };
    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &["heckman04_oiii", "duras20_ko_lbol"];
    /// The named set with this key.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#ConstantCorrection::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [Self::HECKMAN04_OIII, Self::DURAS20_KO_LBOL]
            .into_iter()
            .find(|s| s.key == key)
    }
    /// The coefficient `name`.
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "factor" => self.factor,
            "scatter" => ex(self.scatter),
            _ => return None,
        })
    }
    /// True when each coefficient is in its range.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#ConstantCorrection::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        positive(self.factor) && self.scatter.is_finite() && self.scatter >= 0.0
    }
}

impl PowerLawCorrection {
    /// `netzer19_5100`: from `lambda L_lambda` at 5100 A (Netzer 2019, Table 1).
    pub const NETZER19_5100: Self = plc(
        "netzer19_5100",
        "Netzer 2019, arXiv:1907.09534 Eq. 3, Table 1, row L(5100A); read: direct",
        40.0,
        -0.2, // exact-ok: the exponent printed in Netzer 2019, Table 1
    );
    /// `netzer19_1400`: from `lambda L_lambda` at 1400 A.
    pub const NETZER19_1400: Self = plc(
        "netzer19_1400",
        "Netzer 2019, arXiv:1907.09534 Eq. 3, Table 1, row L(1400A); read: direct",
        7.0,
        -0.1,
    );
    /// `netzer19_xray`: from the 2-10 keV luminosity.
    pub const NETZER19_XRAY: Self = plc(
        "netzer19_xray",
        "Netzer 2019, arXiv:1907.09534 Eq. 3, Table 1, row L(2-10 keV); read: direct",
        7.0,
        0.3,
    );
    /// `netzer19_hbeta`: from the narrow H-beta line luminosity.
    pub const NETZER19_HBETA: Self = plc(
        "netzer19_hbeta",
        "Netzer 2019, arXiv:1907.09534 Eq. 3, Table 1, row L(narrow H-beta); read: direct",
        4580.0,
        0.18,
    );
    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "netzer19_5100",
        "netzer19_1400",
        "netzer19_xray",
        "netzer19_hbeta",
    ];
    /// The named set with this key.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#PowerLawCorrection::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [
            Self::NETZER19_5100,
            Self::NETZER19_1400,
            Self::NETZER19_XRAY,
            Self::NETZER19_HBETA,
        ]
        .into_iter()
        .find(|s| s.key == key)
    }
    /// The coefficient `name`.
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "coefficient" => self.coefficient,
            "exponent" => self.exponent,
            "reference_luminosity_erg_s" => self.reference_luminosity_erg_s,
            _ => return None,
        })
    }
    /// True when each coefficient is in its range.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#PowerLawCorrection::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        positive(self.coefficient)
            && positive(self.reference_luminosity_erg_s)
            && self.exponent.value().is_finite()
            && self.exponent.value().abs() <= 10.0
            && self.exponent.std_dev().is_finite()
            && self.exponent.std_dev() >= 0.0
    }
}

impl LogPowerCorrection {
    /// `duras20_kx_lbol_type1`: `K_X(L_bol)`, type 1 (Duras et al. 2020, Table 1).
    pub const DURAS20_KX_LBOL_TYPE1: Self = lpc(
        "duras20_kx_lbol_type1",
        "Duras et al. 2020, arXiv:2001.09984 Table 1, Eq. 2, type 1; read: direct",
        (
            Measured::<f64>::constant(12.76, 0.13),
            Measured::<f64>::constant(12.15, 0.01),
            Measured::<f64>::constant(18.78, 0.14),
        ),
        0.26,
    );
    /// `duras20_kx_lbol_type2`: `K_X(L_bol)`, type 2.
    pub const DURAS20_KX_LBOL_TYPE2: Self = lpc(
        "duras20_kx_lbol_type2",
        "Duras et al. 2020, arXiv:2001.09984 Table 1, Eq. 2, type 2; read: direct",
        (
            Measured::<f64>::constant(10.85, 0.08),
            Measured::<f64>::constant(11.90, 0.01),
            Measured::<f64>::constant(19.93, 0.29),
        ),
        0.27,
    );
    /// `duras20_kx_lbol_general`: `K_X(L_bol)`, all types.
    pub const DURAS20_KX_LBOL_GENERAL: Self = lpc(
        "duras20_kx_lbol_general",
        "Duras et al. 2020, arXiv:2001.09984 Table 1, Eq. 2, general; read: direct",
        (
            Measured::<f64>::constant(10.96, 0.06),
            Measured::<f64>::constant(11.93, 0.01),
            Measured::<f64>::constant(17.79, 0.10),
        ),
        0.27,
    );
    /// `duras20_kx_lx_general`: `K_X(L_X)`, all types, with the 2-10 keV luminosity.
    pub const DURAS20_KX_LX_GENERAL: Self = lpc(
        "duras20_kx_lx_general",
        "Duras et al. 2020, arXiv:2001.09984 Table 1, Eq. 3, general; read: direct",
        (
            Measured::<f64>::constant(15.33, 0.06),
            Measured::<f64>::constant(11.48, 0.01),
            Measured::<f64>::constant(16.20, 0.16),
        ),
        0.37,
    );
    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "duras20_kx_lbol_type1",
        "duras20_kx_lbol_type2",
        "duras20_kx_lbol_general",
        "duras20_kx_lx_general",
    ];
    /// The named set with this key.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LogPowerCorrection::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [
            Self::DURAS20_KX_LBOL_TYPE1,
            Self::DURAS20_KX_LBOL_TYPE2,
            Self::DURAS20_KX_LBOL_GENERAL,
            Self::DURAS20_KX_LX_GENERAL,
        ]
        .into_iter()
        .find(|s| s.key == key)
    }
    /// The coefficient `name`.
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "a" => self.a,
            "b" => self.b,
            "c" => self.c,
            "scatter" => ex(self.scatter),
            _ => return None,
        })
    }
    /// True when each coefficient is in its range.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LogPowerCorrection::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        positive(self.a)
            && positive(self.b)
            && positive(self.c)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}

/// The kind of set for the continuum corrections `L_bol = factor * lambda L_lambda` at three wavelengths.
///
/// ```
/// use ricemath_agn::settings::ContinuumCorrections;
/// assert_eq!(ContinuumCorrections::SHEN11_BC_DR7.key, "shen11_bc_dr7");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContinuumCorrections {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The factor for `lambda L_lambda` at 5100 Angstrom (above 0).
    pub factor_5100: Measured<f64>,
    /// The factor at 3000 Angstrom (above 0).
    pub factor_3000: Measured<f64>,
    /// The factor at 1350 Angstrom (above 0).
    pub factor_1350: Measured<f64>,
}

impl ContinuumCorrections {
    /// `shen11_bc_dr7`: the corrections of the SDSS DR7 quasar catalogue (the paper gives no uncertainty).
    pub const SHEN11_BC_DR7: Self = Self {
        key: "shen11_bc_dr7",
        citation: "Shen et al. 2011, arXiv:1006.5178 Section 4, catalogue columns; read: direct",
        factor_5100: ex(9.26),
        factor_3000: ex(5.15),
        factor_1350: ex(3.81),
    };
    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &["shen11_bc_dr7"];
    /// The named set with this key.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#ContinuumCorrections::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        (key == Self::SHEN11_BC_DR7.key).then_some(Self::SHEN11_BC_DR7)
    }
    /// The coefficient `name`.
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "factor_5100" => self.factor_5100,
            "factor_3000" => self.factor_3000,
            "factor_1350" => self.factor_1350,
            _ => return None,
        })
    }
    /// True when each coefficient is in its range.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#ContinuumCorrections::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        positive(self.factor_5100) && positive(self.factor_3000) && positive(self.factor_1350)
    }
}

/// The kind of set for a linear relation of logarithms:
/// `y = log_reference_y + intercept + slope (x - log_reference_x)`.
///
/// The sources print no covariance of slope and intercept: the library treats the two as independent, so the
/// part of the uncertainty from the coefficients can be much too large. To make the coefficients exact, set
/// their standard deviations to 0 (`Settings::set` with the keys `lx_luv.intercept_sd` and `lx_luv.slope_sd`).
///
/// ```
/// use ricemath_agn::settings::LogLinearRelation;
/// assert_eq!(LogLinearRelation::LUSSO16_ODR_G19.key, "lusso16_odr_g19");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogLinearRelation {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The intercept.
    pub intercept: Measured<f64>,
    /// The slope.
    pub slope: Measured<f64>,
    /// The reference of `x` (exact: 0, or the unit of the source).
    pub log_reference_x: Measured<f64>,
    /// The reference of `y` (exact: 0, or the unit of the source).
    pub log_reference_y: Measured<f64>,
    /// The scatter in dex (0: the source gives none for the sample).
    pub scatter: f64,
}

const fn llr(
    key: &'static str,
    citation: &'static str,
    intercept: Measured<f64>,
    slope: Measured<f64>,
    scatter: f64,
) -> LogLinearRelation {
    LogLinearRelation {
        key,
        citation,
        intercept,
        slope,
        log_reference_x: ex(0.0),
        log_reference_y: ex(0.0),
        scatter,
    }
}

/// A set with references (`x`, `y`) that are exact numbers of the units of the source.
const fn llr_ref(
    key: &'static str,
    citation: &'static str,
    intercept: Measured<f64>,
    slope: Measured<f64>,
    (reference_x, reference_y): (f64, f64),
    scatter: f64,
) -> LogLinearRelation {
    LogLinearRelation {
        key,
        citation,
        intercept,
        slope,
        log_reference_x: ex(reference_x),
        log_reference_y: ex(reference_y),
        scatter,
    }
}

impl LogLinearRelation {
    /// `just07_alphaox_luv`: `alpha_ox = q + m log L_2500` (Just et al. 2007, Eq. 3; 372 radio-quiet quasars,
    /// `L_2500` in erg/s/Hz). `scatter` is 0: the source prints a dispersion (0.10) for 51 luminous non-BAL
    /// quasars only, not for the sample of the fit.
    pub const JUST07_ALPHAOX_LUV: Self = llr(
        "just07_alphaox_luv",
        "Just et al. 2007, arXiv:0705.3059 Eq. 3; read: direct",
        Measured::<f64>::constant(2.705, 0.212),
        Measured::<f64>::constant(-0.140, 0.007),
        0.0,
    );
    /// `lusso16_odr_g19`: `log L_2keV = beta + gamma log L_2500`, ODR, 743 quasars with `1.9 <= Gamma_X <= 2.8`.
    pub const LUSSO16_ODR_G19: Self = llr(
        "lusso16_odr_g19",
        "Lusso & Risaliti 2016, arXiv:1602.01090 Table 4, ODR, 1.9<=Gamma_X<=2.8; read: direct",
        Measured::<f64>::constant(6.246, 0.378),
        Measured::<f64>::constant(0.667, 0.013),
        0.24,
    );
    /// `lusso16_odr_g16`: ODR, 1298 quasars with `1.6 <= Gamma_X <= 2.8`.
    pub const LUSSO16_ODR_G16: Self = llr(
        "lusso16_odr_g16",
        "Lusso & Risaliti 2016, arXiv:1602.01090 Table 4, ODR, 1.6<=Gamma_X<=2.8; read: direct",
        Measured::<f64>::constant(7.332, 0.365),
        Measured::<f64>::constant(0.634, 0.012),
        0.30,
    );
    /// `asmus15_x_from_mir`: `log(L_X / 1e43) = a + b log(L_12um / 1e43)`, the predictor of the intrinsic 2-10 keV
    /// luminosity from the nuclear 12 micrometre `nu L_nu` (Asmus et al. 2015, Eq. 2). `scatter` is 0: the
    /// record gives no number. This line is not the inverse of the fit of the other direction.
    pub const ASMUS15_X_FROM_MIR: Self = llr_ref(
        "asmus15_x_from_mir",
        "Asmus et al. 2015, arXiv:1508.05065 Eq. 2; read: direct",
        Measured::<f64>::constant(crate::exact::ratio(-8, 25), 0.03),
        Measured::<f64>::constant(0.95, 0.03),
        (43.0, 43.0),
        0.0,
    );
    /// `cavagnolo10_14`: `log(P_cav / 1e42) = q + m log(P_1.4GHz / 1e40)` (Cavagnolo et al. 2010, Eq. 1); scatter
    /// 0.78 dex; `P_cav = 4 p V / t`; radio galaxies in giant ellipticals and clusters.
    pub const CAVAGNOLO10_14: Self = llr_ref(
        "cavagnolo10_14",
        "Cavagnolo et al. 2010, arXiv:1006.5699 Eq. 1; read: direct",
        Measured::<f64>::constant(1.91, 0.18),
        Measured::<f64>::constant(0.75, 0.14),
        (40.0, 42.0),
        0.78,
    );
    /// `cavagnolo10_200_400`: the same with `nu P_nu` at 200 to 400 MHz (Eq. 2); scatter 0.61 dex.
    pub const CAVAGNOLO10_200_400: Self = llr_ref(
        "cavagnolo10_200_400",
        "Cavagnolo et al. 2010, arXiv:1006.5699 Eq. 2; read: direct",
        Measured::<f64>::constant(1.54, 0.12),
        Measured::<f64>::constant(0.64, 0.09),
        (40.0, 42.0),
        0.61,
    );
    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &[
        "just07_alphaox_luv",
        "lusso16_odr_g19",
        "lusso16_odr_g16",
        "asmus15_x_from_mir",
        "cavagnolo10_14",
        "cavagnolo10_200_400",
    ];
    /// The named set with this key.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LogLinearRelation::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [
            Self::JUST07_ALPHAOX_LUV,
            Self::LUSSO16_ODR_G19,
            Self::LUSSO16_ODR_G16,
            Self::ASMUS15_X_FROM_MIR,
            Self::CAVAGNOLO10_14,
            Self::CAVAGNOLO10_200_400,
        ]
        .into_iter()
        .find(|s| s.key == key)
    }
    /// The coefficient `name`.
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "intercept" => self.intercept,
            "slope" => self.slope,
            "log_reference_x" => self.log_reference_x,
            "log_reference_y" => self.log_reference_y,
            "scatter" => ex(self.scatter),
            _ => return None,
        })
    }
    /// True when each coefficient is in its range.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LogLinearRelation::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let fin = |m: Measured<f64>| {
            m.value().is_finite() && m.std_dev().is_finite() && m.std_dev() >= 0.0
        };
        fin(self.intercept)
            && fin(self.slope)
            && fin(self.log_reference_x)
            && fin(self.log_reference_y)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}

/// The kind of set for a plane of logarithms:
/// `y = log_reference_y + intercept + slope_1 (x1 - log_reference_1) + slope_2 (x2 - log_reference_2)`.
///
/// The sources print no covariance of the coefficients: the library treats them as independent, so the part of
/// the uncertainty from the coefficients can be much too large. To make the coefficients exact, set their
/// standard deviations to 0 (`Settings::set` with the keys `<field>.intercept_sd` and so on).
///
/// ```
/// use ricemath_agn::settings::LogPlaneRelation;
/// assert_eq!(LogPlaneRelation::MERLONI03_FUNDAMENTAL_PLANE.key, "merloni03_fundamental_plane");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogPlaneRelation {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The intercept.
    pub intercept: Measured<f64>,
    /// The slope of the first variable.
    pub slope_1: Measured<f64>,
    /// The slope of the second variable.
    pub slope_2: Measured<f64>,
    /// The reference of the first variable (exact).
    pub log_reference_1: Measured<f64>,
    /// The reference of the second variable (exact).
    pub log_reference_2: Measured<f64>,
    /// The reference of the result (exact).
    pub log_reference_y: Measured<f64>,
    /// The scatter in dex (0: the source gives none).
    pub scatter: f64,
}

impl LogPlaneRelation {
    /// `merloni03_fundamental_plane`: `log L_R = b + xi_RX log L_X + xi_RM log M` (Merloni et al. 2003, Eq. 5).
    /// `L_R` is `nu L_nu` of the core at 5 GHz, `L_X` the 2-10 keV luminosity (erg/s), `M` in solar masses.
    /// The source prints two unequal errors for `xi_RM` (+0.11, -0.09) and `b` (+4.05, -4.07): the standard
    /// deviation here is the larger one. The scatter is `sigma_R` (0.88 dex).
    pub const MERLONI03_FUNDAMENTAL_PLANE: Self = Self {
        key: "merloni03_fundamental_plane",
        citation: "Merloni et al. 2003, arXiv:astro-ph/0305261 Eq. 5; read: direct",
        intercept: Measured::<f64>::constant(7.33, 4.07),
        slope_1: Measured::<f64>::constant(0.60, 0.11),
        slope_2: Measured::<f64>::constant(0.78, 0.11),
        log_reference_1: ex(0.0),
        log_reference_2: ex(0.0),
        log_reference_y: ex(0.0),
        scatter: 0.88,
    };
    /// `gultekin19_mass_predictor`: `mu = mu0 + xi_R R + xi_X X` with `mu = log(M / 1e8)`, `R = log(L_R / 1e38)`,
    /// `X = log(L_X / 1e40)` (Gultekin et al. 2019, Eq. 8). `xi_X` has errors +0.16 and -0.15: the larger one is
    /// used. The paper prints `ln eps = -0.04` (+0.14, -0.13), the natural logarithm of the intrinsic scatter in
    /// the log-mass direction, so `scatter` is `exp(-0.04)` dex. The mass is the dependent variable: this is not
    /// the inverse of the fundamental plane of Merloni et al.
    pub const GULTEKIN19_MASS_PREDICTOR: Self = Self {
        key: "gultekin19_mass_predictor",
        citation: "Gultekin et al. 2019, arXiv:1901.02530 Eq. 8; read: direct",
        intercept: Measured::<f64>::constant(0.55, 0.22),
        slope_1: Measured::<f64>::constant(1.09, 0.10),
        slope_2: Measured::<f64>::constant(crate::exact::ratio(-59, 100), 0.16),
        log_reference_1: ex(38.0),
        log_reference_2: ex(40.0),
        log_reference_y: ex(8.0),
        scatter: 0.960_789_439_152_323_2,
    };
    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] =
        &["merloni03_fundamental_plane", "gultekin19_mass_predictor"];
    /// The named set with this key.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LogPlaneRelation::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        [
            Self::MERLONI03_FUNDAMENTAL_PLANE,
            Self::GULTEKIN19_MASS_PREDICTOR,
        ]
        .into_iter()
        .find(|s| s.key == key)
    }
    /// The coefficient `name`.
    pub(crate) fn coefficient_named(&self, name: &str) -> Option<Measured<f64>> {
        Some(match name {
            "intercept" => self.intercept,
            "slope_1" => self.slope_1,
            "slope_2" => self.slope_2,
            "log_reference_1" => self.log_reference_1,
            "log_reference_2" => self.log_reference_2,
            "log_reference_y" => self.log_reference_y,
            "scatter" => ex(self.scatter),
            _ => return None,
        })
    }
    /// True when each coefficient is in its range.
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#LogPlaneRelation::is_valid`.
    /// - No published source: definition.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let fin = |m: Measured<f64>| {
            m.value().is_finite() && m.std_dev().is_finite() && m.std_dev() >= 0.0
        };
        fin(self.intercept)
            && fin(self.slope_1)
            && fin(self.slope_2)
            && fin(self.log_reference_1)
            && fin(self.log_reference_2)
            && fin(self.log_reference_y)
            && self.scatter.is_finite()
            && self.scatter >= 0.0
    }
}
