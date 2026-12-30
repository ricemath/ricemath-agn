//! The calls of the modules `scaling`, `diagnostics`, `outflow` and `lf`: the plain call and, where Rust has
//! it, the `_with` call that takes the settings block. Each call writes its result and returns a status;
//! after an error the output is unchanged. An enum is an `int32_t` with the named constants
//! `RM_AGN_CLASS_*`, `RM_AGN_DOUBLET_*` and `RM_AGN_GAS_LINE_*`; a class or a flag is written as an
//! `int32_t`. A calibration set or a curve goes in by its key (a pointer and a length); a wrong key gives
//! `RM_AGN_CONFIG_UNKNOWN_SET`. A slice is a pointer and a length.
//!
//! The `export!`, `export_with!`, `export_int!` and `export_with_int!` lines are read by
//! `tools/gen_capi.py` for the header.
#![expect(
    unused_doc_comments,
    clippy::multiple_unsafe_ops_per_block,
    clippy::indexing_slicing,
    reason = "numeric code: the form of the formula"
)]

use core::ffi::{c_char, c_void};

use ricemath_agn::diagnostics::{self, Demarcation, EmissionLineClass};
use ricemath_agn::outflow::{self, GaussianComponent};
use ricemath_agn::settings::{DemarcationHyperbola, DemarcationLine, DensityDoublet, GasMassLine};
use ricemath_agn::{HostScaling, lf, scaling};

use crate::calls::{conv, export, export_with};
use crate::settings::{block, guard, out, text};
use crate::status::failure_of_error;
use crate::status::{Failure, RM_AGN_CONFIG_UNKNOWN_SET, RM_AGN_NULL_POINTER, RM_AGN_OUT_OF_RANGE};
use crate::types::{rm_agn_detail, rm_agn_uncertain};

/// The class star forming.
pub const RM_AGN_CLASS_STAR_FORMING: i32 = 0;
/// The class composite.
pub const RM_AGN_CLASS_COMPOSITE: i32 = 1;
/// The class Seyfert.
pub const RM_AGN_CLASS_SEYFERT: i32 = 2;
/// The class LINER.
pub const RM_AGN_CLASS_LINER: i32 = 3;
/// The class ambiguous (the diagrams of `combined_class` do not agree).
pub const RM_AGN_CLASS_AMBIGUOUS: i32 = 4;
/// The density doublet [S II] 6716/6731.
pub const RM_AGN_DOUBLET_SII: i32 = 0;
/// The density doublet [O II] 3729/3726.
pub const RM_AGN_DOUBLET_OII: i32 = 1;
/// The gas mass line H-beta.
pub const RM_AGN_GAS_LINE_HBETA: i32 = 0;
/// The gas mass line H-alpha.
pub const RM_AGN_GAS_LINE_HALPHA: i32 = 1;
/// The gas mass line [O III] 5007.
pub const RM_AGN_GAS_LINE_OIII5007: i32 = 2;

/// The most Gaussian components of one call.
pub const RM_AGN_MAX_COMPONENTS: i32 = 64;
const MAX_COMPONENTS: usize = 64;

pub(crate) fn doublet_of(v: i32) -> Result<DensityDoublet, Failure> {
    match v {
        RM_AGN_DOUBLET_SII => Ok(DensityDoublet::Sii),
        RM_AGN_DOUBLET_OII => Ok(DensityDoublet::Oii),
        _ => Err(Failure::code(RM_AGN_OUT_OF_RANGE)),
    }
}

pub(crate) fn gas_line_of(v: i32) -> Result<GasMassLine, Failure> {
    match v {
        RM_AGN_GAS_LINE_HBETA => Ok(GasMassLine::Hbeta),
        RM_AGN_GAS_LINE_HALPHA => Ok(GasMassLine::Halpha),
        RM_AGN_GAS_LINE_OIII5007 => Ok(GasMassLine::Oiii5007),
        _ => Err(Failure::code(RM_AGN_OUT_OF_RANGE)),
    }
}

/// The `int32_t` of a result.
trait Code {
    fn code(self) -> i32;
}

