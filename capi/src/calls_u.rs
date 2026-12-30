//! The calls with uncertainty: the `_u` form (a measured number for each input), the `_propagate` form
//! (values, standard deviations and an optional correlation matrix, with the gradient written into a
//! caller buffer) and the `_budget` form (the three parts of the uncertainty).
//!
//! A `_u` or `_budget` input is an `rm_agn_measured` (`value`, `std_dev`); an exact input has `std_dev` 0.
//! A warning is a field of the result and never an error. An output that is not available returns
//! `RM_AGN_UNAVAILABLE` and the reason is in `rm_agn_detail::reason`. A bad standard deviation returns
//! `RM_AGN_BAD_STD_DEV` with the input name in `rm_agn_detail::argument`.
//!
//! The `export_u!`, `export_propagate!` and `export_budget!` lines below are the one table of these
//! exports: they are read by `tools/gen_capi.py` for the header, and `capi/tests/calls_u.rs` compares them
//! with the public `_u`, `_propagate` and `_budget` functions of the crate. The first token group of a line
//! is the first argument: `settings` (the settings block), `none`, or `(key <finder>)` (a calibration set
//! or demarcation curve by key: a pointer and a length).
#![expect(
    unused_doc_comments,
    clippy::multiple_unsafe_ops_per_block,
    reason = "numeric code: the form of the formula"
)]

use core::ffi::{c_char, c_void};

use ricemath_agn::{
    Measured, Propagated, UncertainError, bolometric, diagnostics, eddington, lf, outflow, radio,
    scaling, virial, xray,
};

use crate::calls::{band_of, line_of, set_by_key, width_of};
use crate::calls_more::{doublet_of, gas_line_of};
use crate::settings::{block, guard, out};
use crate::status::{Failure, RM_AGN_NULL_POINTER, failure_of_uncertain};
use crate::types::{rm_agn_budget, rm_agn_detail, rm_agn_measured, rm_agn_uncertain};

/// A measured input of the caller; a bad standard deviation names the input.
fn measured(m: rm_agn_measured, input: &'static str) -> Result<Measured<f64>, Failure> {
    Measured::new(m.value, m.std_dev)
        .map_err(|_| failure_of_uncertain(&UncertainError::BadStdDev { input }))
}

/// `N` values read from a pointer.
unsafe fn read_array<const N: usize>(p: *const f64) -> Result<[f64; N], Failure> {
    if p.is_null() {
        return Err(Failure::code(RM_AGN_NULL_POINTER));
    }
    let mut a = [0.0; N];
    // SAFETY: the caller promises `N` readable `double` at `p`.
    a.copy_from_slice(unsafe { core::slice::from_raw_parts(p, N) });
    Ok(a)
}

/// The `N` by `N` correlation matrix, row by row; a null pointer is no matrix.
unsafe fn read_matrix<const N: usize>(p: *const f64) -> Option<[[f64; N]; N]> {
    if p.is_null() {
        return None;
    }
    let mut m = [[0.0; N]; N];
    // SAFETY: the caller promises `N * N` readable `double` at `p`.
    let flat = unsafe { core::slice::from_raw_parts(p, N * N) };
    for (row, chunk) in m.iter_mut().zip(flat.chunks_exact(N)) {
        row.copy_from_slice(chunk);
    }
    Some(m)
}

/// Runs a `_propagate` call: reads the arrays, writes the result and the gradient only on success.
#[expect(
    clippy::many_single_char_names,
    reason = "numeric code: the form of the formula"
)]
unsafe fn finish_propagate<const N: usize>(
    values: *const f64,
    std_devs: *const f64,
    correlation: *const f64,
    out_value: *mut rm_agn_uncertain,
    out_gradient: *mut f64,
    detail: *mut rm_agn_detail,
    f: impl FnOnce(&[f64; N], &[f64; N], Option<&[[f64; N]; N]>) -> Result<Propagated<f64, N>, Failure>,
) -> i32 {
    // SAFETY: the pointers are checked here; the caller promises the sizes in the function contract.
    unsafe {
        guard(detail, || {
            let o = out(out_value)?;
            let g = out(out_gradient)?;
            let v = read_array::<N>(values)?;
            let u = read_array::<N>(std_devs)?;
            let c = read_matrix::<N>(correlation);
            let r = f(&v, &u, c.as_ref())?;
            *o = r.output.into();
            core::slice::from_raw_parts_mut(core::ptr::from_mut(g), N).copy_from_slice(&r.gradient);
            Ok(())
        })
    }
}

/// The first argument of a call: its parameters and the expression that makes it, then the next macro.
macro_rules! lead {
    (settings, $cb:ident, $($rest:tt)*) => {
        $cb!{ [settings: *const c_void,] [block(settings)?,] $($rest)* }
    };
    (none, $cb:ident, $($rest:tt)*) => {
        $cb!{ [] [] $($rest)* }
    };
    ((key $finder:path), $cb:ident, $($rest:tt)*) => {
        $cb!{ [set_key: *const c_char, set_key_len: usize,]
              [&set_by_key(set_key, set_key_len, $finder)?,] $($rest)* }
    };
}

