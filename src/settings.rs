//! Settings: cited constants that the user can change (`spec/settings.md`).
//!
//! The values of this file are the lines of `spec/constants.tsv` and `spec/settings.tsv`
//! (the test `tests/settings_data.rs` compares them). The constants block is written by
//! `tools/oracle/gen_settings_rs.py`.

use crate::config::{ConfigError, ConfigErrorKind};
use crate::exact::{fraction, ratio};
use crate::uncertain::Measured;

pub use crate::calibration::{RadiusLuminosity, VirialCalibration};
pub use crate::calibration_bolometric::{
    ConstantCorrection, ContinuumCorrections, LogLinearRelation, LogPlaneRelation,
    LogPowerCorrection, PowerLawCorrection,
};
pub use crate::calibration_diagnostics::{
    DemarcationHyperbola, DemarcationLine, DensityDoublet, DoubletDensity, LineDiagram,
    OiiiTemperature,
};
pub use crate::calibration_lf::{BolometricLf, IracWedge, LddeLf};
pub use crate::calibration_outflow::{GasMassLine, LineGasMass};
pub use crate::scaling::HostScaling;

/// The physical and astronomical constants, in SI units. Each is finite and above 0.
///
/// ```
/// use ricemath_agn::settings::Constants;
/// let c = Constants::CODATA2022_IAU2015;
/// assert_eq!(c.speed_of_light.value(), 299_792_458.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constants {
    /// The key of the named set (or the key that the user gives a set of their own).
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// `gravitational_constant` in SI units (see `spec/constants.tsv`).
    pub gravitational_constant: Measured<f64>,
    /// `speed_of_light` in SI units (see `spec/constants.tsv`).
    pub speed_of_light: Measured<f64>,
    /// `planck_constant` in SI units (see `spec/constants.tsv`).
    pub planck_constant: Measured<f64>,
    /// `boltzmann_constant` in SI units (see `spec/constants.tsv`).
    pub boltzmann_constant: Measured<f64>,
    /// `elementary_charge` in SI units (see `spec/constants.tsv`).
    pub elementary_charge: Measured<f64>,
    /// `stefan_boltzmann_constant` in SI units (see `spec/constants.tsv`).
    pub stefan_boltzmann_constant: Measured<f64>,
    /// `proton_mass` in SI units (see `spec/constants.tsv`).
    pub proton_mass: Measured<f64>,
    /// `electron_mass` in SI units (see `spec/constants.tsv`).
    pub electron_mass: Measured<f64>,
    /// `atomic_mass_constant` in SI units (see `spec/constants.tsv`).
    pub atomic_mass_constant: Measured<f64>,
    /// `thomson_cross_section` in SI units (see `spec/constants.tsv`).
    pub thomson_cross_section: Measured<f64>,
    /// `solar_mass_parameter` in SI units (see `spec/constants.tsv`).
    pub solar_mass_parameter: Measured<f64>,
    /// `solar_luminosity` in SI units (see `spec/constants.tsv`).
    pub solar_luminosity: Measured<f64>,
    /// `solar_radius` in SI units (see `spec/constants.tsv`).
    pub solar_radius: Measured<f64>,
    /// `bolometric_zero_point_luminosity` in SI units (see `spec/constants.tsv`).
    pub bolometric_zero_point_luminosity: Measured<f64>,
    /// `astronomical_unit` in SI units (see `spec/constants.tsv`).
    pub astronomical_unit: Measured<f64>,
    /// `parsec` in SI units (see `spec/constants.tsv`).
    pub parsec: Measured<f64>,
    /// `julian_year` in SI units (see `spec/constants.tsv`).
    pub julian_year: Measured<f64>,
}

impl Constants {
    /// The named set `codata2022_iau2015`.
    pub const CODATA2022_IAU2015: Self = Self {
        key: "codata2022_iau2015",
        citation: "CODATA 2022, arXiv:2409.03787 Tables XXXII, XXXIII; IAU 2015 B3, arXiv:1605.09788 Table 1, Section 5; IAU 2015 B2, arXiv:1510.06262 Eq. 1; IAU 2012 B2, arXiv:1510.07674 Endnote 4; Julian year, arXiv:1409.7583; read: direct",
        gravitational_constant: Measured::<f64>::constant(6.67430e-11, 0.00015e-11),
        speed_of_light: Measured::<f64>::constant(299_792_458.0, 0.0),
        planck_constant: Measured::<f64>::constant(6.626_070_15e-34, 0.0),
        boltzmann_constant: Measured::<f64>::constant(1.380_649e-23, 0.0),
        elementary_charge: Measured::<f64>::constant(1.602_176_634e-19, 0.0),
        stefan_boltzmann_constant: Measured::<f64>::constant(5.670_374_419_184_429_4e-08, 0.0),
        proton_mass: Measured::<f64>::constant(1.672_621_925_95e-27, 0.000_000_000_52e-27),
        electron_mass: Measured::<f64>::constant(9.109_383_713_9e-31, 0.000_000_002_8e-31),
        atomic_mass_constant: Measured::<f64>::constant(1.660_539_068_92e-27, 0.000_000_000_52e-27),
        thomson_cross_section: Measured::<f64>::constant(6.652_458_705_1e-29, 0.000_000_006_2e-29),
        solar_mass_parameter: Measured::<f64>::constant(1.327_124_4e20, 0.0),
        solar_luminosity: Measured::<f64>::constant(3.828e26, 0.0),
        solar_radius: Measured::<f64>::constant(6.957e8, 0.0),
        bolometric_zero_point_luminosity: Measured::<f64>::constant(3.0128e28, 0.0),
        astronomical_unit: Measured::<f64>::constant(149_597_870_700.0, 0.0),
        parsec: Measured::<f64>::constant(3.085_677_581_491_367e+16, 0.0),
        julian_year: Measured::<f64>::constant(31_557_600.0, 0.0),
    };

    /// The keys of the named sets of constants.
    pub const KEYS: &'static [&'static str] = &["codata2022_iau2015"];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::Constants;
    /// assert!(Constants::by_key("codata2022_iau2015").is_some());
    /// assert!(Constants::by_key("codata1900").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#Constants::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        if key == Self::CODATA2022_IAU2015.key {
            Some(Self::CODATA2022_IAU2015)
        } else {
            None
        }
    }

    /// The solar mass in kilograms: `solar_mass_parameter / gravitational_constant`, with the
    /// standard deviation that follows (independent inputs, first order).
    ///
    /// ```
    /// use ricemath_agn::settings::Constants;
    /// let m = Constants::CODATA2022_IAU2015.solar_mass();
    /// assert!((m.value() / 1.988e30 - 1.0).abs() < 1e-3);
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#Constants::solar_mass`.
    /// - No published source: derived.
    #[must_use]
    pub fn solar_mass(&self) -> Measured<f64> {
        let gm = self.solar_mass_parameter;
        let g = self.gravitational_constant;
        let value = gm.value() / g.value();
        let rel_g = g.std_dev() / g.value();
        let rel_gm = gm.std_dev() / gm.value();
        Measured::<f64>::constant(value, value * libm::sqrt(rel_g * rel_g + rel_gm * rel_gm))
    }
}

/// One numeric key of the table of settings: the generic parser knows only this record.
pub(crate) struct Entry {
    pub(crate) name: &'static str,
    pub(crate) get: fn(&Settings) -> Measured<f64>,
    pub(crate) set: fn(&mut Settings, Measured<f64>),
    /// Lower bound (exclusive when `min_open`).
    pub(crate) min: f64,
    pub(crate) min_open: bool,
    /// Upper bound (inclusive).
    pub(crate) max: f64,
    pub(crate) cite: &'static str,
}

impl Entry {
    pub(crate) fn in_range(&self, v: f64) -> bool {
        v.is_finite() && (v > self.min || (!self.min_open && v >= self.min)) && v <= self.max
    }
}

/// A field of `Settings` that selects a named set and has coefficients.
pub(crate) struct SetField {
    pub(crate) name: &'static str,
    pub(crate) entries: &'static [Entry],
    pub(crate) select: fn(&mut Settings, &str) -> bool,
    pub(crate) selected: fn(&Settings) -> &'static str,
    pub(crate) named: fn(&str) -> bool,
}

macro_rules! entry {
    ($f:ident) => {
        Entry {
            name: stringify!($f),
            get: |s| s.constants.$f,
            set: |s, m| s.constants.$f = m,
            min: 0.0,
            min_open: true,
            max: f64::MAX,
            cite: "spec/constants.tsv",
        }
    };
}

static CONSTANT_ENTRIES: [Entry; 17] = [
    entry!(gravitational_constant),
    entry!(speed_of_light),
    entry!(planck_constant),
    entry!(boltzmann_constant),
    entry!(elementary_charge),
    entry!(stefan_boltzmann_constant),
    entry!(proton_mass),
    entry!(electron_mass),
    entry!(atomic_mass_constant),
    entry!(thomson_cross_section),
    entry!(solar_mass_parameter),
    entry!(solar_luminosity),
    entry!(solar_radius),
    entry!(bolometric_zero_point_luminosity),
    entry!(astronomical_unit),
    entry!(parsec),
    entry!(julian_year),
];