impl Code for EmissionLineClass {
    fn code(self) -> i32 {
        match self {
            Self::StarForming => RM_AGN_CLASS_STAR_FORMING,
            Self::Composite => RM_AGN_CLASS_COMPOSITE,
            Self::Seyfert => RM_AGN_CLASS_SEYFERT,
            Self::Liner => RM_AGN_CLASS_LINER,
            _ => RM_AGN_CLASS_AMBIGUOUS,
        }
    }
}

impl Code for bool {
    fn code(self) -> i32 {
        i32::from(self)
    }
}

/// A plain call with an `int32_t` result.
macro_rules! export_int {
    ($(#[$m:meta])* $name:ident($($a:ident: $t:ty $(=> $c:path)?),*) => $f:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// `out_value` must be null or point to a writable `int32_t`; `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($a: $t,)*
            out_value: *mut i32,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: the pointers are checked in `out`; the caller promises they are writable.
            unsafe {
                guard(detail, || {
                    let o = out(out_value)?;
                    *o = Code::code($f($(conv!($a $(, $c)?)),*).map_err(|e| failure_of_error(&e))?);
                    Ok(())
                })
            }
        }
    };
}

/// A `_with` call with an `int32_t` result.
macro_rules! export_with_int {
    ($(#[$m:meta])* $name:ident($($a:ident: $t:ty $(=> $c:path)?),*) => $f:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// `settings` must be a block made by `rm_agn_settings_default`; `out_value` must be null or point
        /// to a writable `int32_t`; `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $($a: $t,)*
            out_value: *mut i32,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: the pointers are checked in `block` and `out`; the caller promises they are valid.
            unsafe {
                guard(detail, || {
                    let s = block(settings)?;
                    let o = out(out_value)?;
                    *o = Code::code($f(s, $(conv!($a $(, $c)?)),*).map_err(|e| failure_of_error(&e))?);
                    Ok(())
                })
            }
        }
    };
}

// ---- scaling ----

/// The log mass in solar masses from the velocity dispersion in km/s (default relation).
export!(rm_agn_log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s: f64) => scaling::log_mass_msun_from_velocity_dispersion);
/// The log mass in solar masses from the bulge mass in solar masses (default relation).
export!(rm_agn_log_mass_msun_from_bulge_mass(bulge_mass_msun: f64) => scaling::log_mass_msun_from_bulge_mass);
/// The log mass in solar masses from the K band bulge luminosity in solar luminosities (default relation).
export!(rm_agn_log_mass_msun_from_bulge_luminosity_k(bulge_luminosity_k_lsun: f64) => scaling::log_mass_msun_from_bulge_luminosity_k);
/// The log mass in solar masses from the V band bulge luminosity in solar luminosities (default relation).
export!(rm_agn_log_mass_msun_from_bulge_luminosity_v(bulge_luminosity_v_lsun: f64) => scaling::log_mass_msun_from_bulge_luminosity_v);
/// The log mass in solar masses from the stellar mass in solar masses (default relation).
export!(rm_agn_log_mass_msun_from_stellar_mass(stellar_mass_msun: f64) => scaling::log_mass_msun_from_stellar_mass);
/// The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s.
export!(rm_agn_sphere_of_influence_radius_pc(mass_msun: f64, velocity_dispersion_km_s: f64) => scaling::sphere_of_influence_radius_pc);
/// The radius in pc of the sphere of influence, with the settings block.
export_with!(rm_agn_sphere_of_influence_radius_pc_with(mass_msun: f64, velocity_dispersion_km_s: f64) => scaling::sphere_of_influence_radius_pc_with);
/// The angle in arcsec of the sphere of influence at a distance in Mpc.
export!(rm_agn_sphere_of_influence_angle_arcsec(mass_msun: f64, velocity_dispersion_km_s: f64, distance_mpc: f64) => scaling::sphere_of_influence_angle_arcsec);
/// The angle in arcsec of the sphere of influence, with the settings block.
export_with!(rm_agn_sphere_of_influence_angle_arcsec_with(mass_msun: f64, velocity_dispersion_km_s: f64, distance_mpc: f64) => scaling::sphere_of_influence_angle_arcsec_with);