macro_rules! emit_u {
    ([$($lp:tt)*] [$($la:tt)*] $name:ident, [$($e:ident => $c:path),*], [$($i:ident),+], $f:path) => {
        /// # Safety
        /// A key must have its length in readable bytes; `out_value` and `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($lp)* $($e: i32,)* $($i: rm_agn_measured,)+
            out_value: *mut rm_agn_uncertain,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: the pointers are checked in `out`; the caller promises they are valid.
            unsafe {
                guard(detail, || {
                    let o = out(out_value)?;
                    let r = $f($($la)* $($c($e)?,)* $(measured($i, stringify!($i))?),+)
                        .map_err(|e| failure_of_uncertain(&e))?;
                    *o = r.into();
                    Ok(())
                })
            }
        }
    };
}

macro_rules! emit_budget {
    ([$($lp:tt)*] [$($la:tt)*] $name:ident, [$($e:ident => $c:path),*], [$($i:ident),+], $f:path) => {
        /// # Safety
        /// A key must have its length in readable bytes; `out_value` and `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($lp)* $($e: i32,)* $($i: rm_agn_measured,)+
            out_value: *mut rm_agn_budget,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: the pointers are checked in `out`; the caller promises they are valid.
            unsafe {
                guard(detail, || {
                    let o = out(out_value)?;
                    let r = $f($($la)* $($c($e)?,)* $(measured($i, stringify!($i))?),+)
                        .map_err(|e| failure_of_uncertain(&e))?;
                    *o = r.into();
                    Ok(())
                })
            }
        }
    };
}

macro_rules! emit_propagate {
    ([$($lp:tt)*] [$($la:tt)*] $name:ident, [$($e:ident => $c:path),*], $f:path) => {
        /// # Safety
        /// `values`, `std_devs` and `out_gradient` must have one `double` for each input;
        /// `correlation` must be null or have the inputs squared `double`, row by row; `out_value` and
        /// `detail` must be null or writable. A key must have its length in readable bytes.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($lp)* $($e: i32,)*
            values: *const f64,
            std_devs: *const f64,
            correlation: *const f64,
            out_value: *mut rm_agn_uncertain,
            out_gradient: *mut f64,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: see the function contract; `finish_propagate` checks the pointers.
            unsafe {
                finish_propagate(values, std_devs, correlation, out_value, out_gradient, detail,
                    |v, u, c| {
                        $f($($la)* $($c($e)?,)* v, u, c).map_err(|e| failure_of_uncertain(&e))
                    })
            }
        }
    };
}

macro_rules! export_u {
    ($name:ident($lead:tt; $($e:ident => $c:path),*; $($i:ident),+) => $f:path) => {
        lead!($lead, emit_u, $name, [$($e => $c),*], [$($i),+], $f);
    };
}
macro_rules! export_budget {
    ($name:ident($lead:tt; $($e:ident => $c:path),*; $($i:ident),+) => $f:path) => {
        lead!($lead, emit_budget, $name, [$($e => $c),*], [$($i),+], $f);
    };
}
macro_rules! export_propagate {
    ($name:ident($lead:tt; $($e:ident => $c:path),*) => $f:path) => {
        lead!($lead, emit_propagate, $name, [$($e => $c),*], $f);
    };
}

// ---- bolometric ----