macro_rules! tdr {
    ($f:ident, $min:expr, $open:expr) => {
        Entry {
            name: stringify!($f),
            get: |s| s.thin_disc_rate.$f,
            set: |s, m| s.thin_disc_rate.$f = m,
            min: $min,
            min_open: $open,
            max: f64::MAX,
            cite: "davislaor11_mdot",
        }
    };
}

static THIN_DISC_RATE_ENTRIES: [Entry; 5] = [
    tdr!(coefficient, 0.0, true),
    tdr!(luminosity_exponent, -f64::MAX, false),
    tdr!(mass_exponent, -f64::MAX, false),
    tdr!(reference_luminosity, 0.0, true),
    tdr!(reference_mass, 0.0, true),
];

macro_rules! tdr2 {
    ($f:ident, $min:expr, $open:expr) => {
        Entry {
            name: stringify!($f),
            get: |s| s.thin_disc_dimensionless_rate.$f,
            set: |s, m| s.thin_disc_dimensionless_rate.$f = m,
            min: $min,
            min_open: $open,
            max: f64::MAX,
            cite: "du16_dimensionless_mdot",
        }
    };
}

static THIN_DISC_DIMENSIONLESS_RATE_ENTRIES: [Entry; 5] = [
    tdr2!(coefficient, 0.0, true),
    tdr2!(luminosity_exponent, -f64::MAX, false),
    tdr2!(mass_exponent, -f64::MAX, false),
    tdr2!(reference_luminosity, 0.0, true),
    tdr2!(reference_mass, 0.0, true),
];

macro_rules! vent {
    ($field:ident, $c:ident, $min:expr, $open:expr, $max:expr) => {
        Entry {
            name: stringify!($c),
            get: |s| s.$field.$c,
            set: |s, m| s.$field.$c = m,
            min: $min,
            min_open: $open,
            max: $max,
            cite: stringify!($field),
        }
    };
}

macro_rules! virial_entries {
    ($name:ident, $field:ident) => {
        static $name: [Entry; 7] = [
            vent!($field, zero_point, -100.0, false, 100.0),
            vent!($field, coefficient, 0.0, true, f64::MAX),
            vent!($field, log_virial_factor, -100.0, false, 100.0),
            vent!($field, luminosity_exponent, -10.0, false, 10.0),
            vent!($field, width_exponent, -10.0, false, 10.0),
            vent!($field, reference_luminosity_erg_s, 0.0, true, f64::MAX),
            vent!($field, reference_width_km_s, 0.0, true, f64::MAX),
        ];
    };
}

virial_entries!(VIRIAL_HBETA_ENTRIES, virial_hbeta);
virial_entries!(VIRIAL_MGII_ENTRIES, virial_mgii);
virial_entries!(VIRIAL_CIV_ENTRIES, virial_civ);
virial_entries!(VIRIAL_HALPHA_ENTRIES, virial_halpha);

static RADIUS_LUMINOSITY_HBETA_ENTRIES: [Entry; 5] = [
    vent!(radius_luminosity_hbeta, zero_point, -100.0, false, 100.0),
    vent!(radius_luminosity_hbeta, coefficient, 0.0, true, f64::MAX),
    vent!(
        radius_luminosity_hbeta,
        luminosity_exponent,
        -10.0,
        false,
        10.0
    ),
    vent!(
        radius_luminosity_hbeta,
        reference_luminosity_erg_s,
        0.0,
        true,
        f64::MAX
    ),
    vent!(
        radius_luminosity_hbeta,
        radius_unit_light_days,
        0.0,
        true,
        f64::MAX
    ),
];

macro_rules! diag_entries {
    ($name:ident, $field:ident, [$(($c:ident, $min:expr, $open:expr)),*]) => {
        static $name: [Entry; diag_entries!(@count $($c)*)] = [
            $(vent!($field, $c, $min, $open, f64::MAX)),*
        ];
    };
    (@count) => { 0 };
    (@count $h:ident $($t:ident)*) => { 1 + diag_entries!(@count $($t)*) };
}

diag_entries!(
    NII_STAR_FORMING_LIMIT_ENTRIES,
    nii_star_forming_limit,
    [(a, 0.0, true), (b, -f64::MAX, false), (c, -f64::MAX, false)]
);
diag_entries!(
    NII_MAXIMUM_STARBURST_ENTRIES,
    nii_maximum_starburst,
    [(a, 0.0, true), (b, -f64::MAX, false), (c, -f64::MAX, false)]
);
diag_entries!(
    NII_SEYFERT_LINER_ENTRIES,
    nii_seyfert_liner,
    [(slope, -f64::MAX, false), (intercept, -f64::MAX, false)]
);
diag_entries!(
    SII_MAXIMUM_STARBURST_ENTRIES,
    sii_maximum_starburst,
    [(a, 0.0, true), (b, -f64::MAX, false), (c, -f64::MAX, false)]
);
diag_entries!(
    SII_SEYFERT_LINER_ENTRIES,
    sii_seyfert_liner,
    [(slope, -f64::MAX, false), (intercept, -f64::MAX, false)]
);
diag_entries!(
    OI_MAXIMUM_STARBURST_ENTRIES,
    oi_maximum_starburst,
    [(a, 0.0, true), (b, -f64::MAX, false), (c, -f64::MAX, false)]
);
diag_entries!(
    OI_SEYFERT_LINER_ENTRIES,
    oi_seyfert_liner,
    [(slope, -f64::MAX, false), (intercept, -f64::MAX, false)]
);
diag_entries!(
    DENSITY_SII_ENTRIES,
    density_sii,
    [
        (a, 0.0, true),
        (b, 0.0, true),
        (c, 0.0, true),
        (ratio_min, 0.0, true),
        (ratio_max, 0.0, true)
    ]
);
diag_entries!(
    DENSITY_OII_ENTRIES,
    density_oii,
    [
        (a, 0.0, true),
        (b, 0.0, true),
        (c, 0.0, true),
        (ratio_min, 0.0, true),
        (ratio_max, 0.0, true)
    ]
);
diag_entries!(
    GAS_MASS_HBETA_ENTRIES,
    gas_mass_hbeta,
    [
        (mass_msun, 0.0, true),
        (luminosity_ref_erg_s, 0.0, true),
        (density_ref_cm3, 0.0, true)
    ]
);
diag_entries!(
    GAS_MASS_HALPHA_ENTRIES,
    gas_mass_halpha,
    [
        (mass_msun, 0.0, true),
        (luminosity_ref_erg_s, 0.0, true),
        (density_ref_cm3, 0.0, true)
    ]
);
diag_entries!(
    GAS_MASS_OIII_ENTRIES,
    gas_mass_oiii,
    [
        (mass_msun, 0.0, true),
        (luminosity_ref_erg_s, 0.0, true),
        (density_ref_cm3, 0.0, true)
    ]
);
diag_entries!(
    TEMPERATURE_OIII_ENTRIES,
    temperature_oiii,
    [
        (a, -f64::MAX, false),
        (b, -f64::MAX, false),
        (c, -f64::MAX, false),
        (d, -f64::MAX, false),
        (e, -f64::MAX, false)
    ]
);

macro_rules! lf_entries {
    ($name:ident, $field:ident, [$(($c:ident, $min:expr, $open:expr)),*]) => {
        static $name: [Entry; lf_entries!(@count $($c)*)] = [
            $(vent!($field, $c, $min, $open, f64::MAX)),*
        ];
    };
    (@count) => { 0 };
    (@count $h:ident $($t:ident)*) => { 1 + lf_entries!(@count $($t)*) };
}

lf_entries!(
    BOLOMETRIC_LF_ENTRIES,
    bolometric_lf,
    [
        (log_phi_star, -f64::MAX, false),
        (log_luminosity_star_0, -f64::MAX, false),
        (k_l1, -f64::MAX, false),
        (k_l2, -f64::MAX, false),
        (k_l3, -f64::MAX, false),
        (gamma_1_0, -f64::MAX, false),
        (k_gamma_1, -f64::MAX, false),
        (gamma_2_0, -f64::MAX, false),
        (k_gamma_2_1, -f64::MAX, false),
        (k_gamma_2_2, -f64::MAX, false),
        (reference_redshift, -1.0, true),
        (luminosity_unit_erg_s, 0.0, true)
    ]
);
lf_entries!(
    XRAY_LF_ENTRIES,
    xray_lf,
    [
        (density, 0.0, true),
        (log_luminosity_star, -f64::MAX, false),
        (gamma_1, -f64::MAX, false),
        (gamma_2, -f64::MAX, false),
        (p1, -f64::MAX, false),
        (beta_1, -f64::MAX, false),
        (p2, -f64::MAX, false),
        (p3, -f64::MAX, false),
        (log_luminosity_p, -f64::MAX, false),
        (redshift_1, 0.0, true),
        (log_luminosity_a1, -f64::MAX, false),
        (alpha_1, -f64::MAX, false),
        (redshift_2, 0.0, true),
        (log_luminosity_a2, -f64::MAX, false),
        (alpha_2, -f64::MAX, false)
    ]
);
lf_entries!(
    IRAC_WEDGE_ENTRIES,
    irac_wedge,
    [
        (x_min, -f64::MAX, false),
        (y_min, -f64::MAX, false),
        (slope, -f64::MAX, false),
        (offset_lower, -f64::MAX, false),
        (offset_upper, -f64::MAX, false)
    ]
);