/// Looks up a set by its key; a wrong key is an unknown set.
unsafe fn by_key<T>(
    key: *const c_char,
    len: usize,
    find: impl FnOnce(&str) -> Option<T>,
) -> Result<T, Failure> {
    // SAFETY: the caller promises `len` readable bytes at `key`.
    let k = unsafe { text(key, len)? };
    find(k).ok_or(Failure::code(RM_AGN_CONFIG_UNKNOWN_SET))
}

/// The log mass in solar masses of a host scaling set (key, for example `kh13_msigma`) and the host
/// property in the unit of the set.
///
/// # Safety
/// `set_key` must have `set_key_len` readable bytes; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_host_log_mass_msun(
    set_key: *const c_char,
    set_key_len: usize,
    host_property: f64,
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let set = by_key(set_key, set_key_len, HostScaling::by_key)?;
            *o = scaling::host_log_mass_msun(&set, host_property)
                .map_err(|e| failure_of_error(&e))?;
            Ok(())
        })
    }
}

// ---- diagnostics ----

/// The curve of a diagram by its key (hyperbola or line).
pub(crate) fn curve_of(k: &str) -> Option<Demarcation> {
    DemarcationHyperbola::by_key(k)
        .map(Demarcation::Hyperbola)
        .or_else(|| DemarcationLine::by_key(k).map(Demarcation::Line))
}

/// The log line ratio `y` on a demarcation curve (key, for example `ka03_sf_nii`) at `log_x`.
///
/// # Safety
/// `curve_key` must have `curve_key_len` readable bytes; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_demarcation_log_ratio(
    curve_key: *const c_char,
    curve_key_len: usize,
    log_x: f64,
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let c = by_key(curve_key, curve_key_len, curve_of)?;
            *o = diagnostics::demarcation_log_ratio(&c, log_x).map_err(|e| failure_of_error(&e))?;
            Ok(())
        })
    }
}

/// The excess in dex of a point above a demarcation curve (key, for example `ka03_sf_nii`).
///
/// # Safety
/// `curve_key` must have `curve_key_len` readable bytes; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_demarcation_excess_dex(
    curve_key: *const c_char,
    curve_key_len: usize,
    log_x: f64,
    log_y: f64,
    out_value: *mut f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let c = by_key(curve_key, curve_key_len, curve_of)?;
            *o = diagnostics::demarcation_excess_dex(&c, log_x, log_y)
                .map_err(|e| failure_of_error(&e))?;
            Ok(())
        })
    }
}

/// The class (`RM_AGN_CLASS_*`) in the [N II] diagram.
export_int!(rm_agn_nii_class(log_nii_ha: f64, log_oiii_hb: f64) => diagnostics::nii_class);
/// The class (`RM_AGN_CLASS_*`) in the [N II] diagram, with the settings block.
export_with_int!(rm_agn_nii_class_with(log_nii_ha: f64, log_oiii_hb: f64) => diagnostics::nii_class_with);
/// The class (`RM_AGN_CLASS_*`) in the [S II] diagram.
export_int!(rm_agn_sii_class(log_sii_ha: f64, log_oiii_hb: f64) => diagnostics::sii_class);
/// The class (`RM_AGN_CLASS_*`) in the [S II] diagram, with the settings block.
export_with_int!(rm_agn_sii_class_with(log_sii_ha: f64, log_oiii_hb: f64) => diagnostics::sii_class_with);
/// The class (`RM_AGN_CLASS_*`) in the [O I] diagram.
export_int!(rm_agn_oi_class(log_oi_ha: f64, log_oiii_hb: f64) => diagnostics::oi_class);
/// The class (`RM_AGN_CLASS_*`) in the [O I] diagram, with the settings block.
export_with_int!(rm_agn_oi_class_with(log_oi_ha: f64, log_oiii_hb: f64) => diagnostics::oi_class_with);
/// The class (`RM_AGN_CLASS_*`) of the three diagrams together.
export_int!(rm_agn_combined_class(log_nii_ha: f64, log_sii_ha: f64, log_oi_ha: f64, log_oiii_hb: f64) => diagnostics::combined_class);
/// The class (`RM_AGN_CLASS_*`) of the three diagrams together, with the settings block.
export_with_int!(rm_agn_combined_class_with(log_nii_ha: f64, log_sii_ha: f64, log_oi_ha: f64, log_oiii_hb: f64) => diagnostics::combined_class_with);
/// The electron density in cm^-3 of a doublet (`RM_AGN_DOUBLET_*`) and its line ratio.
export!(rm_agn_electron_density_cm3(doublet: i32 => doublet_of, ratio: f64) => diagnostics::electron_density_cm3);
/// The electron density in cm^-3 of a doublet and its line ratio, with the settings block.
export_with!(rm_agn_electron_density_cm3_with(doublet: i32 => doublet_of, ratio: f64) => diagnostics::electron_density_cm3_with);
/// The [O III] electron temperature in K of the line ratio.
export!(rm_agn_electron_temperature_oiii_k(ratio: f64) => diagnostics::electron_temperature_oiii_k);
/// The [O III] electron temperature in K of the line ratio, with the settings block.
export_with!(rm_agn_electron_temperature_oiii_k_with(ratio: f64) => diagnostics::electron_temperature_oiii_k_with);