/// The `u` form of `bolometric_luminosity_constant_erg_s` (bolometric), with the standard deviation and the warning. The first argument is a calibration set, by key.
export_u!(rm_agn_bolometric_luminosity_constant_erg_s_u((key ricemath_agn::ConstantCorrection::by_key); ; luminosity_erg_s) => bolometric::bolometric_luminosity_constant_erg_s_u);
/// The `propagate` form of `bolometric_luminosity_constant_erg_s` (bolometric), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
export_propagate!(rm_agn_bolometric_luminosity_constant_erg_s_propagate((key ricemath_agn::ConstantCorrection::by_key); ) => bolometric::bolometric_luminosity_constant_erg_s_propagate);
/// The `budget` form of `bolometric_luminosity_constant_erg_s` (bolometric), with the three parts of the uncertainty. The first argument is a calibration set, by key.
export_budget!(rm_agn_bolometric_luminosity_constant_erg_s_budget((key ricemath_agn::ConstantCorrection::by_key); ; luminosity_erg_s) => bolometric::bolometric_luminosity_constant_erg_s_budget);
/// The `u` form of `bolometric_luminosity_power_law_erg_s` (bolometric), with the standard deviation and the warning. The first argument is a calibration set, by key.
export_u!(rm_agn_bolometric_luminosity_power_law_erg_s_u((key ricemath_agn::PowerLawCorrection::by_key); ; luminosity_erg_s) => bolometric::bolometric_luminosity_power_law_erg_s_u);
/// The `propagate` form of `bolometric_luminosity_power_law_erg_s` (bolometric), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
export_propagate!(rm_agn_bolometric_luminosity_power_law_erg_s_propagate((key ricemath_agn::PowerLawCorrection::by_key); ) => bolometric::bolometric_luminosity_power_law_erg_s_propagate);
/// The `u` form of `xray_bolometric_correction` (bolometric), with the standard deviation and the warning.
export_u!(rm_agn_xray_bolometric_correction_u(settings; ; luminosity_bol_erg_s) => bolometric::xray_bolometric_correction_u);
/// The `propagate` form of `xray_bolometric_correction` (bolometric), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_xray_bolometric_correction_propagate(settings; ) => bolometric::xray_bolometric_correction_propagate);
/// The `budget` form of `xray_bolometric_correction` (bolometric), with the three parts of the uncertainty.
export_budget!(rm_agn_xray_bolometric_correction_budget(settings; ; luminosity_bol_erg_s) => bolometric::xray_bolometric_correction_budget);
/// The `u` form of `bolometric_luminosity_xray_erg_s` (bolometric), with the standard deviation and the warning.
export_u!(rm_agn_bolometric_luminosity_xray_erg_s_u(settings; ; luminosity_2_10_kev_erg_s) => bolometric::bolometric_luminosity_xray_erg_s_u);
/// The `propagate` form of `bolometric_luminosity_xray_erg_s` (bolometric), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_bolometric_luminosity_xray_erg_s_propagate(settings; ) => bolometric::bolometric_luminosity_xray_erg_s_propagate);
/// The `budget` form of `bolometric_luminosity_xray_erg_s` (bolometric), with the three parts of the uncertainty.
export_budget!(rm_agn_bolometric_luminosity_xray_erg_s_budget(settings; ; luminosity_2_10_kev_erg_s) => bolometric::bolometric_luminosity_xray_erg_s_budget);
/// The `u` form of `alpha_ox` (bolometric), with the standard deviation and the warning.
export_u!(rm_agn_alpha_ox_u(settings; ; luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz) => bolometric::alpha_ox_u);
/// The `propagate` form of `alpha_ox` (bolometric), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_alpha_ox_propagate(settings; ) => bolometric::alpha_ox_propagate);
/// The `u` form of `bolometric_luminosity_continuum_erg_s` (bolometric), with the standard deviation and the warning. Enums: `band` is `RM_AGN_BAND_*`.
export_u!(rm_agn_bolometric_luminosity_continuum_erg_s_u(settings; band => band_of; luminosity_erg_s) => bolometric::bolometric_luminosity_continuum_erg_s_u);
/// The `propagate` form of `bolometric_luminosity_continuum_erg_s` (bolometric), with the gradient; the correlation matrix is row by row, null for none. Enums: `band` is `RM_AGN_BAND_*`.
export_propagate!(rm_agn_bolometric_luminosity_continuum_erg_s_propagate(settings; band => band_of) => bolometric::bolometric_luminosity_continuum_erg_s_propagate);
/// The `u` form of `log_luminosity_2_kev_erg_s_hz` (bolometric), with the standard deviation and the warning.
export_u!(rm_agn_log_luminosity_2_kev_erg_s_hz_u(settings; ; x) => bolometric::log_luminosity_2_kev_erg_s_hz_u);
/// The `propagate` form of `log_luminosity_2_kev_erg_s_hz` (bolometric), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_log_luminosity_2_kev_erg_s_hz_propagate(settings; ) => bolometric::log_luminosity_2_kev_erg_s_hz_propagate);
/// The `budget` form of `log_luminosity_2_kev_erg_s_hz` (bolometric), with the three parts of the uncertainty.
export_budget!(rm_agn_log_luminosity_2_kev_erg_s_hz_budget(settings; ; x) => bolometric::log_luminosity_2_kev_erg_s_hz_budget);
/// The `u` form of `alpha_ox_expected` (bolometric), with the standard deviation and the warning.
export_u!(rm_agn_alpha_ox_expected_u(settings; ; x) => bolometric::alpha_ox_expected_u);
/// The `propagate` form of `alpha_ox_expected` (bolometric), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_alpha_ox_expected_propagate(settings; ) => bolometric::alpha_ox_expected_propagate);

// ---- diagnostics ----

