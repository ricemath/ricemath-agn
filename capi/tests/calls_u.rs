//! GENERATED case list from the table of `capi/src/calls_u.rs`; the macros are the only logic.
//! Each `_u`, `_propagate` and `_budget` export gives the bits of the Rust call on the rows of the reference
//! files of `tests/data/`; an exact input gives the value of the plain call.
#![expect(
    clippy::indexing_slicing,
    clippy::undocumented_unsafe_blocks,
    clippy::cognitive_complexity,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]
#![expect(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    unused_imports,
    unsafe_code,
    reason = "numeric code: the form of the formula"
)]
mod common;
use common::*;
use ricemath_agn::bolometric::ContinuumBand;
use ricemath_agn::settings::{DensityDoublet, GasMassLine};
use ricemath_agn::virial::{BroadLine, LineWidthKind};
use ricemath_agn::{
    ConstantCorrection, HostScaling, LogLinearRelation, Measured, PowerLawCorrection,
    RadiusLuminosity, Settings, VirialCalibration,
};
use ricemath_agn::{bolometric, diagnostics, eddington, lf, outflow, radio, scaling, virial, xray};
use ricemath_agn_capi::calls::*;
use ricemath_agn_capi::calls_more::*;
use ricemath_agn_capi::calls_u::*;

/// The rows of one function with the inputs cut to `n` numbers; `skip` drops a row with a wrong key.
fn cases(
    function: &str,
    n: usize,
    skip: impl Fn(&str) -> bool,
) -> Vec<(Vec<String>, Vec<f64>, Vec<f64>)> {
    let mut out = Vec::new();
    for f in rows_of(function) {
        let a = nums(&f[2]);
        let a = if a.len() == 8 && f[1] == "-" {
            a[..n].to_vec()
        } else {
            a
        };
        if a.len() != n || skip(&f[1]) {
            continue;
        }
        let s = a.iter().map(|v| 0.01 * v.abs() + 0.001).collect();
        out.push((f, a, s));
    }
    out
}

/// `_u`, `_propagate` and the exact input against the plain call, for each row and enum value.
macro_rules! replay {
    ($f:ident $a:ident $s:ident $e:ident $v:ident; $name:literal, $n:literal, [$($i:tt)+], $evl:expr, $skip:expr,
     lead_r = [$($lr:tt)*], enum_r = [$($er:tt)*], lead_c = [$($lc:tt)*], enum_c = [$($ec:tt)*],
     c = ($cu:ident, $cp:ident), r = ($ru:path, $rp:path), plain = $pn:ident) => {{
        let $v = $evl;
        let mut n = 0;
        for ($f, $a, $s) in cases($name, $n, $skip) {
            for $e in 0..$v.len() {
                let what = format!("{} {} {}", $name, $f[0..3].join(" "), $e);
                let (st, o, d) = run_u(|o, d| unsafe { $cu($($lc)* $($ec)* $(meas($a[$i], $s[$i]),)+ o, d) });
                n += usize::from(cmp_u($ru($($lr)* $($er)* $(Measured::new($a[$i], $s[$i]).unwrap()),+), st, &o, &d, &what));
                let (st, o, g, d) = run_p::<$n>(|o, g, d| unsafe { $cp($($lc)* $($ec)* $a.as_ptr(), $s.as_ptr(), core::ptr::null(), o, g, d) });
                cmp_p($rp($($lr)* $($er)* &[$($a[$i]),+], &[$($s[$i]),+], None), st, &o, &g, &d, &what);
                let (st, o, d) = run_u(|o, d| unsafe { $cu($($lc)* $($ec)* $(meas($a[$i], 0.0),)+ o, d) });
                let (pst, pv) = run_f(|v, d| unsafe { $pn($($lc)* $($ec)* $($a[$i],)+ v, d) });
                assert_eq!(st, pst, "{what}: exact status");
                if st == 0 { assert_eq!(o.value.to_bits(), pv.to_bits(), "{what}: exact value"); }
                let _ = d;
            }
        }
        assert!(n > 0, "no reference row replayed for {}", $name);
    }};
}