// ---- outflow ----

/// The maximum outflow velocity in km/s of a shift and a width in km/s.
export!(rm_agn_outflow_max_velocity_km_s(velocity_shift_km_s: f64, sigma_km_s: f64) => outflow::outflow_max_velocity_km_s);
/// The maximum outflow velocity in km/s, with the settings block.
export_with!(rm_agn_outflow_max_velocity_km_s_with(velocity_shift_km_s: f64, sigma_km_s: f64) => outflow::outflow_max_velocity_km_s_with);
/// The ionised gas mass in solar masses from a Balmer line (`RM_AGN_GAS_LINE_*`), a luminosity in erg/s and a density in cm^-3.
export!(rm_agn_ionised_gas_mass_balmer_msun(line: i32 => gas_line_of, luminosity_erg_s: f64, density_cm3: f64) => outflow::ionised_gas_mass_balmer_msun);
/// The ionised gas mass in solar masses from a Balmer line, with the settings block.
export_with!(rm_agn_ionised_gas_mass_balmer_msun_with(line: i32 => gas_line_of, luminosity_erg_s: f64, density_cm3: f64) => outflow::ionised_gas_mass_balmer_msun_with);
/// The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar.
export!(rm_agn_ionised_gas_mass_oiii_msun(luminosity_erg_s: f64, density_cm3: f64, log_oxygen_to_solar: f64) => outflow::ionised_gas_mass_oiii_msun);
/// The ionised gas mass in solar masses from [O III], with the settings block.
export_with!(rm_agn_ionised_gas_mass_oiii_msun_with(luminosity_erg_s: f64, density_cm3: f64, log_oxygen_to_solar: f64) => outflow::ionised_gas_mass_oiii_msun_with);
/// The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc.
export!(rm_agn_mass_outflow_rate_msun_yr(mass_msun: f64, velocity_km_s: f64, radius_kpc: f64) => outflow::mass_outflow_rate_msun_yr);
/// The mass outflow rate in Msun/yr, with the settings block.
export_with!(rm_agn_mass_outflow_rate_msun_yr_with(mass_msun: f64, velocity_km_s: f64, radius_kpc: f64) => outflow::mass_outflow_rate_msun_yr_with);
/// The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s.
export!(rm_agn_outflow_kinetic_power_erg_s(mass_rate_msun_yr: f64, velocity_km_s: f64, sigma_km_s: f64) => outflow::outflow_kinetic_power_erg_s);
/// The kinetic power in erg/s of an outflow, with the settings block.
export_with!(rm_agn_outflow_kinetic_power_erg_s_with(mass_rate_msun_yr: f64, velocity_km_s: f64, sigma_km_s: f64) => outflow::outflow_kinetic_power_erg_s_with);
/// The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s.
export!(rm_agn_outflow_momentum_rate_dyn(mass_rate_msun_yr: f64, velocity_km_s: f64) => outflow::outflow_momentum_rate_dyn);
/// The momentum rate in dyn of an outflow, with the settings block.
export_with!(rm_agn_outflow_momentum_rate_dyn_with(mass_rate_msun_yr: f64, velocity_km_s: f64) => outflow::outflow_momentum_rate_dyn_with);