/// The `u` form of `demarcation_log_ratio` (diagnostics), with the standard deviation and the warning. The first argument is a demarcation curve, by key.
export_u!(rm_agn_demarcation_log_ratio_u((key crate::calls_more::curve_of); ; log_x) => diagnostics::demarcation_log_ratio_u);
/// The `propagate` form of `demarcation_log_ratio` (diagnostics), with the gradient; the correlation matrix is row by row, null for none. The first argument is a demarcation curve, by key.
export_propagate!(rm_agn_demarcation_log_ratio_propagate((key crate::calls_more::curve_of); ) => diagnostics::demarcation_log_ratio_propagate);
/// The `u` form of `demarcation_excess_dex` (diagnostics), with the standard deviation and the warning. The first argument is a demarcation curve, by key.
export_u!(rm_agn_demarcation_excess_dex_u((key crate::calls_more::curve_of); ; log_x, log_y) => diagnostics::demarcation_excess_dex_u);
/// The `propagate` form of `demarcation_excess_dex` (diagnostics), with the gradient; the correlation matrix is row by row, null for none. The first argument is a demarcation curve, by key.
export_propagate!(rm_agn_demarcation_excess_dex_propagate((key crate::calls_more::curve_of); ) => diagnostics::demarcation_excess_dex_propagate);
/// The `u` form of `electron_density_cm3` (diagnostics), with the standard deviation and the warning. Enums: `doublet` is `RM_AGN_DOUBLET_*`.
export_u!(rm_agn_electron_density_cm3_u(settings; doublet => doublet_of; ratio) => diagnostics::electron_density_cm3_u);
/// The `propagate` form of `electron_density_cm3` (diagnostics), with the gradient; the correlation matrix is row by row, null for none. Enums: `doublet` is `RM_AGN_DOUBLET_*`.
export_propagate!(rm_agn_electron_density_cm3_propagate(settings; doublet => doublet_of) => diagnostics::electron_density_cm3_propagate);
/// The `u` form of `electron_temperature_oiii_k` (diagnostics), with the standard deviation and the warning.
export_u!(rm_agn_electron_temperature_oiii_k_u(settings; ; ratio) => diagnostics::electron_temperature_oiii_k_u);
/// The `propagate` form of `electron_temperature_oiii_k` (diagnostics), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_electron_temperature_oiii_k_propagate(settings; ) => diagnostics::electron_temperature_oiii_k_propagate);

// ---- eddington ----

/// The `u` form of `eddington_luminosity_erg_s` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_eddington_luminosity_erg_s_u(settings; ; mass_msun) => eddington::eddington_luminosity_erg_s_u);
/// The `propagate` form of `eddington_luminosity_erg_s` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_eddington_luminosity_erg_s_propagate(settings; ) => eddington::eddington_luminosity_erg_s_propagate);
/// The `u` form of `eddington_luminosity_opacity_erg_s` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_eddington_luminosity_opacity_erg_s_u(settings; ; mass_msun, opacity_cm2_g) => eddington::eddington_luminosity_opacity_erg_s_u);
/// The `propagate` form of `eddington_luminosity_opacity_erg_s` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_eddington_luminosity_opacity_erg_s_propagate(settings; ) => eddington::eddington_luminosity_opacity_erg_s_propagate);
/// The `u` form of `electron_scattering_opacity_cm2_g` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_electron_scattering_opacity_cm2_g_u(settings; ; hydrogen_mass_fraction) => eddington::electron_scattering_opacity_cm2_g_u);
/// The `propagate` form of `electron_scattering_opacity_cm2_g` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_electron_scattering_opacity_cm2_g_propagate(settings; ) => eddington::electron_scattering_opacity_cm2_g_propagate);
/// The `u` form of `eddington_ratio` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_eddington_ratio_u(settings; ; luminosity_bol_erg_s, mass_msun) => eddington::eddington_ratio_u);
/// The `propagate` form of `eddington_ratio` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_eddington_ratio_propagate(settings; ) => eddington::eddington_ratio_propagate);
/// The `u` form of `accretion_rate_msun_yr` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_accretion_rate_msun_yr_u(settings; ; luminosity_bol_erg_s) => eddington::accretion_rate_msun_yr_u);
/// The `propagate` form of `accretion_rate_msun_yr` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_accretion_rate_msun_yr_propagate(settings; ) => eddington::accretion_rate_msun_yr_propagate);
/// The `u` form of `eddington_accretion_rate_msun_yr` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_eddington_accretion_rate_msun_yr_u(settings; ; mass_msun) => eddington::eddington_accretion_rate_msun_yr_u);
/// The `propagate` form of `eddington_accretion_rate_msun_yr` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_eddington_accretion_rate_msun_yr_propagate(settings; ) => eddington::eddington_accretion_rate_msun_yr_propagate);
/// The `u` form of `salpeter_time_yr` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_salpeter_time_yr_u(settings; ; eddington_ratio) => eddington::salpeter_time_yr_u);
/// The `propagate` form of `salpeter_time_yr` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_salpeter_time_yr_propagate(settings; ) => eddington::salpeter_time_yr_propagate);
/// The `u` form of `mass_after_growth_msun` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_mass_after_growth_msun_u(settings; ; mass_msun, eddington_ratio, time_yr) => eddington::mass_after_growth_msun_u);
/// The `propagate` form of `mass_after_growth_msun` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_mass_after_growth_msun_propagate(settings; ) => eddington::mass_after_growth_msun_propagate);
/// The `u` form of `accretion_rate_thin_disc_msun_yr` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_accretion_rate_thin_disc_msun_yr_u(settings; ; luminosity_opt_erg_s, mass_msun, cos_inclination) => eddington::accretion_rate_thin_disc_msun_yr_u);
/// The `propagate` form of `accretion_rate_thin_disc_msun_yr` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_accretion_rate_thin_disc_msun_yr_propagate(settings; ) => eddington::accretion_rate_thin_disc_msun_yr_propagate);
/// The `budget` form of `accretion_rate_thin_disc_msun_yr` (eddington), with the three parts of the uncertainty.
export_budget!(rm_agn_accretion_rate_thin_disc_msun_yr_budget(settings; ; luminosity_opt_erg_s, mass_msun, cos_inclination) => eddington::accretion_rate_thin_disc_msun_yr_budget);
/// The `u` form of `dimensionless_accretion_rate_thin_disc` (eddington), with the standard deviation and the warning.
export_u!(rm_agn_dimensionless_accretion_rate_thin_disc_u(settings; ; luminosity_5100_erg_s, mass_msun, cos_inclination) => eddington::dimensionless_accretion_rate_thin_disc_u);
/// The `propagate` form of `dimensionless_accretion_rate_thin_disc` (eddington), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_dimensionless_accretion_rate_thin_disc_propagate(settings; ) => eddington::dimensionless_accretion_rate_thin_disc_propagate);
/// The `budget` form of `dimensionless_accretion_rate_thin_disc` (eddington), with the three parts of the uncertainty.
export_budget!(rm_agn_dimensionless_accretion_rate_thin_disc_budget(settings; ; luminosity_5100_erg_s, mass_msun, cos_inclination) => eddington::dimensionless_accretion_rate_thin_disc_budget);

