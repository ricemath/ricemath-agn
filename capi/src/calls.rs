//! The calls of the modules `eddington`, `virial`, `bolometric`, `xray` and `radio`: the plain call and,
//! where Rust has it, the `_with` call that takes the settings block. Each call writes one `double` and
//! returns a status; after an error the output is unchanged. An enum is an `int32_t` with the named
//! constants `RM_AGN_LINE_*`, `RM_AGN_WIDTH_*` and `RM_AGN_BAND_*`. A calibration set goes in by its key
//! (a pointer and a length); a wrong key gives `RM_AGN_CONFIG_UNKNOWN_SET`.
//!
//! The `export!` and `export_with!` lines are read by `tools/gen_capi.py` for the header.
#![expect(
    unused_doc_comments,
    clippy::multiple_unsafe_ops_per_block,
    reason = "numeric code: the form of the formula"
)]

use core::ffi::{c_char, c_void};

use ricemath_agn::bolometric::ContinuumBand;
use ricemath_agn::virial::{BroadLine, LineWidthKind};
use ricemath_agn::{
    ConstantCorrection, LogLinearRelation, PowerLawCorrection, RadiusLuminosity, VirialCalibration,
    bolometric, eddington, radio, virial, xray,
};

use crate::settings::{block, guard, out, text};
use crate::status::{Failure, RM_AGN_CONFIG_UNKNOWN_SET, RM_AGN_OUT_OF_RANGE, failure_of_error};
use crate::types::rm_agn_detail;

/// The line H-alpha.
pub const RM_AGN_LINE_HALPHA: i32 = 0;
/// The line H-beta.
pub const RM_AGN_LINE_HBETA: i32 = 1;
/// The line Mg II.
pub const RM_AGN_LINE_MGII: i32 = 2;
/// The line C IV.
pub const RM_AGN_LINE_CIV: i32 = 3;
/// The line width kind FWHM.
pub const RM_AGN_WIDTH_FWHM: i32 = 0;
/// The line width kind line dispersion.
pub const RM_AGN_WIDTH_LINE_DISPERSION: i32 = 1;
/// The continuum band 5100 Angstrom.
pub const RM_AGN_BAND_5100: i32 = 0;
/// The continuum band 3000 Angstrom.
pub const RM_AGN_BAND_3000: i32 = 1;
/// The continuum band 1350 Angstrom.
pub const RM_AGN_BAND_1350: i32 = 2;

pub(crate) fn line_of(v: i32) -> Result<BroadLine, Failure> {
    match v {
        RM_AGN_LINE_HALPHA => Ok(BroadLine::HAlpha),
        RM_AGN_LINE_HBETA => Ok(BroadLine::HBeta),
        RM_AGN_LINE_MGII => Ok(BroadLine::MgII),
        RM_AGN_LINE_CIV => Ok(BroadLine::CIV),
        _ => Err(Failure::code(RM_AGN_OUT_OF_RANGE)),
    }
}

pub(crate) fn width_of(v: i32) -> Result<LineWidthKind, Failure> {
    match v {
        RM_AGN_WIDTH_FWHM => Ok(LineWidthKind::Fwhm),
        RM_AGN_WIDTH_LINE_DISPERSION => Ok(LineWidthKind::LineDispersion),
        _ => Err(Failure::code(RM_AGN_OUT_OF_RANGE)),
    }
}

pub(crate) fn band_of(v: i32) -> Result<ContinuumBand, Failure> {
    match v {
        RM_AGN_BAND_5100 => Ok(ContinuumBand::Angstrom5100),
        RM_AGN_BAND_3000 => Ok(ContinuumBand::Angstrom3000),
        RM_AGN_BAND_1350 => Ok(ContinuumBand::Angstrom1350),
        _ => Err(Failure::code(RM_AGN_OUT_OF_RANGE)),
    }
}

macro_rules! conv {
    ($a:ident) => {
        $a
    };
    ($a:ident, $c:path) => {
        $c($a)?
    };
}

/// A plain call: the arguments, then the output and the detail.
macro_rules! export {
    ($(#[$m:meta])* $name:ident($($a:ident: $t:ty $(=> $c:path)?),*) => $f:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// `out_value` must be null or point to a writable `double`; `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($a: $t,)*
            out_value: *mut f64,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: the pointers are checked in `out`; the caller promises they are writable.
            unsafe {
                guard(detail, || {
                    let o = out(out_value)?;
                    *o = $f($(conv!($a $(, $c)?)),*).map_err(|e| failure_of_error(&e))?;
                    Ok(())
                })
            }
        }
    };
}