/// The velocities of a line profile, all in km/s.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_agn_line_velocities {
    /// The velocity below which 5 per cent of the flux lies.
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
    /// The asymmetry of the wings.
    pub asymmetry: f64,
}

impl From<outflow::LineVelocities> for rm_agn_line_velocities {
    fn from(v: outflow::LineVelocities) -> Self {
        Self {
            v05_km_s: v.v05_km_s,
            v10_km_s: v.v10_km_s,
            v50_km_s: v.v50_km_s,
            v90_km_s: v.v90_km_s,
            v95_km_s: v.v95_km_s,
            w80_km_s: v.w80_km_s,
            w90_km_s: v.w90_km_s,
            offset_km_s: v.offset_km_s,
            asymmetry: v.asymmetry,
        }
    }
}

/// A Gaussian component of a line.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_agn_gaussian_component {
    /// The integrated flux (above 0).
    pub flux: f64,
    /// The centre in km/s.
    pub velocity_km_s: f64,
    /// The standard deviation in km/s (above 0).
    pub sigma_km_s: f64,
}

/// A checked slice; a null pointer is allowed for a length of 0 only.
unsafe fn slice<'a, T>(p: *const T, len: usize) -> Result<&'a [T], Failure> {
    if len == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(Failure::code(RM_AGN_NULL_POINTER));
    }
    if !p.is_aligned() {
        return Err(Failure::code(crate::status::RM_AGN_MISALIGNED));
    }
    // SAFETY: non-null, aligned; the caller promises `len` readable elements.
    Ok(unsafe { core::slice::from_raw_parts(p, len) })
}

/// The velocities of a profile: the velocity grid in km/s and the flux on it (two lengths; Rust checks that
/// they agree).
///
/// # Safety
/// Each slice must have its length of readable elements; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_profile_velocities(
    velocity_km_s: *const f64,
    velocity_len: usize,
    flux: *const f64,
    flux_len: usize,
    out_value: *mut rm_agn_line_velocities,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let v = slice(velocity_km_s, velocity_len)?;
            let f = slice(flux, flux_len)?;
            *o = outflow::profile_velocities(v, f)
                .map_err(|e| failure_of_error(&e))?
                .into();
            Ok(())
        })
    }
}

/// The velocities of a sum of Gaussian components (at most `RM_AGN_MAX_COMPONENTS`; more gives `RM_AGN_OUT_OF_RANGE`).
///
/// # Safety
/// `components` must have `components_len` readable elements; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_gaussian_sum_velocities(
    components: *const rm_agn_gaussian_component,
    components_len: usize,
    out_value: *mut rm_agn_line_velocities,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let g = slice(components, components_len)?;
            // No memory is allocated: a stack buffer holds the components.
            if g.len() > MAX_COMPONENTS {
                return Err(Failure::code(RM_AGN_OUT_OF_RANGE));
            }
            let mut buf = [GaussianComponent {
                flux: 1.0,
                velocity_km_s: 0.0,
                sigma_km_s: 1.0,
            }; MAX_COMPONENTS];
            for (b, c) in buf.iter_mut().zip(g) {
                *b = GaussianComponent {
                    flux: c.flux,
                    velocity_km_s: c.velocity_km_s,
                    sigma_km_s: c.sigma_km_s,
                };
            }
            let c = &buf[..g.len()];
            *o = outflow::gaussian_sum_velocities(c)
                .map_err(|e| failure_of_error(&e))?
                .into();
            Ok(())
        })
    }
}

// ---- lf ----