// ---- lf ----

/// The `u` form of `double_power_law_per_dex` (lf), with the standard deviation and the warning.
export_u!(rm_agn_double_power_law_per_dex_u(none; ; log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2) => lf::double_power_law_per_dex_u);
/// The `propagate` form of `double_power_law_per_dex` (lf), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_double_power_law_per_dex_propagate(none; ) => lf::double_power_law_per_dex_propagate);
/// The `u` form of `double_power_law_per_mag` (lf), with the standard deviation and the warning.
export_u!(rm_agn_double_power_law_per_mag_u(none; ; absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta) => lf::double_power_law_per_mag_u);
/// The `propagate` form of `double_power_law_per_mag` (lf), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_double_power_law_per_mag_propagate(none; ) => lf::double_power_law_per_mag_propagate);
/// The `u` form of `bolometric_lf_per_dex_mpc3` (lf), with the standard deviation and the warning.
export_u!(rm_agn_bolometric_lf_per_dex_mpc3_u(settings; ; log_luminosity_bol_erg_s, redshift) => lf::bolometric_lf_per_dex_mpc3_u);
/// The `propagate` form of `bolometric_lf_per_dex_mpc3` (lf), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_bolometric_lf_per_dex_mpc3_propagate(settings; ) => lf::bolometric_lf_per_dex_mpc3_propagate);
/// The `u` form of `xray_lf_per_dex_mpc3` (lf), with the standard deviation and the warning.
export_u!(rm_agn_xray_lf_per_dex_mpc3_u(settings; ; log_luminosity_2_10_kev_erg_s, redshift) => lf::xray_lf_per_dex_mpc3_u);
/// The `propagate` form of `xray_lf_per_dex_mpc3` (lf), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_xray_lf_per_dex_mpc3_propagate(settings; ) => lf::xray_lf_per_dex_mpc3_propagate);

// ---- outflow ----