/// A `_with` call: the settings block, the arguments, then the output and the detail.
macro_rules! export_with {
    ($(#[$m:meta])* $name:ident($($a:ident: $t:ty $(=> $c:path)?),*) => $f:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// `settings` must be a block made by `rm_agn_settings_default`; `out_value` must be null or point
        /// to a writable `double`; `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $($a: $t,)*
            out_value: *mut f64,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: the pointers are checked in `block` and `out`; the caller promises they are valid.
            unsafe {
                guard(detail, || {
                    let s = block(settings)?;
                    let o = out(out_value)?;
                    *o = $f(s, $(conv!($a $(, $c)?)),*).map_err(|e| failure_of_error(&e))?;
                    Ok(())
                })
            }
        }
    };
}

pub(crate) use {conv, export, export_with};

// ---- eddington ----

/// The Eddington luminosity in erg/s of a mass in solar masses (default settings).
export!(rm_agn_eddington_luminosity_erg_s(mass_msun: f64) => eddington::eddington_luminosity_erg_s);
/// The Eddington luminosity in erg/s of a mass in solar masses, with the settings block.
export_with!(rm_agn_eddington_luminosity_erg_s_with(mass_msun: f64) => eddington::eddington_luminosity_erg_s_with);
/// The Eddington luminosity in erg/s for a given opacity in cm^2/g.
export!(rm_agn_eddington_luminosity_opacity_erg_s(mass_msun: f64, opacity_cm2_g: f64) => eddington::eddington_luminosity_opacity_erg_s);
/// The Eddington luminosity in erg/s for a given opacity in cm^2/g, with the settings block.
export_with!(rm_agn_eddington_luminosity_opacity_erg_s_with(mass_msun: f64, opacity_cm2_g: f64) => eddington::eddington_luminosity_opacity_erg_s_with);
/// The electron scattering opacity in cm^2/g of a hydrogen mass fraction.
export!(rm_agn_electron_scattering_opacity_cm2_g(hydrogen_mass_fraction: f64) => eddington::electron_scattering_opacity_cm2_g);
/// The electron scattering opacity in cm^2/g of a hydrogen mass fraction, with the settings block.
export_with!(rm_agn_electron_scattering_opacity_cm2_g_with(hydrogen_mass_fraction: f64) => eddington::electron_scattering_opacity_cm2_g_with);
/// The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.
export!(rm_agn_eddington_ratio(luminosity_bol_erg_s: f64, mass_msun: f64) => eddington::eddington_ratio);
/// The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses, with the settings block.
export_with!(rm_agn_eddington_ratio_with(luminosity_bol_erg_s: f64, mass_msun: f64) => eddington::eddington_ratio_with);
/// The accretion rate in Msun/yr of a bolometric luminosity in erg/s.
export!(rm_agn_accretion_rate_msun_yr(luminosity_bol_erg_s: f64) => eddington::accretion_rate_msun_yr);
/// The accretion rate in Msun/yr of a bolometric luminosity in erg/s, with the settings block.
export_with!(rm_agn_accretion_rate_msun_yr_with(luminosity_bol_erg_s: f64) => eddington::accretion_rate_msun_yr_with);
/// The Eddington accretion rate in Msun/yr of a mass in solar masses.
export!(rm_agn_eddington_accretion_rate_msun_yr(mass_msun: f64) => eddington::eddington_accretion_rate_msun_yr);
/// The Eddington accretion rate in Msun/yr of a mass in solar masses, with the settings block.
export_with!(rm_agn_eddington_accretion_rate_msun_yr_with(mass_msun: f64) => eddington::eddington_accretion_rate_msun_yr_with);
/// The Salpeter time in years of an Eddington ratio.
export!(rm_agn_salpeter_time_yr(eddington_ratio: f64) => eddington::salpeter_time_yr);
/// The Salpeter time in years of an Eddington ratio, with the settings block.
export_with!(rm_agn_salpeter_time_yr_with(eddington_ratio: f64) => eddington::salpeter_time_yr_with);
/// The mass in solar masses after growth at a constant Eddington ratio for a time in years.
export!(rm_agn_mass_after_growth_msun(mass_msun: f64, eddington_ratio: f64, time_yr: f64) => eddington::mass_after_growth_msun);
/// The mass in solar masses after growth at a constant Eddington ratio, with the settings block.
export_with!(rm_agn_mass_after_growth_msun_with(mass_msun: f64, eddington_ratio: f64, time_yr: f64) => eddington::mass_after_growth_msun_with);
/// The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination.
export!(rm_agn_accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s: f64, mass_msun: f64, cos_inclination: f64) => eddington::accretion_rate_thin_disc_msun_yr);
/// The thin disc accretion rate in Msun/yr, with the settings block.
export_with!(rm_agn_accretion_rate_thin_disc_msun_yr_with(luminosity_opt_erg_s: f64, mass_msun: f64, cos_inclination: f64) => eddington::accretion_rate_thin_disc_msun_yr_with);
/// The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s.
export!(rm_agn_dimensionless_accretion_rate_thin_disc(luminosity_5100_erg_s: f64, mass_msun: f64, cos_inclination: f64) => eddington::dimensionless_accretion_rate_thin_disc);
/// The dimensionless thin disc accretion rate, with the settings block.
export_with!(rm_agn_dimensionless_accretion_rate_thin_disc_with(luminosity_5100_erg_s: f64, mass_msun: f64, cos_inclination: f64) => eddington::dimensionless_accretion_rate_thin_disc_with);