macro_rules! hs_entries {
    ($name:ident, $field:ident) => {
        static $name: [Entry; 5] = [
            vent!($field, zero_point, -100.0, false, 100.0),
            vent!($field, coefficient, 0.0, true, f64::MAX),
            vent!($field, mass_unit_msun, 0.0, true, f64::MAX),
            vent!($field, exponent, -10.0, false, 10.0),
            vent!($field, reference, 0.0, true, f64::MAX),
        ];
    };
}

hs_entries!(
    SCALING_VELOCITY_DISPERSION_ENTRIES,
    scaling_velocity_dispersion
);
hs_entries!(SCALING_BULGE_MASS_ENTRIES, scaling_bulge_mass);
hs_entries!(
    SCALING_BULGE_LUMINOSITY_K_ENTRIES,
    scaling_bulge_luminosity_k
);
hs_entries!(
    SCALING_BULGE_LUMINOSITY_V_ENTRIES,
    scaling_bulge_luminosity_v
);
hs_entries!(SCALING_STELLAR_MASS_ENTRIES, scaling_stellar_mass);

static CONTINUUM_CORRECTIONS_ENTRIES: [Entry; 3] = [
    vent!(continuum_corrections, factor_5100, 0.0, true, f64::MAX),
    vent!(continuum_corrections, factor_3000, 0.0, true, f64::MAX),
    vent!(continuum_corrections, factor_1350, 0.0, true, f64::MAX),
];

static CONSTANT_CORRECTION_ENTRIES: [Entry; 1] =
    [vent!(constant_correction, factor, 0.0, true, f64::MAX)];

macro_rules! llr_entries {
    ($name:ident, $field:ident) => {
        static $name: [Entry; 4] = [
            vent!($field, intercept, -1000.0, false, 1000.0),
            vent!($field, slope, -100.0, false, 100.0),
            vent!($field, log_reference_x, -1000.0, false, 1000.0),
            vent!($field, log_reference_y, -1000.0, false, 1000.0),
        ];
    };
}

llr_entries!(LX_LUV_ENTRIES, lx_luv);
llr_entries!(ALPHA_OX_LUV_ENTRIES, alpha_ox_luv);
llr_entries!(XRAY_MIR_ENTRIES, xray_mir);
llr_entries!(CAVITY_POWER_RADIO_ENTRIES, cavity_power_radio);

macro_rules! plane_entries {
    ($name:ident, $field:ident) => {
        static $name: [Entry; 6] = [
            vent!($field, intercept, -1000.0, false, 1000.0),
            vent!($field, slope_1, -100.0, false, 100.0),
            vent!($field, slope_2, -100.0, false, 100.0),
            vent!($field, log_reference_1, -1000.0, false, 1000.0),
            vent!($field, log_reference_2, -1000.0, false, 1000.0),
            vent!($field, log_reference_y, -1000.0, false, 1000.0),
        ];
    };
}

plane_entries!(FUNDAMENTAL_PLANE_RADIO_ENTRIES, fundamental_plane_radio);
plane_entries!(FUNDAMENTAL_PLANE_MASS_ENTRIES, fundamental_plane_mass);

static POWER_LAW_CORRECTION_ENTRIES: [Entry; 3] = [
    vent!(power_law_correction, coefficient, 0.0, true, f64::MAX),
    vent!(power_law_correction, exponent, -10.0, false, 10.0),
    vent!(
        power_law_correction,
        reference_luminosity_erg_s,
        0.0,
        true,
        f64::MAX
    ),
];

macro_rules! lpc_entries {
    ($name:ident, $field:ident) => {
        static $name: [Entry; 3] = [
            vent!($field, a, 0.0, true, f64::MAX),
            vent!($field, b, 0.0, true, f64::MAX),
            vent!($field, c, 0.0, true, f64::MAX),
        ];
    };
}

lpc_entries!(XRAY_CORRECTION_FROM_BOL_ENTRIES, xray_correction_from_bol);
lpc_entries!(XRAY_CORRECTION_FROM_X_ENTRIES, xray_correction_from_x);

macro_rules! number {
    ($f:ident, $min:expr, $open:expr, $max:expr, $cite:expr) => {
        Entry {
            name: stringify!($f),
            get: |s| s.$f,
            set: |s, m| s.$f = m,
            min: $min,
            min_open: $open,
            max: $max,
            cite: $cite,
        }
    };
}

/// The largest `f64` below 1 (a bound that is "below 1").
const BELOW_ONE: f64 = 1.0 - f64::EPSILON / 2.0;

/// The plain numeric fields of `Settings` (a task that adds one adds an entry here).
pub(crate) static NUMBERS: [Entry; 9] = [
    number!(
        electron_mean_molecular_weight,
        1.0,
        false,
        2.5,
        "eddington_pure_h"
    ),
    number!(
        radiative_efficiency,
        0.0,
        true,
        BELOW_ONE,
        "yutremaine02_salpeter"
    ),
    number!(eddington_rate_efficiency, 0.0, true, 1.0, "eddington_kappa"),
    number!(
        log_virial_factor_line_dispersion,
        -3.0,
        false,
        3.0,
        "woo15_f_fwhm_sigma"
    ),
    number!(
        log_virial_factor_fwhm,
        -3.0,
        false,
        3.0,
        "woo15_f_fwhm_sigma"
    ),
    number!(
        radio_loudness_frequency_ghz,
        0.1,
        false,
        100.0,
        "jiang07_radio_loudness"
    ),
    number!(outflow_geometry_factor, 0.0, true, f64::MAX, "fiore17_rate"),
    number!(
        outflow_velocity_sigma_factor,
        0.0,
        false,
        f64::MAX,
        "fiore17_vmax"
    ),
    number!(
        density_condensation_factor,
        0.0,
        true,
        1.0,
        "carniani15_mass_oiii"
    ),
];

/// The fields that select a named set (a task that adds one adds an entry here).
macro_rules! kind_field {
    ($name:ident, $kind:ident, $entries:ident, $keys:expr) => {
        SetField {
            name: stringify!($name),
            entries: &$entries,
            select: |s, key| {
                if !$keys.contains(&key) {
                    return false;
                }
                match $kind::by_key(key) {
                    Some(c) => {
                        s.$name = c;
                        true
                    }
                    None => false,
                }
            },
            selected: |s| s.$name.key,
            named: |key| $keys.contains(&key),
        }
    };
}