/// The `u` form of `outflow_max_velocity_km_s` (outflow), with the standard deviation and the warning.
export_u!(rm_agn_outflow_max_velocity_km_s_u(settings; ; velocity_shift_km_s, sigma_km_s) => outflow::outflow_max_velocity_km_s_u);
/// The `propagate` form of `outflow_max_velocity_km_s` (outflow), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_outflow_max_velocity_km_s_propagate(settings; ) => outflow::outflow_max_velocity_km_s_propagate);
/// The `u` form of `ionised_gas_mass_balmer_msun` (outflow), with the standard deviation and the warning. Enums: `line` is `RM_AGN_GAS_LINE_*`.
export_u!(rm_agn_ionised_gas_mass_balmer_msun_u(settings; line => gas_line_of; luminosity_erg_s, density_cm3) => outflow::ionised_gas_mass_balmer_msun_u);
/// The `propagate` form of `ionised_gas_mass_balmer_msun` (outflow), with the gradient; the correlation matrix is row by row, null for none. Enums: `line` is `RM_AGN_GAS_LINE_*`.
export_propagate!(rm_agn_ionised_gas_mass_balmer_msun_propagate(settings; line => gas_line_of) => outflow::ionised_gas_mass_balmer_msun_propagate);
/// The `u` form of `ionised_gas_mass_oiii_msun` (outflow), with the standard deviation and the warning.
export_u!(rm_agn_ionised_gas_mass_oiii_msun_u(settings; ; luminosity_erg_s, density_cm3, log_oxygen_to_solar) => outflow::ionised_gas_mass_oiii_msun_u);
/// The `propagate` form of `ionised_gas_mass_oiii_msun` (outflow), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_ionised_gas_mass_oiii_msun_propagate(settings; ) => outflow::ionised_gas_mass_oiii_msun_propagate);
/// The `u` form of `mass_outflow_rate_msun_yr` (outflow), with the standard deviation and the warning.
export_u!(rm_agn_mass_outflow_rate_msun_yr_u(settings; ; mass_msun, velocity_km_s, radius_kpc) => outflow::mass_outflow_rate_msun_yr_u);
/// The `propagate` form of `mass_outflow_rate_msun_yr` (outflow), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_mass_outflow_rate_msun_yr_propagate(settings; ) => outflow::mass_outflow_rate_msun_yr_propagate);
/// The `u` form of `outflow_kinetic_power_erg_s` (outflow), with the standard deviation and the warning.
export_u!(rm_agn_outflow_kinetic_power_erg_s_u(settings; ; mass_rate_msun_yr, velocity_km_s, sigma_km_s) => outflow::outflow_kinetic_power_erg_s_u);
/// The `propagate` form of `outflow_kinetic_power_erg_s` (outflow), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_outflow_kinetic_power_erg_s_propagate(settings; ) => outflow::outflow_kinetic_power_erg_s_propagate);
/// The `u` form of `outflow_momentum_rate_dyn` (outflow), with the standard deviation and the warning.
export_u!(rm_agn_outflow_momentum_rate_dyn_u(settings; ; mass_rate_msun_yr, velocity_km_s) => outflow::outflow_momentum_rate_dyn_u);
/// The `propagate` form of `outflow_momentum_rate_dyn` (outflow), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_outflow_momentum_rate_dyn_propagate(settings; ) => outflow::outflow_momentum_rate_dyn_propagate);

// ---- radio ----

/// The `u` form of `radio_luminosity_w_hz` (radio), with the standard deviation and the warning.
export_u!(rm_agn_radio_luminosity_w_hz_u(settings; ; flux_density_jy, luminosity_distance_mpc, redshift, spectral_index) => radio::radio_luminosity_w_hz_u);
/// The `propagate` form of `radio_luminosity_w_hz` (radio), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_radio_luminosity_w_hz_propagate(settings; ) => radio::radio_luminosity_w_hz_propagate);
/// The `u` form of `radio_loudness` (radio), with the standard deviation and the warning.
export_u!(rm_agn_radio_loudness_u(settings; ; flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy) => radio::radio_loudness_u);
/// The `propagate` form of `radio_loudness` (radio), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_radio_loudness_propagate(settings; ) => radio::radio_loudness_propagate);
/// The `u` form of `log_radio_core_luminosity_erg_s` (radio), with the standard deviation and the warning.
export_u!(rm_agn_log_radio_core_luminosity_erg_s_u(settings; ; log_luminosity_2_10_kev_erg_s, log_mass_msun) => radio::log_radio_core_luminosity_erg_s_u);
/// The `propagate` form of `log_radio_core_luminosity_erg_s` (radio), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_log_radio_core_luminosity_erg_s_propagate(settings; ) => radio::log_radio_core_luminosity_erg_s_propagate);
/// The `budget` form of `log_radio_core_luminosity_erg_s` (radio), with the three parts of the uncertainty.
export_budget!(rm_agn_log_radio_core_luminosity_erg_s_budget(settings; ; log_luminosity_2_10_kev_erg_s, log_mass_msun) => radio::log_radio_core_luminosity_erg_s_budget);
/// The `u` form of `log_mass_msun_from_fundamental_plane` (radio), with the standard deviation and the warning.
export_u!(rm_agn_log_mass_msun_from_fundamental_plane_u(settings; ; log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s) => radio::log_mass_msun_from_fundamental_plane_u);
/// The `propagate` form of `log_mass_msun_from_fundamental_plane` (radio), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_log_mass_msun_from_fundamental_plane_propagate(settings; ) => radio::log_mass_msun_from_fundamental_plane_propagate);
/// The `budget` form of `log_mass_msun_from_fundamental_plane` (radio), with the three parts of the uncertainty.
export_budget!(rm_agn_log_mass_msun_from_fundamental_plane_budget(settings; ; log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s) => radio::log_mass_msun_from_fundamental_plane_budget);
/// The `u` form of `log_cavity_power_erg_s` (radio), with the standard deviation and the warning. The first argument is a calibration set, by key.
export_u!(rm_agn_log_cavity_power_erg_s_u((key ricemath_agn::LogLinearRelation::by_key); ; log_radio_luminosity_erg_s) => radio::log_cavity_power_erg_s_u);
/// The `propagate` form of `log_cavity_power_erg_s` (radio), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
export_propagate!(rm_agn_log_cavity_power_erg_s_propagate((key ricemath_agn::LogLinearRelation::by_key); ) => radio::log_cavity_power_erg_s_propagate);
/// The `budget` form of `log_cavity_power_erg_s` (radio), with the three parts of the uncertainty. The first argument is a calibration set, by key.
export_budget!(rm_agn_log_cavity_power_erg_s_budget((key ricemath_agn::LogLinearRelation::by_key); ; log_radio_luminosity_erg_s) => radio::log_cavity_power_erg_s_budget);