// ---- virial ----

/// The rest frame lag in days of an observed lag in days at a redshift.
export!(rm_agn_rest_frame_lag_days(lag_observed_days: f64, redshift: f64) => virial::rest_frame_lag_days);
/// The virial product in solar masses of a lag in days and a line width in km/s.
export!(rm_agn_virial_product_msun(lag_days: f64, line_width_km_s: f64) => virial::virial_product_msun);
/// The virial product in solar masses, with the settings block.
export_with!(rm_agn_virial_product_msun_with(lag_days: f64, line_width_km_s: f64) => virial::virial_product_msun_with);
/// The log mass in solar masses from a lag; `width_kind` is `RM_AGN_WIDTH_*`.
export!(rm_agn_reverberation_log_mass_msun(width_kind: i32 => width_of, lag_days: f64, line_width_km_s: f64) => virial::reverberation_log_mass_msun);
/// The log mass in solar masses from a lag, with the settings block; `width_kind` is `RM_AGN_WIDTH_*`.
export_with!(rm_agn_reverberation_log_mass_msun_with(width_kind: i32 => width_of, lag_days: f64, line_width_km_s: f64) => virial::reverberation_log_mass_msun_with);
/// The single epoch log mass in solar masses of a line (`RM_AGN_LINE_*`), a width in km/s and a luminosity in erg/s.
export!(rm_agn_single_epoch_log_mass_msun(line: i32 => line_of, line_width_km_s: f64, luminosity_erg_s: f64) => virial::single_epoch_log_mass_msun);
/// The single epoch log mass in solar masses, with the settings block.
export_with!(rm_agn_single_epoch_log_mass_msun_with(line: i32 => line_of, line_width_km_s: f64, luminosity_erg_s: f64) => virial::single_epoch_log_mass_msun_with);
/// The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s.
export!(rm_agn_hbeta_log_radius_light_days(luminosity_5100_erg_s: f64) => virial::hbeta_log_radius_light_days);
/// The log radius in light days of the H-beta region, with the settings block.
export_with!(rm_agn_hbeta_log_radius_light_days_with(luminosity_5100_erg_s: f64) => virial::hbeta_log_radius_light_days_with);

// ---- bolometric ----