pub(crate) static SET_FIELDS: [SetField; 40] = [
    kind_field!(
        scaling_velocity_dispersion,
        HostScaling,
        SCALING_VELOCITY_DISPERSION_ENTRIES,
        [
            "kh13_msigma",
            "mm13_msigma_all",
            "mm13_msigma_early",
            "mm13_msigma_late",
            "gultekin09_msigma_all",
            "gsh20_msigma_all_lim",
            "gsh20_msigma_early",
            "gsh20_msigma_late_lim",
            "vdbosch16_msigma"
        ]
    ),
    kind_field!(
        scaling_bulge_mass,
        HostScaling,
        SCALING_BULGE_MASS_ENTRIES,
        ["kh13_mbulge", "mm13_mbulge_dyn"]
    ),
    kind_field!(
        scaling_bulge_luminosity_k,
        HostScaling,
        SCALING_BULGE_LUMINOSITY_K_ENTRIES,
        ["kh13_mlk"]
    ),
    kind_field!(
        scaling_bulge_luminosity_v,
        HostScaling,
        SCALING_BULGE_LUMINOSITY_V_ENTRIES,
        ["mm13_ml_early", "gultekin09_ml_v"]
    ),
    kind_field!(
        scaling_stellar_mass,
        HostScaling,
        SCALING_STELLAR_MASS_ENTRIES,
        [
            "rv15_mbh_mstar_agn",
            "rv15_mbh_mstar_ellipticals",
            "gsh20_mstar_all_lim",
            "gsh20_mstar_early",
            "gsh20_mstar_late_lim"
        ]
    ),
    kind_field!(
        continuum_corrections,
        ContinuumCorrections,
        CONTINUUM_CORRECTIONS_ENTRIES,
        ["shen11_bc_dr7"]
    ),
    kind_field!(
        constant_correction,
        ConstantCorrection,
        CONSTANT_CORRECTION_ENTRIES,
        ["heckman04_oiii", "duras20_ko_lbol"]
    ),
    kind_field!(
        lx_luv,
        LogLinearRelation,
        LX_LUV_ENTRIES,
        ["lusso16_odr_g19", "lusso16_odr_g16"]
    ),
    kind_field!(
        alpha_ox_luv,
        LogLinearRelation,
        ALPHA_OX_LUV_ENTRIES,
        ["just07_alphaox_luv"]
    ),
    kind_field!(
        xray_mir,
        LogLinearRelation,
        XRAY_MIR_ENTRIES,
        ["asmus15_x_from_mir"]
    ),
    kind_field!(
        cavity_power_radio,
        LogLinearRelation,
        CAVITY_POWER_RADIO_ENTRIES,
        ["cavagnolo10_14", "cavagnolo10_200_400"]
    ),
    kind_field!(
        fundamental_plane_radio,
        LogPlaneRelation,
        FUNDAMENTAL_PLANE_RADIO_ENTRIES,
        ["merloni03_fundamental_plane"]
    ),
    kind_field!(
        fundamental_plane_mass,
        LogPlaneRelation,
        FUNDAMENTAL_PLANE_MASS_ENTRIES,
        ["gultekin19_mass_predictor"]
    ),
    kind_field!(
        power_law_correction,
        PowerLawCorrection,
        POWER_LAW_CORRECTION_ENTRIES,
        [
            "netzer19_5100",
            "netzer19_1400",
            "netzer19_xray",
            "netzer19_hbeta"
        ]
    ),
    kind_field!(
        xray_correction_from_bol,
        LogPowerCorrection,
        XRAY_CORRECTION_FROM_BOL_ENTRIES,
        [
            "duras20_kx_lbol_general",
            "duras20_kx_lbol_type1",
            "duras20_kx_lbol_type2"
        ]
    ),
    kind_field!(
        xray_correction_from_x,
        LogPowerCorrection,
        XRAY_CORRECTION_FROM_X_ENTRIES,
        ["duras20_kx_lx_general"]
    ),
    kind_field!(
        virial_hbeta,
        VirialCalibration,
        VIRIAL_HBETA_ENTRIES,
        [
            "vp06_hbeta_fwhm_l5100",
            "vp06_hbeta_fwhm_lhbeta",
            "shen24_se_hbeta"
        ]
    ),
    kind_field!(
        virial_mgii,
        VirialCalibration,
        VIRIAL_MGII_ENTRIES,
        ["vo09_mgii_fwhm_l3000", "shen11_mgii", "shen24_se_mgii"]
    ),
    kind_field!(
        virial_civ,
        VirialCalibration,
        VIRIAL_CIV_ENTRIES,
        [
            "vp06_civ_fwhm_l1350",
            "vp06_civ_sigma_l1350",
            "shen24_se_civ"
        ]
    ),
    kind_field!(
        virial_halpha,
        VirialCalibration,
        VIRIAL_HALPHA_ENTRIES,
        [
            "woo15_halpha_fwhm",
            "woo15_halpha_sigma",
            "shen11_eq10_halpha"
        ]
    ),
    kind_field!(
        radius_luminosity_hbeta,
        RadiusLuminosity,
        RADIUS_LUMINOSITY_HBETA_ENTRIES,
        ["bentz13_rl_all", "bentz13_rl_clean", "shen24_rl_hbeta"]
    ),
    kind_field!(
        nii_star_forming_limit,
        DemarcationHyperbola,
        NII_STAR_FORMING_LIMIT_ENTRIES,
        ["ka03_sf_nii", "k01_maxsb_nii"]
    ),
    kind_field!(
        nii_maximum_starburst,
        DemarcationHyperbola,
        NII_MAXIMUM_STARBURST_ENTRIES,
        ["ka03_sf_nii", "k01_maxsb_nii"]
    ),
    kind_field!(
        nii_seyfert_liner,
        DemarcationLine,
        NII_SEYFERT_LINER_ENTRIES,
        ["schawinski07_nii"]
    ),
    kind_field!(
        sii_maximum_starburst,
        DemarcationHyperbola,
        SII_MAXIMUM_STARBURST_ENTRIES,
        ["k01_maxsb_sii"]
    ),
    kind_field!(
        sii_seyfert_liner,
        DemarcationLine,
        SII_SEYFERT_LINER_ENTRIES,
        ["ke06_seyfert_liner_sii"]
    ),
    kind_field!(
        oi_maximum_starburst,
        DemarcationHyperbola,
        OI_MAXIMUM_STARBURST_ENTRIES,
        ["k01_maxsb_oi"]
    ),
    kind_field!(
        oi_seyfert_liner,
        DemarcationLine,
        OI_SEYFERT_LINER_ENTRIES,
        ["ke06_seyfert_liner_oi"]
    ),
    kind_field!(
        density_sii,
        DoubletDensity,
        DENSITY_SII_ENTRIES,
        ["sanders16_sii"]
    ),
    kind_field!(
        density_oii,
        DoubletDensity,
        DENSITY_OII_ENTRIES,
        ["sanders16_oii"]
    ),
    kind_field!(
        temperature_oiii,
        OiiiTemperature,
        TEMPERATURE_OIII_ENTRIES,
        ["proxauf14_oiii_temperature"]
    ),
    kind_field!(
        gas_mass_hbeta,
        LineGasMass,
        GAS_MASS_HBETA_ENTRIES,
        [
            "carniani15_mass_hbeta",
            "fiore17_mass_hbeta",
            "nesvadba17_mass_hbeta"
        ]
    ),
    kind_field!(
        gas_mass_halpha,
        LineGasMass,
        GAS_MASS_HALPHA_ENTRIES,
        ["nesvadba17_mass_halpha"]
    ),
    kind_field!(
        gas_mass_oiii,
        LineGasMass,
        GAS_MASS_OIII_ENTRIES,
        [
            "carniani15_mass_oiii",
            "fiore17_mass_oiii",
            "canodiaz12_mass_oiii"
        ]
    ),
    kind_field!(
        bolometric_lf,
        BolometricLf,
        BOLOMETRIC_LF_ENTRIES,
        ["hopkins2007_full_fit_parameters"]
    ),
    kind_field!(xray_lf, LddeLf, XRAY_LF_ENTRIES, ["ueda2014_parameters"]),
    kind_field!(
        irac_wedge,
        IracWedge,
        IRAC_WEDGE_ENTRIES,
        ["donley2012_irac_wedge"]
    ),
    SetField {
        name: "thin_disc_rate",
        entries: &THIN_DISC_RATE_ENTRIES,
        select: |s, key| match ThinDiscRate::by_key(key) {
            Some(c) if c.key == ThinDiscRate::DAVISLAOR11_MDOT.key => {
                s.thin_disc_rate = c;
                true
            }
            _ => false,
        },
        selected: |s| s.thin_disc_rate.key,
        named: |key| key == ThinDiscRate::DAVISLAOR11_MDOT.key,
    },
    SetField {
        name: "thin_disc_dimensionless_rate",
        entries: &THIN_DISC_DIMENSIONLESS_RATE_ENTRIES,
        select: |s, key| match ThinDiscRate::by_key(key) {
            Some(c) if c.key == ThinDiscRate::DU16_DIMENSIONLESS_MDOT.key => {
                s.thin_disc_dimensionless_rate = c;
                true
            }
            _ => false,
        },
        selected: |s| s.thin_disc_dimensionless_rate.key,
        named: |key| key == ThinDiscRate::DU16_DIMENSIONLESS_MDOT.key,
    },
    SetField {
        name: "constants",
        entries: &CONSTANT_ENTRIES,
        select: |s, key| match Constants::by_key(key) {
            Some(c) => {
                s.constants = c;
                true
            }
            None => false,
        },
        selected: |s| s.constants.key,
        named: |key| Constants::by_key(key).is_some(),
    },
];

/// The description of one field of `Settings` (a line of `spec/settings.tsv`).
///
/// ```
/// use ricemath_agn::settings::Settings;
/// assert!(Settings::info().iter().any(|i| i.key == "electron_mean_molecular_weight"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingInfo {
    /// The key (the field name).
    pub key: &'static str,
    /// The unit, or `-`.
    pub unit: &'static str,
    /// The citation of the default.
    pub citation: &'static str,
    /// The locator in the citation, or `-`.
    pub locator: &'static str,
    /// True when the default is exact.
    pub exact: bool,
    /// A short description.
    pub text: &'static str,
}