// ---- scaling ----

/// The `u` form of `host_log_mass_msun` (scaling), with the standard deviation and the warning. The first argument is a calibration set, by key.
export_u!(rm_agn_host_log_mass_msun_u((key ricemath_agn::HostScaling::by_key); ; host_property) => scaling::host_log_mass_msun_u);
/// The `propagate` form of `host_log_mass_msun` (scaling), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
export_propagate!(rm_agn_host_log_mass_msun_propagate((key ricemath_agn::HostScaling::by_key); ) => scaling::host_log_mass_msun_propagate);
/// The `budget` form of `host_log_mass_msun` (scaling), with the three parts of the uncertainty. The first argument is a calibration set, by key.
export_budget!(rm_agn_host_log_mass_msun_budget((key ricemath_agn::HostScaling::by_key); ; host_property) => scaling::host_log_mass_msun_budget);
/// The `u` form of `sphere_of_influence_radius_pc` (scaling), with the standard deviation and the warning.
export_u!(rm_agn_sphere_of_influence_radius_pc_u(settings; ; mass_msun, velocity_dispersion_km_s) => scaling::sphere_of_influence_radius_pc_u);
/// The `propagate` form of `sphere_of_influence_radius_pc` (scaling), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_sphere_of_influence_radius_pc_propagate(settings; ) => scaling::sphere_of_influence_radius_pc_propagate);
/// The `u` form of `sphere_of_influence_angle_arcsec` (scaling), with the standard deviation and the warning.
export_u!(rm_agn_sphere_of_influence_angle_arcsec_u(settings; ; mass_msun, velocity_dispersion_km_s, distance_mpc) => scaling::sphere_of_influence_angle_arcsec_u);
/// The `propagate` form of `sphere_of_influence_angle_arcsec` (scaling), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_sphere_of_influence_angle_arcsec_propagate(settings; ) => scaling::sphere_of_influence_angle_arcsec_propagate);

// ---- virial ----