/// `_budget` against the Rust call, for each row and enum value.
macro_rules! replay_budget {
    ($f:ident $a:ident $s:ident $e:ident $v:ident; $name:literal, $n:literal, [$($i:tt)+], $evl:expr, $skip:expr,
     lead_r = [$($lr:tt)*], enum_r = [$($er:tt)*], lead_c = [$($lc:tt)*], enum_c = [$($ec:tt)*],
     c = $cb:ident, r = $rb:path) => {{
        let $v = $evl;
        for ($f, $a, $s) in cases($name, $n, $skip) {
            for $e in 0..$v.len() {
                let what = format!("{} {} {}", $name, $f[0..3].join(" "), $e);
                let (st, o, d) = run_b(|o, d| unsafe { $cb($($lc)* $($ec)* $(meas($a[$i], $s[$i]),)+ o, d) });
                cmp_b($rb($($lr)* $($er)* $(Measured::new($a[$i], $s[$i]).unwrap()),+), st, &o, &d, &what);
            }
        }
    }};
}

#[test]
fn replay_of_the_reference_rows_gives_the_bits_of_the_rust_calls() {
    let sd = &Settings::DEFAULT;
    replay!(f a s e ev; "bolometric_luminosity_constant_erg_s", 1, [0], [()], |k| ricemath_agn::ConstantCorrection::by_key(k).is_none(), lead_r = [&ricemath_agn::ConstantCorrection::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = (rm_agn_bolometric_luminosity_constant_erg_s_u, rm_agn_bolometric_luminosity_constant_erg_s_propagate), r = (bolometric::bolometric_luminosity_constant_erg_s_u, bolometric::bolometric_luminosity_constant_erg_s_propagate), plain = rm_agn_bolometric_luminosity_constant_erg_s);
    replay_budget!(f a s e ev; "bolometric_luminosity_constant_erg_s", 1, [0], [()], |k| ricemath_agn::ConstantCorrection::by_key(k).is_none(), lead_r = [&ricemath_agn::ConstantCorrection::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = rm_agn_bolometric_luminosity_constant_erg_s_budget, r = bolometric::bolometric_luminosity_constant_erg_s_budget);
    replay!(f a s e ev; "bolometric_luminosity_power_law_erg_s", 1, [0], [()], |k| ricemath_agn::PowerLawCorrection::by_key(k).is_none(), lead_r = [&ricemath_agn::PowerLawCorrection::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = (rm_agn_bolometric_luminosity_power_law_erg_s_u, rm_agn_bolometric_luminosity_power_law_erg_s_propagate), r = (bolometric::bolometric_luminosity_power_law_erg_s_u, bolometric::bolometric_luminosity_power_law_erg_s_propagate), plain = rm_agn_bolometric_luminosity_power_law_erg_s);
    replay!(f a s e ev; "xray_bolometric_correction", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_xray_bolometric_correction_u, rm_agn_xray_bolometric_correction_propagate), r = (bolometric::xray_bolometric_correction_u, bolometric::xray_bolometric_correction_propagate), plain = rm_agn_xray_bolometric_correction_with);
    replay_budget!(f a s e ev; "xray_bolometric_correction", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = rm_agn_xray_bolometric_correction_budget, r = bolometric::xray_bolometric_correction_budget);
    replay!(f a s e ev; "bolometric_luminosity_xray_erg_s", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_bolometric_luminosity_xray_erg_s_u, rm_agn_bolometric_luminosity_xray_erg_s_propagate), r = (bolometric::bolometric_luminosity_xray_erg_s_u, bolometric::bolometric_luminosity_xray_erg_s_propagate), plain = rm_agn_bolometric_luminosity_xray_erg_s_with);
    replay_budget!(f a s e ev; "bolometric_luminosity_xray_erg_s", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = rm_agn_bolometric_luminosity_xray_erg_s_budget, r = bolometric::bolometric_luminosity_xray_erg_s_budget);
    replay!(f a s e ev; "alpha_ox", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_alpha_ox_u, rm_agn_alpha_ox_propagate), r = (bolometric::alpha_ox_u, bolometric::alpha_ox_propagate), plain = rm_agn_alpha_ox_with);
    replay!(f a s e ev; "bolometric_luminosity_continuum_erg_s", 1, [0], [ContinuumBand::Angstrom5100, ContinuumBand::Angstrom3000, ContinuumBand::Angstrom1350], |_| false, lead_r = [sd,], enum_r = [ev[e],], lead_c = [sp(sd),], enum_c = [e as i32,], c = (rm_agn_bolometric_luminosity_continuum_erg_s_u, rm_agn_bolometric_luminosity_continuum_erg_s_propagate), r = (bolometric::bolometric_luminosity_continuum_erg_s_u, bolometric::bolometric_luminosity_continuum_erg_s_propagate), plain = rm_agn_bolometric_luminosity_continuum_erg_s_with);
    replay!(f a s e ev; "log_luminosity_2_kev_erg_s_hz", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_log_luminosity_2_kev_erg_s_hz_u, rm_agn_log_luminosity_2_kev_erg_s_hz_propagate), r = (bolometric::log_luminosity_2_kev_erg_s_hz_u, bolometric::log_luminosity_2_kev_erg_s_hz_propagate), plain = rm_agn_log_luminosity_2_kev_erg_s_hz_with);
    replay_budget!(f a s e ev; "log_luminosity_2_kev_erg_s_hz", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = rm_agn_log_luminosity_2_kev_erg_s_hz_budget, r = bolometric::log_luminosity_2_kev_erg_s_hz_budget);
    replay!(f a s e ev; "alpha_ox_expected", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_alpha_ox_expected_u, rm_agn_alpha_ox_expected_propagate), r = (bolometric::alpha_ox_expected_u, bolometric::alpha_ox_expected_propagate), plain = rm_agn_alpha_ox_expected_with);
    replay!(f a s e ev; "demarcation_log_ratio", 1, [0], [()], str::is_empty, lead_r = [&curve(&f[1]),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = (rm_agn_demarcation_log_ratio_u, rm_agn_demarcation_log_ratio_propagate), r = (diagnostics::demarcation_log_ratio_u, diagnostics::demarcation_log_ratio_propagate), plain = rm_agn_demarcation_log_ratio);
    replay!(f a s e ev; "demarcation_excess_dex", 2, [0 1], [()], str::is_empty, lead_r = [&curve(&f[1]),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = (rm_agn_demarcation_excess_dex_u, rm_agn_demarcation_excess_dex_propagate), r = (diagnostics::demarcation_excess_dex_u, diagnostics::demarcation_excess_dex_propagate), plain = rm_agn_demarcation_excess_dex);
    replay!(f a s e ev; "electron_density_cm3", 1, [0], [DensityDoublet::Sii, DensityDoublet::Oii], |_| false, lead_r = [sd,], enum_r = [ev[e],], lead_c = [sp(sd),], enum_c = [e as i32,], c = (rm_agn_electron_density_cm3_u, rm_agn_electron_density_cm3_propagate), r = (diagnostics::electron_density_cm3_u, diagnostics::electron_density_cm3_propagate), plain = rm_agn_electron_density_cm3_with);
    replay!(f a s e ev; "electron_temperature_oiii_k", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_electron_temperature_oiii_k_u, rm_agn_electron_temperature_oiii_k_propagate), r = (diagnostics::electron_temperature_oiii_k_u, diagnostics::electron_temperature_oiii_k_propagate), plain = rm_agn_electron_temperature_oiii_k_with);
    replay!(f a s e ev; "eddington_luminosity_erg_s", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_eddington_luminosity_erg_s_u, rm_agn_eddington_luminosity_erg_s_propagate), r = (eddington::eddington_luminosity_erg_s_u, eddington::eddington_luminosity_erg_s_propagate), plain = rm_agn_eddington_luminosity_erg_s_with);
    replay!(f a s e ev; "eddington_luminosity_opacity_erg_s", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_eddington_luminosity_opacity_erg_s_u, rm_agn_eddington_luminosity_opacity_erg_s_propagate), r = (eddington::eddington_luminosity_opacity_erg_s_u, eddington::eddington_luminosity_opacity_erg_s_propagate), plain = rm_agn_eddington_luminosity_opacity_erg_s_with);
    replay!(f a s e ev; "electron_scattering_opacity_cm2_g", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_electron_scattering_opacity_cm2_g_u, rm_agn_electron_scattering_opacity_cm2_g_propagate), r = (eddington::electron_scattering_opacity_cm2_g_u, eddington::electron_scattering_opacity_cm2_g_propagate), plain = rm_agn_electron_scattering_opacity_cm2_g_with);
    replay!(f a s e ev; "eddington_ratio", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_eddington_ratio_u, rm_agn_eddington_ratio_propagate), r = (eddington::eddington_ratio_u, eddington::eddington_ratio_propagate), plain = rm_agn_eddington_ratio_with);
    replay!(f a s e ev; "accretion_rate_msun_yr", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_accretion_rate_msun_yr_u, rm_agn_accretion_rate_msun_yr_propagate), r = (eddington::accretion_rate_msun_yr_u, eddington::accretion_rate_msun_yr_propagate), plain = rm_agn_accretion_rate_msun_yr_with);
    replay!(f a s e ev; "eddington_accretion_rate_msun_yr", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_eddington_accretion_rate_msun_yr_u, rm_agn_eddington_accretion_rate_msun_yr_propagate), r = (eddington::eddington_accretion_rate_msun_yr_u, eddington::eddington_accretion_rate_msun_yr_propagate), plain = rm_agn_eddington_accretion_rate_msun_yr_with);
    replay!(f a s e ev; "salpeter_time_yr", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_salpeter_time_yr_u, rm_agn_salpeter_time_yr_propagate), r = (eddington::salpeter_time_yr_u, eddington::salpeter_time_yr_propagate), plain = rm_agn_salpeter_time_yr_with);
    replay!(f a s e ev; "mass_after_growth_msun", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_mass_after_growth_msun_u, rm_agn_mass_after_growth_msun_propagate), r = (eddington::mass_after_growth_msun_u, eddington::mass_after_growth_msun_propagate), plain = rm_agn_mass_after_growth_msun_with);
    replay!(f a s e ev; "accretion_rate_thin_disc_msun_yr", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_accretion_rate_thin_disc_msun_yr_u, rm_agn_accretion_rate_thin_disc_msun_yr_propagate), r = (eddington::accretion_rate_thin_disc_msun_yr_u, eddington::accretion_rate_thin_disc_msun_yr_propagate), plain = rm_agn_accretion_rate_thin_disc_msun_yr_with);
    replay_budget!(f a s e ev; "accretion_rate_thin_disc_msun_yr", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = rm_agn_accretion_rate_thin_disc_msun_yr_budget, r = eddington::accretion_rate_thin_disc_msun_yr_budget);
    replay!(f a s e ev; "dimensionless_accretion_rate_thin_disc", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_dimensionless_accretion_rate_thin_disc_u, rm_agn_dimensionless_accretion_rate_thin_disc_propagate), r = (eddington::dimensionless_accretion_rate_thin_disc_u, eddington::dimensionless_accretion_rate_thin_disc_propagate), plain = rm_agn_dimensionless_accretion_rate_thin_disc_with);
    replay_budget!(f a s e ev; "dimensionless_accretion_rate_thin_disc", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = rm_agn_dimensionless_accretion_rate_thin_disc_budget, r = eddington::dimensionless_accretion_rate_thin_disc_budget);
    replay!(f a s e ev; "double_power_law_per_dex", 5, [0 1 2 3 4], [()], |_| false, lead_r = [], enum_r = [], lead_c = [], enum_c = [], c = (rm_agn_double_power_law_per_dex_u, rm_agn_double_power_law_per_dex_propagate), r = (lf::double_power_law_per_dex_u, lf::double_power_law_per_dex_propagate), plain = rm_agn_double_power_law_per_dex);
    replay!(f a s e ev; "double_power_law_per_mag", 5, [0 1 2 3 4], [()], |_| false, lead_r = [], enum_r = [], lead_c = [], enum_c = [], c = (rm_agn_double_power_law_per_mag_u, rm_agn_double_power_law_per_mag_propagate), r = (lf::double_power_law_per_mag_u, lf::double_power_law_per_mag_propagate), plain = rm_agn_double_power_law_per_mag);
    replay!(f a s e ev; "bolometric_lf_per_dex_mpc3", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_bolometric_lf_per_dex_mpc3_u, rm_agn_bolometric_lf_per_dex_mpc3_propagate), r = (lf::bolometric_lf_per_dex_mpc3_u, lf::bolometric_lf_per_dex_mpc3_propagate), plain = rm_agn_bolometric_lf_per_dex_mpc3_with);
    replay!(f a s e ev; "xray_lf_per_dex_mpc3", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_xray_lf_per_dex_mpc3_u, rm_agn_xray_lf_per_dex_mpc3_propagate), r = (lf::xray_lf_per_dex_mpc3_u, lf::xray_lf_per_dex_mpc3_propagate), plain = rm_agn_xray_lf_per_dex_mpc3_with);
    replay!(f a s e ev; "outflow_max_velocity_km_s", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_outflow_max_velocity_km_s_u, rm_agn_outflow_max_velocity_km_s_propagate), r = (outflow::outflow_max_velocity_km_s_u, outflow::outflow_max_velocity_km_s_propagate), plain = rm_agn_outflow_max_velocity_km_s_with);
    replay!(f a s e ev; "ionised_gas_mass_balmer_msun", 2, [0 1], [GasMassLine::Hbeta, GasMassLine::Halpha, GasMassLine::Oiii5007], |_| false, lead_r = [sd,], enum_r = [ev[e],], lead_c = [sp(sd),], enum_c = [e as i32,], c = (rm_agn_ionised_gas_mass_balmer_msun_u, rm_agn_ionised_gas_mass_balmer_msun_propagate), r = (outflow::ionised_gas_mass_balmer_msun_u, outflow::ionised_gas_mass_balmer_msun_propagate), plain = rm_agn_ionised_gas_mass_balmer_msun_with);
    replay!(f a s e ev; "ionised_gas_mass_oiii_msun", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_ionised_gas_mass_oiii_msun_u, rm_agn_ionised_gas_mass_oiii_msun_propagate), r = (outflow::ionised_gas_mass_oiii_msun_u, outflow::ionised_gas_mass_oiii_msun_propagate), plain = rm_agn_ionised_gas_mass_oiii_msun_with);
    replay!(f a s e ev; "mass_outflow_rate_msun_yr", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_mass_outflow_rate_msun_yr_u, rm_agn_mass_outflow_rate_msun_yr_propagate), r = (outflow::mass_outflow_rate_msun_yr_u, outflow::mass_outflow_rate_msun_yr_propagate), plain = rm_agn_mass_outflow_rate_msun_yr_with);
    replay!(f a s e ev; "outflow_kinetic_power_erg_s", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_outflow_kinetic_power_erg_s_u, rm_agn_outflow_kinetic_power_erg_s_propagate), r = (outflow::outflow_kinetic_power_erg_s_u, outflow::outflow_kinetic_power_erg_s_propagate), plain = rm_agn_outflow_kinetic_power_erg_s_with);
    replay!(f a s e ev; "outflow_momentum_rate_dyn", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_outflow_momentum_rate_dyn_u, rm_agn_outflow_momentum_rate_dyn_propagate), r = (outflow::outflow_momentum_rate_dyn_u, outflow::outflow_momentum_rate_dyn_propagate), plain = rm_agn_outflow_momentum_rate_dyn_with);
    replay!(f a s e ev; "radio_luminosity_w_hz", 4, [0 1 2 3], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_radio_luminosity_w_hz_u, rm_agn_radio_luminosity_w_hz_propagate), r = (radio::radio_luminosity_w_hz_u, radio::radio_luminosity_w_hz_propagate), plain = rm_agn_radio_luminosity_w_hz_with);
    replay!(f a s e ev; "radio_loudness", 5, [0 1 2 3 4], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_radio_loudness_u, rm_agn_radio_loudness_propagate), r = (radio::radio_loudness_u, radio::radio_loudness_propagate), plain = rm_agn_radio_loudness_with);
    replay!(f a s e ev; "log_radio_core_luminosity_erg_s", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_log_radio_core_luminosity_erg_s_u, rm_agn_log_radio_core_luminosity_erg_s_propagate), r = (radio::log_radio_core_luminosity_erg_s_u, radio::log_radio_core_luminosity_erg_s_propagate), plain = rm_agn_log_radio_core_luminosity_erg_s_with);
    replay_budget!(f a s e ev; "log_radio_core_luminosity_erg_s", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = rm_agn_log_radio_core_luminosity_erg_s_budget, r = radio::log_radio_core_luminosity_erg_s_budget);
    replay!(f a s e ev; "log_mass_msun_from_fundamental_plane", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_log_mass_msun_from_fundamental_plane_u, rm_agn_log_mass_msun_from_fundamental_plane_propagate), r = (radio::log_mass_msun_from_fundamental_plane_u, radio::log_mass_msun_from_fundamental_plane_propagate), plain = rm_agn_log_mass_msun_from_fundamental_plane_with);
    replay_budget!(f a s e ev; "log_mass_msun_from_fundamental_plane", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = rm_agn_log_mass_msun_from_fundamental_plane_budget, r = radio::log_mass_msun_from_fundamental_plane_budget);
    replay!(f a s e ev; "log_cavity_power_erg_s", 1, [0], [()], |k| ricemath_agn::LogLinearRelation::by_key(k).is_none(), lead_r = [&ricemath_agn::LogLinearRelation::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = (rm_agn_log_cavity_power_erg_s_u, rm_agn_log_cavity_power_erg_s_propagate), r = (radio::log_cavity_power_erg_s_u, radio::log_cavity_power_erg_s_propagate), plain = rm_agn_log_cavity_power_erg_s);
    replay_budget!(f a s e ev; "log_cavity_power_erg_s", 1, [0], [()], |k| ricemath_agn::LogLinearRelation::by_key(k).is_none(), lead_r = [&ricemath_agn::LogLinearRelation::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = rm_agn_log_cavity_power_erg_s_budget, r = radio::log_cavity_power_erg_s_budget);
    replay!(f a s e ev; "host_log_mass_msun", 1, [0], [()], |k| ricemath_agn::HostScaling::by_key(k).is_none(), lead_r = [&ricemath_agn::HostScaling::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = (rm_agn_host_log_mass_msun_u, rm_agn_host_log_mass_msun_propagate), r = (scaling::host_log_mass_msun_u, scaling::host_log_mass_msun_propagate), plain = rm_agn_host_log_mass_msun);
    replay_budget!(f a s e ev; "host_log_mass_msun", 1, [0], [()], |k| ricemath_agn::HostScaling::by_key(k).is_none(), lead_r = [&ricemath_agn::HostScaling::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = rm_agn_host_log_mass_msun_budget, r = scaling::host_log_mass_msun_budget);
    replay!(f a s e ev; "sphere_of_influence_radius_pc", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_sphere_of_influence_radius_pc_u, rm_agn_sphere_of_influence_radius_pc_propagate), r = (scaling::sphere_of_influence_radius_pc_u, scaling::sphere_of_influence_radius_pc_propagate), plain = rm_agn_sphere_of_influence_radius_pc_with);
    replay!(f a s e ev; "sphere_of_influence_angle_arcsec", 3, [0 1 2], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_sphere_of_influence_angle_arcsec_u, rm_agn_sphere_of_influence_angle_arcsec_propagate), r = (scaling::sphere_of_influence_angle_arcsec_u, scaling::sphere_of_influence_angle_arcsec_propagate), plain = rm_agn_sphere_of_influence_angle_arcsec_with);
    replay!(f a s e ev; "rest_frame_lag_days", 2, [0 1], [()], |_| false, lead_r = [], enum_r = [], lead_c = [], enum_c = [], c = (rm_agn_rest_frame_lag_days_u, rm_agn_rest_frame_lag_days_propagate), r = (virial::rest_frame_lag_days_u, virial::rest_frame_lag_days_propagate), plain = rm_agn_rest_frame_lag_days);
    replay!(f a s e ev; "virial_product_msun", 2, [0 1], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_virial_product_msun_u, rm_agn_virial_product_msun_propagate), r = (virial::virial_product_msun_u, virial::virial_product_msun_propagate), plain = rm_agn_virial_product_msun_with);
    replay!(f a s e ev; "reverberation_log_mass_msun", 2, [0 1], [LineWidthKind::Fwhm, LineWidthKind::LineDispersion], |_| false, lead_r = [sd,], enum_r = [ev[e],], lead_c = [sp(sd),], enum_c = [e as i32,], c = (rm_agn_reverberation_log_mass_msun_u, rm_agn_reverberation_log_mass_msun_propagate), r = (virial::reverberation_log_mass_msun_u, virial::reverberation_log_mass_msun_propagate), plain = rm_agn_reverberation_log_mass_msun_with);
    replay!(f a s e ev; "virial_log_mass_msun", 2, [0 1], [()], |k| ricemath_agn::VirialCalibration::by_key(k).is_none(), lead_r = [&ricemath_agn::VirialCalibration::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = (rm_agn_virial_log_mass_msun_u, rm_agn_virial_log_mass_msun_propagate), r = (virial::virial_log_mass_msun_u, virial::virial_log_mass_msun_propagate), plain = rm_agn_virial_log_mass_msun);
    replay_budget!(f a s e ev; "virial_log_mass_msun", 2, [0 1], [()], |k| ricemath_agn::VirialCalibration::by_key(k).is_none(), lead_r = [&ricemath_agn::VirialCalibration::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = rm_agn_virial_log_mass_msun_budget, r = virial::virial_log_mass_msun_budget);
    replay!(f a s e ev; "single_epoch_log_mass_msun", 2, [0 1], [BroadLine::HAlpha, BroadLine::HBeta, BroadLine::MgII, BroadLine::CIV], |_| false, lead_r = [sd,], enum_r = [ev[e],], lead_c = [sp(sd),], enum_c = [e as i32,], c = (rm_agn_single_epoch_log_mass_msun_u, rm_agn_single_epoch_log_mass_msun_propagate), r = (virial::single_epoch_log_mass_msun_u, virial::single_epoch_log_mass_msun_propagate), plain = rm_agn_single_epoch_log_mass_msun_with);
    replay_budget!(f a s e ev; "single_epoch_log_mass_msun", 2, [0 1], [BroadLine::HAlpha, BroadLine::HBeta, BroadLine::MgII, BroadLine::CIV], |_| false, lead_r = [sd,], enum_r = [ev[e],], lead_c = [sp(sd),], enum_c = [e as i32,], c = rm_agn_single_epoch_log_mass_msun_budget, r = virial::single_epoch_log_mass_msun_budget);
    replay!(f a s e ev; "radius_luminosity_log_radius_light_days", 1, [0], [()], |k| ricemath_agn::RadiusLuminosity::by_key(k).is_none(), lead_r = [&ricemath_agn::RadiusLuminosity::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = (rm_agn_radius_luminosity_log_radius_light_days_u, rm_agn_radius_luminosity_log_radius_light_days_propagate), r = (virial::radius_luminosity_log_radius_light_days_u, virial::radius_luminosity_log_radius_light_days_propagate), plain = rm_agn_radius_luminosity_log_radius_light_days);
    replay_budget!(f a s e ev; "radius_luminosity_log_radius_light_days", 1, [0], [()], |k| ricemath_agn::RadiusLuminosity::by_key(k).is_none(), lead_r = [&ricemath_agn::RadiusLuminosity::by_key(&f[1]).unwrap(),], enum_r = [], lead_c = [f[1].as_ptr().cast(), f[1].len(),], enum_c = [], c = rm_agn_radius_luminosity_log_radius_light_days_budget, r = virial::radius_luminosity_log_radius_light_days_budget);
    replay!(f a s e ev; "hbeta_log_radius_light_days", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_hbeta_log_radius_light_days_u, rm_agn_hbeta_log_radius_light_days_propagate), r = (virial::hbeta_log_radius_light_days_u, virial::hbeta_log_radius_light_days_propagate), plain = rm_agn_hbeta_log_radius_light_days_with);
    replay_budget!(f a s e ev; "hbeta_log_radius_light_days", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = rm_agn_hbeta_log_radius_light_days_budget, r = virial::hbeta_log_radius_light_days_budget);
    replay!(f a s e ev; "power_law_band_ratio", 5, [0 1 2 3 4], [()], |_| false, lead_r = [], enum_r = [], lead_c = [], enum_c = [], c = (rm_agn_power_law_band_ratio_u, rm_agn_power_law_band_ratio_propagate), r = (xray::power_law_band_ratio_u, xray::power_law_band_ratio_propagate), plain = rm_agn_power_law_band_ratio);
    replay!(f a s e ev; "xray_luminosity_erg_s", 4, [0 1 2 3], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_xray_luminosity_erg_s_u, rm_agn_xray_luminosity_erg_s_propagate), r = (xray::xray_luminosity_erg_s_u, xray::xray_luminosity_erg_s_propagate), plain = rm_agn_xray_luminosity_erg_s_with);
    replay!(f a s e ev; "log_luminosity_2_10_kev_from_mir_erg_s", 1, [0], [()], |_| false, lead_r = [sd,], enum_r = [], lead_c = [sp(sd),], enum_c = [], c = (rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_u, rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_propagate), r = (xray::log_luminosity_2_10_kev_from_mir_erg_s_u, xray::log_luminosity_2_10_kev_from_mir_erg_s_propagate), plain = rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with);
}