static INFO: [SettingInfo; 49] = [
    SettingInfo {
        key: "continuum_corrections",
        unit: "-",
        citation: "shen11_bc_dr7",
        locator: "Section 4",
        exact: false,
        text: "The calibration set of the continuum bolometric corrections at 5100, 3000 and 1350 Angstrom. A choice of the library.",
    },
    SettingInfo {
        key: "constant_correction",
        unit: "-",
        citation: "duras20_ko_lbol",
        locator: "Table 2",
        exact: false,
        text: "The default calibration set of the constant bolometric correction. A choice of the library.",
    },
    SettingInfo {
        key: "lx_luv",
        unit: "-",
        citation: "lusso16_odr_g19",
        locator: "Table 4",
        exact: false,
        text: "The calibration set of the relation of the 2 keV luminosity with the 2500 Angstrom luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "alpha_ox_luv",
        unit: "-",
        citation: "just07_alphaox_luv",
        locator: "Eq. 3",
        exact: false,
        text: "The calibration set of the relation of alpha_ox with the 2500 Angstrom luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "power_law_correction",
        unit: "-",
        citation: "netzer19_5100",
        locator: "Eq. 3, Table 1",
        exact: false,
        text: "The calibration set of the power-law bolometric correction. A choice of the library.",
    },
    SettingInfo {
        key: "xray_correction_from_bol",
        unit: "-",
        citation: "duras20_kx_lbol_general",
        locator: "Table 1, Eq. 2",
        exact: false,
        text: "The calibration set of the 2-10 keV correction K(L) as a function of the bolometric luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "xray_correction_from_x",
        unit: "-",
        citation: "duras20_kx_lx_general",
        locator: "Table 1, Eq. 3",
        exact: false,
        text: "The calibration set of the 2-10 keV correction K(L) as a function of the 2-10 keV luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "electron_mean_molecular_weight",
        unit: "-",
        citation: "eddington_pure_h",
        locator: "Section 2.2, Eq. 44",
        exact: true,
        text: "Mean molecular weight per electron: 1 for pure ionized hydrogen; 2/(1+X) for hydrogen mass fraction X.",
    },
    SettingInfo {
        key: "radiative_efficiency",
        unit: "-",
        citation: "yutremaine02_salpeter",
        locator: "Fig. caption",
        exact: true,
        text: "Radiative efficiency eta of accretion: L = eta Mdot c^2. A choice.",
    },
    SettingInfo {
        key: "eddington_rate_efficiency",
        unit: "-",
        citation: "eddington_kappa",
        locator: "Section 1, footnote 1",
        exact: true,
        text: "Efficiency in the definition of the Eddington accretion rate: Mdot_Edd = L_Edd/(efficiency c^2). A choice.",
    },
    SettingInfo {
        key: "thin_disc_rate",
        unit: "-",
        citation: "davislaor11_mdot",
        locator: "Eq. 7",
        exact: false,
        text: "The calibration set of the thin-disc accretion rate from the optical luminosity. A choice.",
    },
    SettingInfo {
        key: "thin_disc_dimensionless_rate",
        unit: "-",
        citation: "du16_dimensionless_mdot",
        locator: "Eq. 3",
        exact: false,
        text: "The calibration set of the dimensionless thin-disc accretion rate from the 5100 A luminosity. A choice.",
    },
    SettingInfo {
        key: "constants",
        unit: "-",
        citation: "spec/constants.tsv",
        locator: "-",
        exact: false,
        text: "The physical and astronomical constants. Each constant is finite and above 0.",
    },
    SettingInfo {
        key: "log_virial_factor_line_dispersion",
        unit: "-",
        citation: "woo15_f_fwhm_sigma",
        locator: "Section 3.2 and Appendix",
        exact: false,
        text: "log10 of the virial factor f in M = f VP when the width is the line dispersion (sd 0.12 dex).",
    },
    SettingInfo {
        key: "log_virial_factor_fwhm",
        unit: "-",
        citation: "woo15_f_fwhm_sigma",
        locator: "Section 3.2 and Appendix",
        exact: false,
        text: "log10 of the virial factor f in M = f VP when the width is the FWHM (sd 0.12 dex).",
    },
    SettingInfo {
        key: "virial_hbeta",
        unit: "-",
        citation: "vp06_hbeta_fwhm_l5100",
        locator: "Eq. 5",
        exact: false,
        text: "The calibration set of the single-epoch mass from H-beta. A choice of the library.",
    },
    SettingInfo {
        key: "virial_mgii",
        unit: "-",
        citation: "vo09_mgii_fwhm_l3000",
        locator: "Eq. 1",
        exact: false,
        text: "The calibration set of the single-epoch mass from Mg II. A choice of the library.",
    },
    SettingInfo {
        key: "virial_civ",
        unit: "-",
        citation: "vp06_civ_fwhm_l1350",
        locator: "Eq. 7",
        exact: false,
        text: "The calibration set of the single-epoch mass from C IV. A choice of the library.",
    },
    SettingInfo {
        key: "virial_halpha",
        unit: "-",
        citation: "woo15_halpha_fwhm",
        locator: "Eq. 5",
        exact: false,
        text: "The calibration set of the single-epoch mass from H-alpha. A choice of the library.",
    },
    SettingInfo {
        key: "xray_mir",
        unit: "-",
        citation: "asmus15_x_from_mir",
        locator: "Eq. 2",
        exact: false,
        text: "The calibration set of the 2-10 keV luminosity from the nuclear 12 micrometre luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "cavity_power_radio",
        unit: "-",
        citation: "cavagnolo10_14",
        locator: "Eq. 1",
        exact: false,
        text: "The calibration set of the cavity power from the radio luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "fundamental_plane_radio",
        unit: "-",
        citation: "merloni03_fundamental_plane",
        locator: "Eq. 5",
        exact: false,
        text: "The calibration set of the radio core luminosity from the X-ray luminosity and the mass. A choice of the library.",
    },
    SettingInfo {
        key: "fundamental_plane_mass",
        unit: "-",
        citation: "gultekin19_mass_predictor",
        locator: "Eq. 8",
        exact: false,
        text: "The calibration set of the mass from the radio core and X-ray luminosities. A choice of the library.",
    },
    SettingInfo {
        key: "radio_loudness_frequency_ghz",
        unit: "GHz",
        citation: "jiang07_radio_loudness",
        locator: "Section 2",
        exact: true,
        text: "The rest-frame radio frequency in the definition of the radio loudness (6 cm is 5 GHz). A definition.",
    },
    SettingInfo {
        key: "radius_luminosity_hbeta",
        unit: "-",
        citation: "bentz13_rl_all",
        locator: "Table 14, row All",
        exact: false,
        text: "The calibration set of the H-beta radius from the 5100 A luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "scaling_velocity_dispersion",
        unit: "-",
        citation: "kh13_msigma",
        locator: "Section 6.6, Eq. 3 (log form)",
        exact: false,
        text: "The calibration set of the black hole mass from the velocity dispersion of the host galaxy. A choice of the library.",
    },
    SettingInfo {
        key: "scaling_bulge_mass",
        unit: "-",
        citation: "kh13_mbulge",
        locator: "Section 6.6.1, Eq. 10",
        exact: false,
        text: "The calibration set of the black hole mass from the bulge mass of the host galaxy. A choice of the library.",
    },
    SettingInfo {
        key: "scaling_bulge_luminosity_k",
        unit: "-",
        citation: "kh13_mlk",
        locator: "Section 6.6, Eq. 6",
        exact: false,
        text: "The calibration set of the black hole mass from the K-band bulge luminosity of the host galaxy. A choice of the library.",
    },
    SettingInfo {
        key: "scaling_bulge_luminosity_v",
        unit: "-",
        citation: "mm13_ml_early",
        locator: "Table 2, M-L_V early-type",
        exact: false,
        text: "The calibration set of the black hole mass from the V-band bulge luminosity of the host galaxy. A choice of the library.",
    },
    SettingInfo {
        key: "scaling_stellar_mass",
        unit: "-",
        citation: "rv15_mbh_mstar_agn",
        locator: "Eqs. 4 and 5",
        exact: false,
        text: "The calibration set of the black hole mass from the total stellar mass of the host galaxy. A choice of the library.",
    },
    SettingInfo {
        key: "nii_star_forming_limit",
        unit: "-",
        citation: "ka03_sf_nii",
        locator: "Eq. 1",
        exact: false,
        text: "The curve between the star-forming and the other galaxies on the [N II] diagram. A choice of the library.",
    },
    SettingInfo {
        key: "nii_maximum_starburst",
        unit: "-",
        citation: "k01_maxsb_nii",
        locator: "Eq. 5",
        exact: false,
        text: "The maximum starburst curve on the [N II] diagram. A choice of the library.",
    },
    SettingInfo {
        key: "nii_seyfert_liner",
        unit: "-",
        citation: "schawinski07_nii",
        locator: "Eq. 1",
        exact: false,
        text: "The line between the Seyfert and the LINER galaxies on the [N II] diagram. A choice of the library.",
    },
    SettingInfo {
        key: "sii_maximum_starburst",
        unit: "-",
        citation: "k01_maxsb_sii",
        locator: "Eq. 6",
        exact: false,
        text: "The maximum starburst curve on the [S II] diagram. A choice of the library.",
    },
    SettingInfo {
        key: "sii_seyfert_liner",
        unit: "-",
        citation: "ke06_seyfert_liner_sii",
        locator: "Eq. 10",
        exact: false,
        text: "The line between the Seyfert and the LINER galaxies on the [S II] diagram. A choice of the library.",
    },
    SettingInfo {
        key: "oi_maximum_starburst",
        unit: "-",
        citation: "k01_maxsb_oi",
        locator: "Eq. 7",
        exact: false,
        text: "The maximum starburst curve on the [O I] diagram. A choice of the library.",
    },
    SettingInfo {
        key: "oi_seyfert_liner",
        unit: "-",
        citation: "ke06_seyfert_liner_oi",
        locator: "Eq. 11",
        exact: false,
        text: "The line between the Seyfert and the LINER galaxies on the [O I] diagram. A choice of the library.",
    },
    SettingInfo {
        key: "density_sii",
        unit: "-",
        citation: "sanders16_sii",
        locator: "Eq. 6, Table 1",
        exact: false,
        text: "The calibration set of the electron density from the [S II] 6716/6731 ratio. A choice of the library.",
    },
    SettingInfo {
        key: "density_oii",
        unit: "-",
        citation: "sanders16_oii",
        locator: "Eq. 6, Table 1",
        exact: false,
        text: "The calibration set of the electron density from the [O II] 3729/3726 ratio. A choice of the library.",
    },
    SettingInfo {
        key: "temperature_oiii",
        unit: "-",
        citation: "proxauf14_oiii_temperature",
        locator: "Eq. 1",
        exact: false,
        text: "The calibration set of the electron temperature from the [O III] (4959+5007)/4363 ratio. A choice of the library.",
    },
    SettingInfo {
        key: "outflow_geometry_factor",
        unit: "-",
        citation: "fiore17_rate",
        locator: "Eq. B.1, B.2",
        exact: true,
        text: "The factor B of the outflow rate B M v / R: 3 for a filled sphere or cone of constant density (the local rate), 1 for the mass divided by the flow time (carniani15_rate_thin). A choice of the library.",
    },
    SettingInfo {
        key: "outflow_velocity_sigma_factor",
        unit: "-",
        citation: "fiore17_vmax",
        locator: "Appendix B",
        exact: true,
        text: "The number of sigma of the broad component that is added to its velocity shift in the maximum outflow velocity. A choice of the library.",
    },
    SettingInfo {
        key: "density_condensation_factor",
        unit: "-",
        citation: "carniani15_mass_oiii",
        locator: "Eq. 5",
        exact: true,
        text: "The factor C = <n>^2 / <n^2> of the ionised gas masses. The value 1 is a uniform density, by the definition.",
    },
    SettingInfo {
        key: "gas_mass_hbeta",
        unit: "-",
        citation: "carniani15_mass_hbeta",
        locator: "Eq. 7",
        exact: false,
        text: "The calibration set of the ionised gas mass from the H-beta luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "gas_mass_halpha",
        unit: "-",
        citation: "nesvadba17_mass_halpha",
        locator: "Eq. 1",
        exact: false,
        text: "The calibration set of the ionised gas mass from the H-alpha luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "gas_mass_oiii",
        unit: "-",
        citation: "carniani15_mass_oiii",
        locator: "Eq. 5",
        exact: false,
        text: "The calibration set of the ionised gas mass from the [O III] 5007 luminosity. A choice of the library.",
    },
    SettingInfo {
        key: "bolometric_lf",
        unit: "-",
        citation: "hopkins2007_full_fit_parameters",
        locator: "Table 3, Sections 4, 5",
        exact: false,
        text: "The calibration set of the bolometric quasar luminosity function. A choice of the library.",
    },
    SettingInfo {
        key: "xray_lf",
        unit: "-",
        citation: "ueda2014_parameters",
        locator: "Table 4, Eq. 14-19",
        exact: false,
        text: "The calibration set of the 2-10 keV X-ray luminosity function. A choice of the library.",
    },
    SettingInfo {
        key: "irac_wedge",
        unit: "-",
        citation: "donley2012_irac_wedge",
        locator: "Eq. 1, 2",
        exact: false,
        text: "The calibration set of the IRAC AGN selection wedge. A choice of the library.",
    },
];