/// The `u` form of `rest_frame_lag_days` (virial), with the standard deviation and the warning.
export_u!(rm_agn_rest_frame_lag_days_u(none; ; lag_observed_days, redshift) => virial::rest_frame_lag_days_u);
/// The `propagate` form of `rest_frame_lag_days` (virial), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_rest_frame_lag_days_propagate(none; ) => virial::rest_frame_lag_days_propagate);
/// The `u` form of `virial_product_msun` (virial), with the standard deviation and the warning.
export_u!(rm_agn_virial_product_msun_u(settings; ; lag_days, line_width_km_s) => virial::virial_product_msun_u);
/// The `propagate` form of `virial_product_msun` (virial), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_virial_product_msun_propagate(settings; ) => virial::virial_product_msun_propagate);
/// The `u` form of `reverberation_log_mass_msun` (virial), with the standard deviation and the warning. Enums: `width_kind` is `RM_AGN_WIDTH_*`.
export_u!(rm_agn_reverberation_log_mass_msun_u(settings; width_kind => width_of; lag_days, line_width_km_s) => virial::reverberation_log_mass_msun_u);
/// The `propagate` form of `reverberation_log_mass_msun` (virial), with the gradient; the correlation matrix is row by row, null for none. Enums: `width_kind` is `RM_AGN_WIDTH_*`.
export_propagate!(rm_agn_reverberation_log_mass_msun_propagate(settings; width_kind => width_of) => virial::reverberation_log_mass_msun_propagate);
/// The `u` form of `virial_log_mass_msun` (virial), with the standard deviation and the warning. The first argument is a calibration set, by key.
export_u!(rm_agn_virial_log_mass_msun_u((key ricemath_agn::VirialCalibration::by_key); ; line_width_km_s, luminosity_erg_s) => virial::virial_log_mass_msun_u);
/// The `propagate` form of `virial_log_mass_msun` (virial), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
export_propagate!(rm_agn_virial_log_mass_msun_propagate((key ricemath_agn::VirialCalibration::by_key); ) => virial::virial_log_mass_msun_propagate);
/// The `budget` form of `virial_log_mass_msun` (virial), with the three parts of the uncertainty. The first argument is a calibration set, by key.
export_budget!(rm_agn_virial_log_mass_msun_budget((key ricemath_agn::VirialCalibration::by_key); ; line_width_km_s, luminosity_erg_s) => virial::virial_log_mass_msun_budget);
/// The `u` form of `single_epoch_log_mass_msun` (virial), with the standard deviation and the warning. Enums: `line` is `RM_AGN_LINE_*`.
export_u!(rm_agn_single_epoch_log_mass_msun_u(settings; line => line_of; line_width_km_s, luminosity_erg_s) => virial::single_epoch_log_mass_msun_u);
/// The `propagate` form of `single_epoch_log_mass_msun` (virial), with the gradient; the correlation matrix is row by row, null for none. Enums: `line` is `RM_AGN_LINE_*`.
export_propagate!(rm_agn_single_epoch_log_mass_msun_propagate(settings; line => line_of) => virial::single_epoch_log_mass_msun_propagate);
/// The `budget` form of `single_epoch_log_mass_msun` (virial), with the three parts of the uncertainty. Enums: `line` is `RM_AGN_LINE_*`.
export_budget!(rm_agn_single_epoch_log_mass_msun_budget(settings; line => line_of; line_width_km_s, luminosity_erg_s) => virial::single_epoch_log_mass_msun_budget);
/// The `u` form of `radius_luminosity_log_radius_light_days` (virial), with the standard deviation and the warning. The first argument is a calibration set, by key.
export_u!(rm_agn_radius_luminosity_log_radius_light_days_u((key ricemath_agn::RadiusLuminosity::by_key); ; luminosity_erg_s) => virial::radius_luminosity_log_radius_light_days_u);
/// The `propagate` form of `radius_luminosity_log_radius_light_days` (virial), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
export_propagate!(rm_agn_radius_luminosity_log_radius_light_days_propagate((key ricemath_agn::RadiusLuminosity::by_key); ) => virial::radius_luminosity_log_radius_light_days_propagate);
/// The `budget` form of `radius_luminosity_log_radius_light_days` (virial), with the three parts of the uncertainty. The first argument is a calibration set, by key.
export_budget!(rm_agn_radius_luminosity_log_radius_light_days_budget((key ricemath_agn::RadiusLuminosity::by_key); ; luminosity_erg_s) => virial::radius_luminosity_log_radius_light_days_budget);
/// The `u` form of `hbeta_log_radius_light_days` (virial), with the standard deviation and the warning.
export_u!(rm_agn_hbeta_log_radius_light_days_u(settings; ; luminosity_5100_erg_s) => virial::hbeta_log_radius_light_days_u);
/// The `propagate` form of `hbeta_log_radius_light_days` (virial), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_hbeta_log_radius_light_days_propagate(settings; ) => virial::hbeta_log_radius_light_days_propagate);
/// The `budget` form of `hbeta_log_radius_light_days` (virial), with the three parts of the uncertainty.
export_budget!(rm_agn_hbeta_log_radius_light_days_budget(settings; ; luminosity_5100_erg_s) => virial::hbeta_log_radius_light_days_budget);

// ---- xray ----

/// The `u` form of `power_law_band_ratio` (xray), with the standard deviation and the warning.
export_u!(rm_agn_power_law_band_ratio_u(none; ; photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev) => xray::power_law_band_ratio_u);
/// The `propagate` form of `power_law_band_ratio` (xray), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_power_law_band_ratio_propagate(none; ) => xray::power_law_band_ratio_propagate);
/// The `u` form of `xray_luminosity_erg_s` (xray), with the standard deviation and the warning.
export_u!(rm_agn_xray_luminosity_erg_s_u(settings; ; flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index) => xray::xray_luminosity_erg_s_u);
/// The `propagate` form of `xray_luminosity_erg_s` (xray), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_xray_luminosity_erg_s_propagate(settings; ) => xray::xray_luminosity_erg_s_propagate);
/// The `u` form of `log_luminosity_2_10_kev_from_mir_erg_s` (xray), with the standard deviation and the warning.
export_u!(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_u(settings; ; x) => xray::log_luminosity_2_10_kev_from_mir_erg_s_u);
/// The `propagate` form of `log_luminosity_2_10_kev_from_mir_erg_s` (xray), with the gradient; the correlation matrix is row by row, null for none.
export_propagate!(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_propagate(settings; ) => xray::log_luminosity_2_10_kev_from_mir_erg_s_propagate);