/// The double power law per dex of the log luminosity.
export!(rm_agn_double_power_law_per_dex(log_luminosity: f64, log_luminosity_star: f64, phi_star: f64, gamma_1: f64, gamma_2: f64) => lf::double_power_law_per_dex);
/// The double power law per magnitude of the absolute magnitude.
export!(rm_agn_double_power_law_per_mag(absolute_magnitude: f64, magnitude_star: f64, phi_star_per_mag: f64, alpha: f64, beta: f64) => lf::double_power_law_per_mag);
/// The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift.
export!(rm_agn_bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s: f64, redshift: f64) => lf::bolometric_lf_per_dex_mpc3);
/// The bolometric luminosity function per dex per Mpc^3, with the settings block.
export_with!(rm_agn_bolometric_lf_per_dex_mpc3_with(log_luminosity_bol_erg_s: f64, redshift: f64) => lf::bolometric_lf_per_dex_mpc3_with);
/// The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift.
export!(rm_agn_xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s: f64, redshift: f64) => lf::xray_lf_per_dex_mpc3);
/// The X-ray luminosity function per dex per Mpc^3, with the settings block.
export_with!(rm_agn_xray_lf_per_dex_mpc3_with(log_luminosity_2_10_kev_erg_s: f64, redshift: f64) => lf::xray_lf_per_dex_mpc3_with);
/// 1 when the four IRAC flux densities pass the AGN selection, else 0.
export_int!(rm_agn_irac_agn_selected(flux_density_ch1: f64, flux_density_ch2: f64, flux_density_ch3: f64, flux_density_ch4: f64) => lf::irac_agn_selected);
/// 1 when the four IRAC flux densities pass the AGN selection, else 0, with the settings block.
export_with_int!(rm_agn_irac_agn_selected_with(flux_density_ch1: f64, flux_density_ch2: f64, flux_density_ch3: f64, flux_density_ch4: f64) => lf::irac_agn_selected_with);

/// The parameters of the magnitude form.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct rm_agn_mag_parameters {
    /// `phi_star_per_mag`.
    pub phi_star_per_mag: f64,
    /// `alpha`.
    pub alpha: f64,
    /// `beta`.
    pub beta: f64,
}

/// The parameters of the magnitude form from those of the dex form.
///
/// # Safety
/// `out_value` must be null or point to a writable `rm_agn_mag_parameters`; `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_double_power_law_mag_parameters(
    phi_star_per_dex: f64,
    gamma_1: f64,
    gamma_2: f64,
    out_value: *mut rm_agn_mag_parameters,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let p = lf::double_power_law_mag_parameters(phi_star_per_dex, gamma_1, gamma_2)
                .map_err(|e| failure_of_error(&e))?;
            *o = rm_agn_mag_parameters {
                phi_star_per_mag: p.phi_star_per_mag,
                alpha: p.alpha,
                beta: p.beta,
            };
            Ok(())
        })
    }
}

/// The 1/Vmax density of the accessible volumes in Mpc^3 of the sources of a bin and the bin width.
///
/// # Safety
/// `accessible_volumes_mpc3` must have `volumes_len` readable elements; `out_value` and `detail` must be null
/// or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_one_over_va_density(
    accessible_volumes_mpc3: *const f64,
    volumes_len: usize,
    bin_width: f64,
    out_value: *mut rm_agn_uncertain,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let v = slice(accessible_volumes_mpc3, volumes_len)?;
            *o = lf::one_over_va_density(v, bin_width)
                .map_err(|e| failure_of_error(&e))?
                .into();
            Ok(())
        })
    }
}

/// The density of a count in a bin from the nodes and the accessible volumes in Mpc^3.
///
/// # Safety
/// Each slice must have its length of readable elements; `out_value` and `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_binned_density(
    count: u64,
    nodes: *const f64,
    nodes_len: usize,
    accessible_volumes_mpc3: *const f64,
    volumes_len: usize,
    out_value: *mut rm_agn_uncertain,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: see the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let n = slice(nodes, nodes_len)?;
            let v = slice(accessible_volumes_mpc3, volumes_len)?;
            *o = lf::binned_density(count, n, v)
                .map_err(|e| failure_of_error(&e))?
                .into();
            Ok(())
        })
    }
}