/// The kind of set for a thin-disc relation `y = coefficient (x / reference_luminosity / cos i)^luminosity_exponent
/// (M / reference_mass)^mass_exponent`. The sets are in `spec/calibrations/shipped.tsv`.
///
/// ```
/// use ricemath_agn::settings::ThinDiscRate;
/// assert_eq!(ThinDiscRate::DAVISLAOR11_MDOT.key, "davislaor11_mdot");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThinDiscRate {
    /// The key of the named set.
    pub key: &'static str,
    /// The citation of the set.
    pub citation: &'static str,
    /// The coefficient (the unit of the result when the other factors are 1).
    pub coefficient: Measured<f64>,
    /// The exponent of the luminosity (and of 1/cos i).
    pub luminosity_exponent: Measured<f64>,
    /// The exponent of the mass.
    pub mass_exponent: Measured<f64>,
    /// The reference luminosity in erg/s.
    pub reference_luminosity: Measured<f64>,
    /// The reference mass in solar masses.
    pub reference_mass: Measured<f64>,
    /// The intrinsic scatter in dex (0: the source gives none).
    pub scatter: f64,
}

impl ThinDiscRate {
    /// The named set `davislaor11_mdot`: Davis & Laor 2011, arXiv:1012.3213, Eq. 7.
    /// `Mdot = 2.6 Msun/yr (L_opt,45 / cos i)^(3/2) M_8^-1`; `L_opt` is `nu L_nu` at 4861 A.
    pub const DAVISLAOR11_MDOT: Self = Self {
        key: "davislaor11_mdot",
        citation: "Davis & Laor 2011, arXiv:1012.3213 Eq. 7; read: direct",
        coefficient: Measured::<f64>::constant(2.6, 0.0),
        luminosity_exponent: Measured::<f64>::constant(ratio(3, 2), 0.0),
        mass_exponent: Measured::<f64>::constant(ratio(-1, 1), 0.0),
        reference_luminosity: Measured::<f64>::constant(1.0e45, 0.0),
        reference_mass: Measured::<f64>::constant(1.0e8, 0.0),
        scatter: 0.0,
    };

    /// The named set `du16_dimensionless_mdot`: Du et al. 2016, arXiv:1604.06218, Eq. 3.
    /// `Mdot c^2 / L_Edd = 20.1 (l44 / cos i)^(3/2) m7^-2`; `l44 = L5100 / 1e44 erg/s`, `m7 = M / 1e7 Msun`.
    /// The paper series uses `cos i = 0.75` (a mean inclination for a type 1 AGN); this set has no default for it.
    pub const DU16_DIMENSIONLESS_MDOT: Self = Self {
        key: "du16_dimensionless_mdot",
        citation: "Du et al. 2016, arXiv:1604.06218 Eq. 3; read: direct",
        coefficient: Measured::<f64>::constant(20.1, 0.0),
        luminosity_exponent: Measured::<f64>::constant(ratio(3, 2), 0.0),
        mass_exponent: Measured::<f64>::constant(ratio(-2, 1), 0.0),
        reference_luminosity: Measured::<f64>::constant(1.0e44, 0.0),
        reference_mass: Measured::<f64>::constant(1.0e7, 0.0),
        scatter: 0.0,
    };

    /// The keys of the named sets of this kind.
    pub const KEYS: &'static [&'static str] = &["davislaor11_mdot", "du16_dimensionless_mdot"];

    /// The named set with this key.
    ///
    /// ```
    /// use ricemath_agn::settings::ThinDiscRate;
    /// assert!(ThinDiscRate::by_key("davislaor11_mdot").is_some());
    /// assert!(ThinDiscRate::by_key("x").is_none());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#ThinDiscRate::by_key`.
    /// - No published source: definition.
    #[must_use]
    pub fn by_key(key: &str) -> Option<Self> {
        if key == Self::DAVISLAOR11_MDOT.key {
            Some(Self::DAVISLAOR11_MDOT)
        } else if key == Self::DU16_DIMENSIONLESS_MDOT.key {
            Some(Self::DU16_DIMENSIONLESS_MDOT)
        } else {
            None
        }
    }
}