/// The X-ray bolometric correction of a bolometric luminosity in erg/s.
export!(rm_agn_xray_bolometric_correction(luminosity_bol_erg_s: f64) => bolometric::xray_bolometric_correction);
/// The X-ray bolometric correction, with the settings block.
export_with!(rm_agn_xray_bolometric_correction_with(luminosity_bol_erg_s: f64) => bolometric::xray_bolometric_correction_with);
/// The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s.
export!(rm_agn_bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s: f64) => bolometric::bolometric_luminosity_xray_erg_s);
/// The bolometric luminosity in erg/s from the 2-10 keV luminosity, with the settings block.
export_with!(rm_agn_bolometric_luminosity_xray_erg_s_with(luminosity_2_10_kev_erg_s: f64) => bolometric::bolometric_luminosity_xray_erg_s_with);
/// The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz.
export!(rm_agn_alpha_ox(luminosity_2500_erg_s_hz: f64, luminosity_2_kev_erg_s_hz: f64) => bolometric::alpha_ox);
/// The optical to X-ray spectral index, with the settings block.
export_with!(rm_agn_alpha_ox_with(luminosity_2500_erg_s_hz: f64, luminosity_2_kev_erg_s_hz: f64) => bolometric::alpha_ox_with);
/// The bolometric luminosity in erg/s from `lambda L_lambda` of a band (`RM_AGN_BAND_*`).
export!(rm_agn_bolometric_luminosity_continuum_erg_s(band: i32 => band_of, luminosity_erg_s: f64) => bolometric::bolometric_luminosity_continuum_erg_s);
/// The bolometric luminosity in erg/s from `lambda L_lambda` of a band, with the settings block.
export_with!(rm_agn_bolometric_luminosity_continuum_erg_s_with(band: i32 => band_of, luminosity_erg_s: f64) => bolometric::bolometric_luminosity_continuum_erg_s_with);
/// The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom.
export!(rm_agn_log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz: f64) => bolometric::log_luminosity_2_kev_erg_s_hz);
/// The log luminosity at 2 keV in erg/s/Hz, with the settings block.
export_with!(rm_agn_log_luminosity_2_kev_erg_s_hz_with(log_luminosity_2500_erg_s_hz: f64) => bolometric::log_luminosity_2_kev_erg_s_hz_with);
/// The expected optical to X-ray index from the log luminosity at 2500 Angstrom.
export!(rm_agn_alpha_ox_expected(log_luminosity_2500_erg_s_hz: f64) => bolometric::alpha_ox_expected);
/// The expected optical to X-ray index, with the settings block.
export_with!(rm_agn_alpha_ox_expected_with(log_luminosity_2500_erg_s_hz: f64) => bolometric::alpha_ox_expected_with);

// ---- xray ----

/// The ratio of the power law flux in a target band to that in a source band (energies in keV).
export!(rm_agn_power_law_band_ratio(photon_index: f64, from_low_kev: f64, from_high_kev: f64, to_low_kev: f64, to_high_kev: f64) => xray::power_law_band_ratio);
/// The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index.
export!(rm_agn_xray_luminosity_erg_s(flux_erg_s_cm2: f64, luminosity_distance_mpc: f64, redshift: f64, photon_index: f64) => xray::xray_luminosity_erg_s);
/// The 2-10 keV luminosity in erg/s, with the settings block.
export_with!(rm_agn_xray_luminosity_erg_s_with(flux_erg_s_cm2: f64, luminosity_distance_mpc: f64, redshift: f64, photon_index: f64) => xray::xray_luminosity_erg_s_with);
/// The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s.
export!(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s: f64) => xray::log_luminosity_2_10_kev_from_mir_erg_s);
/// The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um, with the settings block.
export_with!(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with(log_luminosity_12um_erg_s: f64) => xray::log_luminosity_2_10_kev_from_mir_erg_s_with);

// ---- radio ----

/// The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index.
export!(rm_agn_radio_luminosity_w_hz(flux_density_jy: f64, luminosity_distance_mpc: f64, redshift: f64, spectral_index: f64) => radio::radio_luminosity_w_hz);
/// The radio luminosity in W/Hz, with the settings block.
export_with!(rm_agn_radio_luminosity_w_hz_with(flux_density_jy: f64, luminosity_distance_mpc: f64, redshift: f64, spectral_index: f64) => radio::radio_luminosity_w_hz_with);
/// The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy.
export!(rm_agn_radio_loudness(flux_density_radio_jy: f64, frequency_ghz: f64, redshift: f64, spectral_index: f64, flux_density_2500_jy: f64) => radio::radio_loudness);
/// The radio loudness, with the settings block.
export_with!(rm_agn_radio_loudness_with(flux_density_radio_jy: f64, frequency_ghz: f64, redshift: f64, spectral_index: f64, flux_density_2500_jy: f64) => radio::radio_loudness_with);
/// The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses.
export!(rm_agn_log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s: f64, log_mass_msun: f64) => radio::log_radio_core_luminosity_erg_s);
/// The log radio core luminosity in erg/s, with the settings block.
export_with!(rm_agn_log_radio_core_luminosity_erg_s_with(log_luminosity_2_10_kev_erg_s: f64, log_mass_msun: f64) => radio::log_radio_core_luminosity_erg_s_with);
/// The log mass in solar masses from the fundamental plane.
export!(rm_agn_log_mass_msun_from_fundamental_plane(log_radio_core_luminosity_erg_s: f64, log_luminosity_2_10_kev_erg_s: f64) => radio::log_mass_msun_from_fundamental_plane);
/// The log mass in solar masses from the fundamental plane, with the settings block.
export_with!(rm_agn_log_mass_msun_from_fundamental_plane_with(log_radio_core_luminosity_erg_s: f64, log_luminosity_2_10_kev_erg_s: f64) => radio::log_mass_msun_from_fundamental_plane_with);