/// The settings of the library: cited constants that the user can change.
///
/// ```
/// use ricemath_agn::settings::Settings;
/// let mut s = Settings::DEFAULT;
/// s.constants.speed_of_light = ricemath_agn::uncertain::Measured::exact(3.0e8);
/// assert_ne!(s, Settings::DEFAULT);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Mean molecular weight per electron (1: pure ionized hydrogen).
    pub electron_mean_molecular_weight: Measured<f64>,
    /// Radiative efficiency eta of accretion.
    pub radiative_efficiency: Measured<f64>,
    /// Efficiency in the definition of the Eddington accretion rate.
    pub eddington_rate_efficiency: Measured<f64>,
    /// The default set for `accretion_rate_thin_disc_msun_yr` (a choice).
    pub thin_disc_rate: ThinDiscRate,
    /// The default set for `dimensionless_accretion_rate_thin_disc` (a choice).
    pub thin_disc_dimensionless_rate: ThinDiscRate,
    /// The constants of physics and astronomy.
    pub constants: Constants,
    /// log10 of the virial factor f for a line dispersion.
    pub log_virial_factor_line_dispersion: Measured<f64>,
    /// log10 of the virial factor f for a FWHM.
    pub log_virial_factor_fwhm: Measured<f64>,
    /// The default set for the single-epoch mass from H-beta (a choice).
    pub virial_hbeta: VirialCalibration,
    /// The default set for the single-epoch mass from Mg II (a choice).
    pub virial_mgii: VirialCalibration,
    /// The default set for the single-epoch mass from C IV (a choice).
    pub virial_civ: VirialCalibration,
    /// The default set for the single-epoch mass from H-alpha (a choice).
    pub virial_halpha: VirialCalibration,
    /// The default set for the H-beta radius from the 5100 A luminosity (a choice).
    pub radius_luminosity_hbeta: RadiusLuminosity,
    /// The default set of `nii_star_forming_limit` (a choice).
    pub nii_star_forming_limit: DemarcationHyperbola,
    /// The default set of `nii_maximum_starburst` (a choice).
    pub nii_maximum_starburst: DemarcationHyperbola,
    /// The default set of `nii_seyfert_liner` (a choice).
    pub nii_seyfert_liner: DemarcationLine,
    /// The default set of `sii_maximum_starburst` (a choice).
    pub sii_maximum_starburst: DemarcationHyperbola,
    /// The default set of `sii_seyfert_liner` (a choice).
    pub sii_seyfert_liner: DemarcationLine,
    /// The default set of `oi_maximum_starburst` (a choice).
    pub oi_maximum_starburst: DemarcationHyperbola,
    /// The default set of `oi_seyfert_liner` (a choice).
    pub oi_seyfert_liner: DemarcationLine,
    /// The default set of `density_sii` (a choice).
    pub density_sii: DoubletDensity,
    /// The default set of `density_oii` (a choice).
    pub density_oii: DoubletDensity,
    /// The default set of `temperature_oiii` (a choice).
    pub temperature_oiii: OiiiTemperature,
    /// The default set of `gas_mass_hbeta` (a choice).
    pub gas_mass_hbeta: LineGasMass,
    /// The default set of `gas_mass_halpha` (a choice).
    pub gas_mass_halpha: LineGasMass,
    /// The default set of `gas_mass_oiii` (a choice).
    pub gas_mass_oiii: LineGasMass,
    /// The default set of `bolometric_lf` (a choice).
    pub bolometric_lf: BolometricLf,
    /// The default set of `xray_lf` (a choice).
    pub xray_lf: LddeLf,
    /// The default set of `irac_wedge` (a choice).
    pub irac_wedge: IracWedge,
    /// The default set of the power-law bolometric correction (a choice).
    pub power_law_correction: PowerLawCorrection,
    /// The default set of the X-ray correction from the bolometric luminosity (a choice).
    pub xray_correction_from_bol: LogPowerCorrection,
    /// The default set of the X-ray correction from the 2-10 keV luminosity (a choice).
    pub xray_correction_from_x: LogPowerCorrection,
    /// The default set of the continuum bolometric corrections (a choice).
    pub continuum_corrections: ContinuumCorrections,
    /// The default set of the constant bolometric correction (a choice).
    pub constant_correction: ConstantCorrection,
    /// The default set of the relation of `log L_2keV` with `log L_2500` (a choice).
    pub lx_luv: LogLinearRelation,
    /// The default set of the relation of `alpha_ox` with `log L_2500` (a choice).
    pub alpha_ox_luv: LogLinearRelation,
    /// The default set of the 2-10 keV luminosity from the nuclear 12 micrometre luminosity (a choice).
    pub xray_mir: LogLinearRelation,
    /// The default set of the cavity power from the radio luminosity (a choice).
    pub cavity_power_radio: LogLinearRelation,
    /// The default set of the radio core luminosity from the fundamental plane (a choice).
    pub fundamental_plane_radio: LogPlaneRelation,
    /// The default set of the mass from the fundamental plane (a choice).
    pub fundamental_plane_mass: LogPlaneRelation,
    /// The rest-frame radio frequency of the radio loudness in GHz (a definition).
    pub radio_loudness_frequency_ghz: Measured<f64>,
    /// The factor B of the outflow rate B M v / R (a choice).
    pub outflow_geometry_factor: Measured<f64>,
    /// The number of sigma added to the velocity shift in the maximum outflow velocity (a choice).
    pub outflow_velocity_sigma_factor: Measured<f64>,
    /// The condensation factor C = `<n>^2 / <n^2>` of the ionised gas masses.
    pub density_condensation_factor: Measured<f64>,
    /// The default set of the black hole mass from the velocity dispersion of the host galaxy (a choice).
    pub scaling_velocity_dispersion: HostScaling,
    /// The default set of the black hole mass from the bulge mass of the host galaxy (a choice).
    pub scaling_bulge_mass: HostScaling,
    /// The default set of the black hole mass from the K-band bulge luminosity of the host galaxy (a choice).
    pub scaling_bulge_luminosity_k: HostScaling,
    /// The default set of the black hole mass from the V-band bulge luminosity of the host galaxy (a choice).
    pub scaling_bulge_luminosity_v: HostScaling,
    /// The default set of the black hole mass from the total stellar mass of the host galaxy (a choice).
    pub scaling_stellar_mass: HostScaling,
}

impl Default for Settings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

fn cerr(kind: ConfigErrorKind) -> ConfigError {
    ConfigError {
        kind,
        line: 0,
        start: 0,
        end: 0,
    }
}

/// Finds a numeric entry by the key of `Settings::get`: `(entry, is_std_dev)`.
fn lookup(key: &str) -> Option<(&'static Entry, bool)> {
    let (name, sd) = match key.strip_suffix("_sd") {
        Some(n) => (n, true),
        None => (key, false),
    };
    if let Some((field, coef)) = name.split_once('.') {
        let f = SET_FIELDS.iter().find(|f| f.name == field)?;
        return Some((f.entries.iter().find(|e| e.name == coef)?, sd));
    }
    Some((NUMBERS.iter().find(|e| e.name == name)?, sd))
}

impl Settings {
    /// The built-in defaults.
    pub const DEFAULT: Self = Self {
        electron_mean_molecular_weight: Measured::exact(ratio(1, 1)),
        radiative_efficiency: Measured::exact(ratio(1, 10)),
        eddington_rate_efficiency: Measured::exact(ratio(1, 10)),
        thin_disc_rate: ThinDiscRate::DAVISLAOR11_MDOT,
        thin_disc_dimensionless_rate: ThinDiscRate::DU16_DIMENSIONLESS_MDOT,
        constants: Constants::CODATA2022_IAU2015,
        log_virial_factor_line_dispersion: Measured::<f64>::constant(0.65, 0.12),
        log_virial_factor_fwhm: Measured::<f64>::constant(0.05, 0.12),
        virial_hbeta: VirialCalibration::VP06_HBETA_FWHM_L5100,
        virial_mgii: VirialCalibration::VO09_MGII_FWHM_L3000,
        virial_civ: VirialCalibration::VP06_CIV_FWHM_L1350,
        virial_halpha: VirialCalibration::WOO15_HALPHA_FWHM,
        radius_luminosity_hbeta: RadiusLuminosity::BENTZ13_RL_ALL,
        nii_star_forming_limit: DemarcationHyperbola::KA03_SF_NII,
        nii_maximum_starburst: DemarcationHyperbola::K01_MAXSB_NII,
        nii_seyfert_liner: DemarcationLine::SCHAWINSKI07_NII,
        sii_maximum_starburst: DemarcationHyperbola::K01_MAXSB_SII,
        sii_seyfert_liner: DemarcationLine::KE06_SEYFERT_LINER_SII,
        oi_maximum_starburst: DemarcationHyperbola::K01_MAXSB_OI,
        oi_seyfert_liner: DemarcationLine::KE06_SEYFERT_LINER_OI,
        density_sii: DoubletDensity::SANDERS16_SII,
        density_oii: DoubletDensity::SANDERS16_OII,
        temperature_oiii: OiiiTemperature::PROXAUF14_OIII_TEMPERATURE,
        gas_mass_hbeta: LineGasMass::CARNIANI15_MASS_HBETA,
        gas_mass_halpha: LineGasMass::NESVADBA17_MASS_HALPHA,
        gas_mass_oiii: LineGasMass::CARNIANI15_MASS_OIII,
        outflow_geometry_factor: Measured::exact(ratio(3, 1)),
        outflow_velocity_sigma_factor: Measured::exact(ratio(2, 1)),
        density_condensation_factor: Measured::exact(ratio(1, 1)),
        bolometric_lf: BolometricLf::HOPKINS2007_FULL_FIT_PARAMETERS,
        xray_lf: LddeLf::UEDA2014_PARAMETERS,
        irac_wedge: IracWedge::DONLEY2012_IRAC_WEDGE,
        power_law_correction: PowerLawCorrection::NETZER19_5100,
        xray_correction_from_bol: LogPowerCorrection::DURAS20_KX_LBOL_GENERAL,
        xray_correction_from_x: LogPowerCorrection::DURAS20_KX_LX_GENERAL,
        continuum_corrections: ContinuumCorrections::SHEN11_BC_DR7,
        constant_correction: ConstantCorrection::DURAS20_KO_LBOL,
        lx_luv: LogLinearRelation::LUSSO16_ODR_G19,
        alpha_ox_luv: LogLinearRelation::JUST07_ALPHAOX_LUV,
        xray_mir: LogLinearRelation::ASMUS15_X_FROM_MIR,
        cavity_power_radio: LogLinearRelation::CAVAGNOLO10_14,
        fundamental_plane_radio: LogPlaneRelation::MERLONI03_FUNDAMENTAL_PLANE,
        fundamental_plane_mass: LogPlaneRelation::GULTEKIN19_MASS_PREDICTOR,
        radio_loudness_frequency_ghz: Measured::exact(ratio(5, 1)),
        scaling_velocity_dispersion: HostScaling::KH13_MSIGMA,
        scaling_bulge_mass: HostScaling::KH13_MBULGE,
        scaling_bulge_luminosity_k: HostScaling::KH13_MLK,
        scaling_bulge_luminosity_v: HostScaling::MM13_ML_EARLY,
        scaling_stellar_mass: HostScaling::RV15_MBH_MSTAR_AGN,
    };