// ---- calls with a calibration set by key (no `_with` call in Rust) ----

/// Looks up a set by its key; a wrong key is an unknown set.
pub(crate) unsafe fn set_by_key<T>(
    key: *const c_char,
    len: usize,
    find: impl FnOnce(&str) -> Option<T>,
) -> Result<T, Failure> {
    // SAFETY: the caller promises `len` readable bytes at `key`.
    let k = unsafe { text(key, len)? };
    find(k).ok_or(Failure::code(RM_AGN_CONFIG_UNKNOWN_SET))
}

/// Writes the result of a call with a set.
unsafe fn finish(
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
    f: impl FnOnce() -> Result<f64, Failure>,
) -> i32 {
    // SAFETY: the pointers are checked in `out`; the caller promises they are writable.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            *o = f()?;
            Ok(())
        })
    }
}

/// The log mass in solar masses of a virial set (key, for example `vp06_hbeta_fwhm_l5100`), a line width in
/// km/s and a luminosity in erg/s.
///
/// # Safety
/// `set_key` must have `set_key_len` readable bytes; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_virial_log_mass_msun(
    set_key: *const c_char,
    set_key_len: usize,
    line_width_km_s: f64,
    luminosity_erg_s: f64,
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        finish(out_value, detail, || {
            let set = set_by_key(set_key, set_key_len, VirialCalibration::by_key)?;
            virial::virial_log_mass_msun(&set, line_width_km_s, luminosity_erg_s)
                .map_err(|e| failure_of_error(&e))
        })
    }
}

/// The log radius in light days of a radius-luminosity set (key, for example `bentz13_rl_all`) and a
/// luminosity in erg/s.
///
/// # Safety
/// `set_key` must have `set_key_len` readable bytes; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_radius_luminosity_log_radius_light_days(
    set_key: *const c_char,
    set_key_len: usize,
    luminosity_erg_s: f64,
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        finish(out_value, detail, || {
            let set = set_by_key(set_key, set_key_len, RadiusLuminosity::by_key)?;
            virial::radius_luminosity_log_radius_light_days(&set, luminosity_erg_s)
                .map_err(|e| failure_of_error(&e))
        })
    }
}

/// The bolometric luminosity in erg/s with a constant correction set (key, for example `heckman04_oiii`).
///
/// # Safety
/// `set_key` must have `set_key_len` readable bytes; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_bolometric_luminosity_constant_erg_s(
    set_key: *const c_char,
    set_key_len: usize,
    luminosity_erg_s: f64,
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        finish(out_value, detail, || {
            let set = set_by_key(set_key, set_key_len, ConstantCorrection::by_key)?;
            bolometric::bolometric_luminosity_constant_erg_s(&set, luminosity_erg_s)
                .map_err(|e| failure_of_error(&e))
        })
    }
}

/// The bolometric luminosity in erg/s with a power law correction set (key, for example `netzer19_5100`).
///
/// # Safety
/// `set_key` must have `set_key_len` readable bytes; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_bolometric_luminosity_power_law_erg_s(
    set_key: *const c_char,
    set_key_len: usize,
    luminosity_erg_s: f64,
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        finish(out_value, detail, || {
            let set = set_by_key(set_key, set_key_len, PowerLawCorrection::by_key)?;
            bolometric::bolometric_luminosity_power_law_erg_s(&set, luminosity_erg_s)
                .map_err(|e| failure_of_error(&e))
        })
    }
}

/// The log cavity power in erg/s of a log linear set (key `cavagnolo10_14` or `cavagnolo10_200_400`) and a
/// log radio luminosity in erg/s.
///
/// # Safety
/// `set_key` must have `set_key_len` readable bytes; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_log_cavity_power_erg_s(
    set_key: *const c_char,
    set_key_len: usize,
    log_radio_luminosity_erg_s: f64,
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        finish(out_value, detail, || {
            let set = set_by_key(set_key, set_key_len, LogLinearRelation::by_key)?;
            radio::log_cavity_power_erg_s(&set, log_radio_luminosity_erg_s)
                .map_err(|e| failure_of_error(&e))
        })
    }
}