    /// One entry for each numeric field and each set field, in the order of `spec/settings.tsv`.
    ///
    /// ```
    /// use ricemath_agn::settings::Settings;
    /// assert!(!Settings::info().is_empty());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#Settings::info`.
    /// - No published source: definition.
    #[must_use]
    pub fn info() -> &'static [SettingInfo] {
        &INFO
    }

    /// Reads a value by key (`field`, `field.coefficient`, `constants.name`). The key `name_sd`
    /// gives the standard deviation of `name` as `value`.
    ///
    /// ```
    /// use ricemath_agn::settings::Settings;
    /// let g = Settings::DEFAULT.get("constants.gravitational_constant").unwrap();
    /// assert_eq!(g.value(), 6.6743e-11);
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#Settings::get`.
    /// - No published source: definition.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<Measured<f64>> {
        let (entry, sd) = lookup(key)?;
        let m = (entry.get)(self);
        Some(if sd { Measured::exact(m.std_dev()) } else { m })
    }

    /// Sets a value by key. With a key `name_sd` it sets the standard deviation to `value.value()`.
    /// Nothing changes on error.
    ///
    /// # Errors
    /// `UnknownKey`, `OutOfRange` or `NegativeStdDev` (line 0).
    ///
    /// ```
    /// use ricemath_agn::{settings::Settings, uncertain::Measured};
    /// let mut s = Settings::DEFAULT;
    /// s.set("constants.speed_of_light", Measured::exact(3.0e8)).unwrap();
    /// assert!(s.set("constants.speed_of_light", Measured::exact(-1.0)).is_err());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#Settings::set`.
    /// - No published source: definition.
    pub fn set(&mut self, key: &str, value: Measured<f64>) -> Result<(), ConfigError> {
        let (entry, sd) = lookup(key).ok_or_else(|| cerr(ConfigErrorKind::UnknownKey))?;
        let m = if sd {
            let v = value.value();
            if !(v.is_finite() && v >= 0.0) {
                return Err(cerr(ConfigErrorKind::NegativeStdDev));
            }
            Measured::<f64>::constant((entry.get)(self).value(), v)
        } else {
            if !entry.in_range(value.value()) {
                return Err(cerr(ConfigErrorKind::OutOfRange));
            }
            let s = value.std_dev();
            if !(s.is_finite() && s >= 0.0) {
                return Err(cerr(ConfigErrorKind::NegativeStdDev));
            }
            value
        };
        (entry.set)(self, m);
        Ok(())
    }

    /// Sets a value by key to the fraction `num / den`, with a standard deviation of 0. With a key
    /// `name_sd` it sets the standard deviation. Nothing changes on error.
    ///
    /// # Errors
    /// `BadNumber` for a fraction that `exact::fraction` refuses; then the errors of `set`.
    ///
    /// ```
    /// use ricemath_agn::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_fraction("constants.gravitational_constant", 1, 3).unwrap();
    /// assert_eq!(s.get("constants.gravitational_constant").unwrap().value(), 1.0 / 3.0);
    /// assert!(s.set_fraction("constants.speed_of_light", 1, 0).is_err());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#Settings::set_fraction`.
    /// - No published source: definition.
    pub fn set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError> {
        let v = fraction(num, den).ok_or_else(|| cerr(ConfigErrorKind::BadNumber))?;
        self.set(key, Measured::exact(v))
    }

    /// Selects a named set for a set field.
    ///
    /// # Errors
    /// `UnknownKey` for a key that is not a set field; `UnknownSet` for a set that is not a named
    /// set of that field.
    ///
    /// ```
    /// use ricemath_agn::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_named("constants", "codata2022_iau2015").unwrap();
    /// assert!(s.set_named("constants", "codata1900").is_err());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#Settings::set_named`.
    /// - No published source: definition.
    pub fn set_named(&mut self, key: &str, set_key: &str) -> Result<(), ConfigError> {
        let f = SET_FIELDS
            .iter()
            .find(|f| f.name == key)
            .ok_or_else(|| cerr(ConfigErrorKind::UnknownKey))?;
        if (f.select)(self, set_key) {
            Ok(())
        } else {
            Err(cerr(ConfigErrorKind::UnknownSet))
        }
    }

    /// Checks that each value is finite and in its range.
    ///
    /// # Errors
    /// `OutOfRange` or `NegativeStdDev` (line 0).
    ///
    /// ```
    /// use ricemath_agn::settings::Settings;
    /// assert!(Settings::DEFAULT.validate().is_ok());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/settings.md#Settings::validate`.
    /// - No published source: definition.
    pub fn validate(&self) -> Result<(), ConfigError> {
        let all = NUMBERS
            .iter()
            .chain(SET_FIELDS.iter().flat_map(|f| f.entries.iter()));
        for e in all {
            let m = (e.get)(self);
            if !e.in_range(m.value()) {
                return Err(cerr(ConfigErrorKind::OutOfRange));
            }
            if !(m.std_dev().is_finite() && m.std_dev() >= 0.0) {
                return Err(cerr(ConfigErrorKind::NegativeStdDev));
            }
        }
        Ok(())
    }
}

/// One coefficient of a named set of any kind.
///
/// ```
/// use ricemath_agn::settings::named_set_value;
/// assert!(named_set_value("codata2022_iau2015", "parsec").is_some());
/// ```
///
/// # References
///
/// Method: `docs/methods/settings.md#named_set_value`.
/// - No published source: definition.
#[must_use]
pub fn named_set_value(set_key: &str, coefficient: &str) -> Option<Measured<f64>> {
    if let Some(r) = ThinDiscRate::by_key(set_key) {
        let probe = Settings {
            thin_disc_rate: r,
            thin_disc_dimensionless_rate: r,
            ..Settings::DEFAULT
        };
        let e = THIN_DISC_RATE_ENTRIES
            .iter()
            .find(|e| e.name == coefficient)?;
        return Some((e.get)(&probe));
    }
    if let Some(v) = VirialCalibration::by_key(set_key) {
        return v.coefficient_named(coefficient);
    }
    if let Some(r) = RadiusLuminosity::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = DemarcationHyperbola::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = DemarcationLine::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = DoubletDensity::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = OiiiTemperature::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = LineGasMass::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = BolometricLf::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = LddeLf::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = IracWedge::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = HostScaling::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = ConstantCorrection::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = PowerLawCorrection::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = LogPowerCorrection::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = ContinuumCorrections::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = LogLinearRelation::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    if let Some(r) = LogPlaneRelation::by_key(set_key) {
        return r.coefficient_named(coefficient);
    }
    let c = Constants::by_key(set_key)?;
    let probe = Settings {
        constants: c,
        ..Settings::DEFAULT
    };
    let e = CONSTANT_ENTRIES.iter().find(|e| e.name == coefficient)?;
    Some((e.get)(&probe))
}

#[rustfmt::skip]
#[path = "generated/settings.rs"]
mod forms;
pub use forms::*;
