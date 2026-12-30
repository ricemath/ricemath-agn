//! The calls of the modules eddington, virial, bolometric, xray and radio through the C exports give the
//! bits of the Rust calls on the reference files of `tests/data/`; each function has an invalid input
//! that gives a status; a changed setting changes a `_with` result as in Rust.
#![expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::panic,
    clippy::undocumented_unsafe_blocks,
    clippy::float_cmp_const,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]
#![expect(
    unsafe_code,
    clippy::borrow_as_ptr,
    clippy::too_many_lines,
    reason = "numeric code: the form of the formula"
)]

use core::ffi::c_void;
use core::ptr;
use std::fs;

use ricemath_agn::bolometric::{self as b, ContinuumBand};
use ricemath_agn::virial::{self as v, LineWidthKind};
use ricemath_agn::{
    ConstantCorrection, Error, LogLinearRelation, Measured, PowerLawCorrection, RadiusLuminosity,
    Settings, VirialCalibration, eddington as ed, radio as r, xray as x,
};
use ricemath_agn_capi::calls::*;
use ricemath_agn_capi::settings::*;
use ricemath_agn_capi::status::*;
use ricemath_agn_capi::types::rm_agn_detail;

const SENTINEL: f64 = 12345.678;

fn run(f: impl FnOnce(*mut f64, *mut rm_agn_detail) -> i32) -> (i32, f64) {
    let mut out = SENTINEL;
    let mut d = rm_agn_detail::new(-1);
    let status = f(&mut out, &mut d);
    if status != RM_AGN_OK {
        assert_eq!(out, SENTINEL, "an error leaves the output unchanged");
        assert_eq!(d.kind, status, "the detail has the code");
    }
    (status, out)
}

fn sp(s: &Settings) -> *const c_void {
    ptr::from_ref(s).cast()
}

macro_rules! c {
    ($f:ident($($a:expr),*)) => { run(|o, d| unsafe { $f($($a,)* o, d) }) };
}
macro_rules! cw {
    ($f:ident($s:expr; $($a:expr),*)) => { run(|o, d| unsafe { $f(sp($s), $($a,)* o, d) }) };
}
macro_rules! ck {
    ($f:ident($k:expr; $($a:expr),*)) => {
        run(|o, d| unsafe { $f($k.as_ptr().cast(), $k.len(), $($a,)* o, d) })
    };
}

/// The Rust result and the C result must be the same: the same bits, or an error and a status.
fn same(rust: Result<f64, Error>, c: (i32, f64), what: &str) {
    match rust {
        Ok(value) => {
            assert_eq!(c.0, RM_AGN_OK, "{what}: status");
            assert_eq!(
                c.1.to_bits(),
                value.to_bits(),
                "{what}: bits {} {value}",
                c.1
            );
        }
        Err(_) => assert_ne!(c.0, RM_AGN_OK, "{what}: Rust gives an error"),
    }
}

fn nums(t: &str) -> Vec<f64> {
    t.split(';').map(|v| v.parse().unwrap()).collect()
}

fn read(name: &str) -> String {
    fs::read_to_string(format!(
        "{}/../tests/data/{name}.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn eddington_settings(text: &str) -> Settings {
    let v = nums(text);
    let mut s = Settings::DEFAULT;
    s.electron_mean_molecular_weight = Measured::new(v[0], 0.1).unwrap();
    s.radiative_efficiency = Measured::new(v[1], 0.02).unwrap();
    s.eddington_rate_efficiency = Measured::new(v[2], 0.03).unwrap();
    s
}

fn bolometric_settings(key: &str) -> Settings {
    let mut s = Settings::DEFAULT;
    if key.ends_with("_lx_general") {
        s.set_named("xray_correction_from_x", key).unwrap();
    } else if key.starts_with("duras20_kx_lbol") {
        s.set_named("xray_correction_from_bol", key).unwrap();
    } else if key.starts_with("lusso16") {
        s.set_named("lx_luv", key).unwrap();
    }
    s
}

fn xray_radio_settings(key: &str) -> Settings {
    let mut s = Settings::DEFAULT;
    match key {
        "asmus15_x_from_mir" => s.set_named("xray_mir", key).unwrap(),
        "cavagnolo10_14" | "cavagnolo10_200_400" => s.set_named("cavity_power_radio", key).unwrap(),
        _ => {}
    }
    s
}

fn band_of(key: &str) -> (ContinuumBand, i32) {
    match key.rsplit('_').next().unwrap() {
        "5100" => (ContinuumBand::Angstrom5100, RM_AGN_BAND_5100),
        "3000" => (ContinuumBand::Angstrom3000, RM_AGN_BAND_3000),
        _ => (ContinuumBand::Angstrom1350, RM_AGN_BAND_1350),
    }
}

/// Replays the plain call (with the default settings) and the `_with` call (with `s`).
fn replay_eddington(name: &str, s: &Settings, a: &[f64]) {
    let d = &Settings::DEFAULT;
    match name {
        "eddington_luminosity_erg_s" => {
            same(
                ed::eddington_luminosity_erg_s(a[0]),
                c!(rm_agn_eddington_luminosity_erg_s(a[0])),
                name,
            );
            same(
                ed::eddington_luminosity_erg_s_with(s, a[0]),
                cw!(rm_agn_eddington_luminosity_erg_s_with(s; a[0])),
                name,
            );
        }
        "eddington_luminosity_opacity_erg_s" => {
            same(
                ed::eddington_luminosity_opacity_erg_s(a[0], a[1]),
                c!(rm_agn_eddington_luminosity_opacity_erg_s(a[0], a[1])),
                name,
            );
            same(
                ed::eddington_luminosity_opacity_erg_s_with(s, a[0], a[1]),
                cw!(rm_agn_eddington_luminosity_opacity_erg_s_with(s; a[0], a[1])),
                name,
            );
        }
        "electron_scattering_opacity_cm2_g" => {
            same(
                ed::electron_scattering_opacity_cm2_g(a[0]),
                c!(rm_agn_electron_scattering_opacity_cm2_g(a[0])),
                name,
            );
            same(
                ed::electron_scattering_opacity_cm2_g_with(s, a[0]),
                cw!(rm_agn_electron_scattering_opacity_cm2_g_with(s; a[0])),
                name,
            );
        }
        "eddington_ratio" => {
            same(
                ed::eddington_ratio(a[0], a[1]),
                c!(rm_agn_eddington_ratio(a[0], a[1])),
                name,
            );
            same(
                ed::eddington_ratio_with(s, a[0], a[1]),
                cw!(rm_agn_eddington_ratio_with(s; a[0], a[1])),
                name,
            );
        }
        "accretion_rate_msun_yr" => {
            same(
                ed::accretion_rate_msun_yr(a[0]),
                c!(rm_agn_accretion_rate_msun_yr(a[0])),
                name,
            );
            same(
                ed::accretion_rate_msun_yr_with(s, a[0]),
                cw!(rm_agn_accretion_rate_msun_yr_with(s; a[0])),
                name,
            );
        }
        "eddington_accretion_rate_msun_yr" => {
            same(
                ed::eddington_accretion_rate_msun_yr(a[0]),
                c!(rm_agn_eddington_accretion_rate_msun_yr(a[0])),
                name,
            );
            same(
                ed::eddington_accretion_rate_msun_yr_with(s, a[0]),
                cw!(rm_agn_eddington_accretion_rate_msun_yr_with(s; a[0])),
                name,
            );
        }
        "salpeter_time_yr" => {
            same(
                ed::salpeter_time_yr(a[0]),
                c!(rm_agn_salpeter_time_yr(a[0])),
                name,
            );
            same(
                ed::salpeter_time_yr_with(s, a[0]),
                cw!(rm_agn_salpeter_time_yr_with(s; a[0])),
                name,
            );
        }
        "mass_after_growth_msun" => {
            same(
                ed::mass_after_growth_msun(a[0], a[1], a[2]),
                c!(rm_agn_mass_after_growth_msun(a[0], a[1], a[2])),
                name,
            );
            same(
                ed::mass_after_growth_msun_with(s, a[0], a[1], a[2]),
                cw!(rm_agn_mass_after_growth_msun_with(s; a[0], a[1], a[2])),
                name,
            );
        }
        other => panic!("unknown function {other}"),
    }
    let _ = d;
}

fn replay_virial(name: &str, key: &str, a: &[f64]) {
    let s = &Settings::DEFAULT;
    match name {
        "virial_product_msun" => {
            same(
                v::virial_product_msun(a[0], a[1]),
                c!(rm_agn_virial_product_msun(a[0], a[1])),
                name,
            );
            same(
                v::virial_product_msun_with(s, a[0], a[1]),
                cw!(rm_agn_virial_product_msun_with(s; a[0], a[1])),
                name,
            );
        }
        "reverberation_log_mass_msun" => {
            let (kind, code) = if key == "fwhm" {
                (LineWidthKind::Fwhm, RM_AGN_WIDTH_FWHM)
            } else {
                (LineWidthKind::LineDispersion, RM_AGN_WIDTH_LINE_DISPERSION)
            };
            same(
                v::reverberation_log_mass_msun(kind, a[0], a[1]),
                c!(rm_agn_reverberation_log_mass_msun(code, a[0], a[1])),
                name,
            );
            same(
                v::reverberation_log_mass_msun_with(s, kind, a[0], a[1]),
                cw!(rm_agn_reverberation_log_mass_msun_with(s; code, a[0], a[1])),
                name,
            );
        }
        "virial_log_mass_msun" => {
            let set = VirialCalibration::by_key(key).unwrap();
            same(
                v::virial_log_mass_msun(&set, a[0], a[1]),
                ck!(rm_agn_virial_log_mass_msun(key; a[0], a[1])),
                name,
            );
        }
        "radius_luminosity_log_radius_light_days" => {
            let set = RadiusLuminosity::by_key(key).unwrap();
            same(
                v::radius_luminosity_log_radius_light_days(&set, a[0]),
                ck!(rm_agn_radius_luminosity_log_radius_light_days(key; a[0])),
                name,
            );
        }
        other => panic!("unknown function {other}"),
    }
}

fn replay_bolometric(name: &str, key: &str, s: &Settings, a: &[f64]) {
    match name {
        "bolometric_luminosity_constant_erg_s" => {
            let set = ConstantCorrection::by_key(key).unwrap();
            same(
                b::bolometric_luminosity_constant_erg_s(&set, a[0]),
                ck!(rm_agn_bolometric_luminosity_constant_erg_s(key; a[0])),
                name,
            );
        }
        "bolometric_luminosity_power_law_erg_s" => {
            let set = PowerLawCorrection::by_key(key).unwrap();
            same(
                b::bolometric_luminosity_power_law_erg_s(&set, a[0]),
                ck!(rm_agn_bolometric_luminosity_power_law_erg_s(key; a[0])),
                name,
            );
        }
        "xray_bolometric_correction" => {
            same(
                b::xray_bolometric_correction(a[0]),
                c!(rm_agn_xray_bolometric_correction(a[0])),
                name,
            );
            same(
                b::xray_bolometric_correction_with(s, a[0]),
                cw!(rm_agn_xray_bolometric_correction_with(s; a[0])),
                name,
            );
        }
        "bolometric_luminosity_xray_erg_s" => {
            same(
                b::bolometric_luminosity_xray_erg_s(a[0]),
                c!(rm_agn_bolometric_luminosity_xray_erg_s(a[0])),
                name,
            );
            same(
                b::bolometric_luminosity_xray_erg_s_with(s, a[0]),
                cw!(rm_agn_bolometric_luminosity_xray_erg_s_with(s; a[0])),
                name,
            );
        }
        "bolometric_luminosity_continuum_erg_s" => {
            let (band, code) = band_of(key);
            same(
                b::bolometric_luminosity_continuum_erg_s(band, a[0]),
                c!(rm_agn_bolometric_luminosity_continuum_erg_s(code, a[0])),
                name,
            );
            same(
                b::bolometric_luminosity_continuum_erg_s_with(s, band, a[0]),
                cw!(rm_agn_bolometric_luminosity_continuum_erg_s_with(s; code, a[0])),
                name,
            );
        }
        "log_luminosity_2_kev_erg_s_hz" => {
            same(
                b::log_luminosity_2_kev_erg_s_hz(a[0]),
                c!(rm_agn_log_luminosity_2_kev_erg_s_hz(a[0])),
                name,
            );
            same(
                b::log_luminosity_2_kev_erg_s_hz_with(s, a[0]),
                cw!(rm_agn_log_luminosity_2_kev_erg_s_hz_with(s; a[0])),
                name,
            );
        }
        "alpha_ox_expected" => {
            same(
                b::alpha_ox_expected(a[0]),
                c!(rm_agn_alpha_ox_expected(a[0])),
                name,
            );
            same(
                b::alpha_ox_expected_with(s, a[0]),
                cw!(rm_agn_alpha_ox_expected_with(s; a[0])),
                name,
            );
        }
        "alpha_ox" => {
            same(
                b::alpha_ox(a[0], a[1]),
                c!(rm_agn_alpha_ox(a[0], a[1])),
                name,
            );
            same(
                b::alpha_ox_with(s, a[0], a[1]),
                cw!(rm_agn_alpha_ox_with(s; a[0], a[1])),
                name,
            );
        }
        other => panic!("unknown function {other}"),
    }
}

fn replay_xray_radio(name: &str, key: &str, s: &Settings, a: &[f64]) {
    match name {
        "power_law_band_ratio" => same(
            x::power_law_band_ratio(a[0], a[1], a[2], a[3], a[4]),
            c!(rm_agn_power_law_band_ratio(a[0], a[1], a[2], a[3], a[4])),
            name,
        ),
        "xray_luminosity_erg_s" => {
            same(
                x::xray_luminosity_erg_s(a[0], a[1], a[2], a[3]),
                c!(rm_agn_xray_luminosity_erg_s(a[0], a[1], a[2], a[3])),
                name,
            );
            same(
                x::xray_luminosity_erg_s_with(s, a[0], a[1], a[2], a[3]),
                cw!(rm_agn_xray_luminosity_erg_s_with(s; a[0], a[1], a[2], a[3])),
                name,
            );
        }
        "log_luminosity_2_10_kev_from_mir_erg_s" => {
            same(
                x::log_luminosity_2_10_kev_from_mir_erg_s(a[0]),
                c!(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s(a[0])),
                name,
            );
            same(
                x::log_luminosity_2_10_kev_from_mir_erg_s_with(s, a[0]),
                cw!(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with(s; a[0])),
                name,
            );
        }
        "radio_luminosity_w_hz" => {
            same(
                r::radio_luminosity_w_hz(a[0], a[1], a[2], a[3]),
                c!(rm_agn_radio_luminosity_w_hz(a[0], a[1], a[2], a[3])),
                name,
            );
            same(
                r::radio_luminosity_w_hz_with(s, a[0], a[1], a[2], a[3]),
                cw!(rm_agn_radio_luminosity_w_hz_with(s; a[0], a[1], a[2], a[3])),
                name,
            );
        }
        "radio_loudness" => {
            same(
                r::radio_loudness(a[0], a[1], a[2], a[3], a[4]),
                c!(rm_agn_radio_loudness(a[0], a[1], a[2], a[3], a[4])),
                name,
            );
            same(
                r::radio_loudness_with(s, a[0], a[1], a[2], a[3], a[4]),
                cw!(rm_agn_radio_loudness_with(s; a[0], a[1], a[2], a[3], a[4])),
                name,
            );
        }
        "log_radio_core_luminosity_erg_s" => {
            same(
                r::log_radio_core_luminosity_erg_s(a[0], a[1]),
                c!(rm_agn_log_radio_core_luminosity_erg_s(a[0], a[1])),
                name,
            );
            same(
                r::log_radio_core_luminosity_erg_s_with(s, a[0], a[1]),
                cw!(rm_agn_log_radio_core_luminosity_erg_s_with(s; a[0], a[1])),
                name,
            );
        }
        "log_mass_msun_from_fundamental_plane" => {
            same(
                r::log_mass_msun_from_fundamental_plane(a[0], a[1]),
                c!(rm_agn_log_mass_msun_from_fundamental_plane(a[0], a[1])),
                name,
            );
            same(
                r::log_mass_msun_from_fundamental_plane_with(s, a[0], a[1]),
                cw!(rm_agn_log_mass_msun_from_fundamental_plane_with(s; a[0], a[1])),
                name,
            );
        }
        "log_cavity_power_erg_s" => {
            let set = LogLinearRelation::by_key(key).unwrap();
            same(
                r::log_cavity_power_erg_s(&set, a[0]),
                ck!(rm_agn_log_cavity_power_erg_s(key; a[0])),
                name,
            );
        }
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn replay_of_the_reference_files_gives_the_bits_of_the_rust_calls() {
    let mut n = [0usize; 4];
    for line in read("eddington").lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        replay_eddington(f[1], &eddington_settings(f[2]), &nums(f[3]));
        n[0] += 1;
    }
    let mut skipped = 0;
    for line in read("virial").lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[1] == "custom" {
            skipped += 1; // a custom set has no key: it cannot go in through C
            continue;
        }
        replay_virial(f[0], f[1], &nums(f[2]));
        n[1] += 1;
    }
    assert!(skipped > 0 && n[1] > 0);
    for line in read("bolometric").lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        replay_bolometric(f[0], f[1], &bolometric_settings(f[1]), &nums(f[2]));
        n[2] += 1;
    }
    for line in read("xray_radio").lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        replay_xray_radio(f[0], f[1], &xray_radio_settings(f[1]), &nums(f[2]));
        n[3] += 1;
    }
    assert!(n.iter().all(|&k| k >= 30), "{n:?}");
}

#[test]
fn each_function_gives_a_status_for_an_invalid_input() {
    let nan = f64::NAN;
    let s = &Settings::DEFAULT;
    let bad: Vec<(&str, (i32, f64))> = vec![
        (
            "eddington_luminosity",
            c!(rm_agn_eddington_luminosity_erg_s(nan)),
        ),
        (
            "eddington_luminosity_with",
            cw!(rm_agn_eddington_luminosity_erg_s_with(s; -1.0)),
        ),
        (
            "opacity",
            c!(rm_agn_eddington_luminosity_opacity_erg_s(nan, 0.4)),
        ),
        (
            "opacity_with",
            cw!(rm_agn_eddington_luminosity_opacity_erg_s_with(s; 1.0, nan)),
        ),
        (
            "es_opacity",
            c!(rm_agn_electron_scattering_opacity_cm2_g(nan)),
        ),
        (
            "es_opacity_with",
            cw!(rm_agn_electron_scattering_opacity_cm2_g_with(s; 2.0)),
        ),
        ("ratio", c!(rm_agn_eddington_ratio(nan, 1.0))),
        ("ratio_with", cw!(rm_agn_eddington_ratio_with(s; 1.0, -1.0))),
        ("accretion", c!(rm_agn_accretion_rate_msun_yr(nan))),
        (
            "accretion_with",
            cw!(rm_agn_accretion_rate_msun_yr_with(s; -1.0)),
        ),
        (
            "edd_accretion",
            c!(rm_agn_eddington_accretion_rate_msun_yr(nan)),
        ),
        (
            "edd_accretion_with",
            cw!(rm_agn_eddington_accretion_rate_msun_yr_with(s; -1.0)),
        ),
        ("salpeter", c!(rm_agn_salpeter_time_yr(nan))),
        ("salpeter_with", cw!(rm_agn_salpeter_time_yr_with(s; -1.0))),
        ("growth", c!(rm_agn_mass_after_growth_msun(nan, 1.0, 1.0))),
        (
            "growth_with",
            cw!(rm_agn_mass_after_growth_msun_with(s; 1.0, 1.0, nan)),
        ),
        (
            "thin_disc",
            c!(rm_agn_accretion_rate_thin_disc_msun_yr(nan, 1.0, 0.5)),
        ),
        (
            "thin_disc_with",
            cw!(rm_agn_accretion_rate_thin_disc_msun_yr_with(s; 1.0, 1.0, nan)),
        ),
        (
            "dimless",
            c!(rm_agn_dimensionless_accretion_rate_thin_disc(nan, 1.0, 0.5)),
        ),
        (
            "dimless_with",
            cw!(rm_agn_dimensionless_accretion_rate_thin_disc_with(s; 1.0, 1.0, nan)),
        ),
        ("lag", c!(rm_agn_rest_frame_lag_days(nan, 0.1))),
        ("product", c!(rm_agn_virial_product_msun(nan, 1000.0))),
        (
            "product_with",
            cw!(rm_agn_virial_product_msun_with(s; 1.0, nan)),
        ),
        (
            "reverb",
            c!(rm_agn_reverberation_log_mass_msun(
                RM_AGN_WIDTH_FWHM,
                nan,
                1000.0
            )),
        ),
        (
            "reverb_bad_kind",
            c!(rm_agn_reverberation_log_mass_msun(99, 1.0, 1000.0)),
        ),
        (
            "reverb_with",
            cw!(rm_agn_reverberation_log_mass_msun_with(s; RM_AGN_WIDTH_FWHM, 1.0, nan)),
        ),
        (
            "virial_set",
            ck!(rm_agn_virial_log_mass_msun("vp06_hbeta_fwhm_l5100"; nan, 1e44)),
        ),
        (
            "single_epoch",
            c!(rm_agn_single_epoch_log_mass_msun(
                RM_AGN_LINE_HBETA,
                nan,
                1e44
            )),
        ),
        (
            "single_epoch_bad_line",
            c!(rm_agn_single_epoch_log_mass_msun(-1, 4000.0, 1e44)),
        ),
        (
            "single_epoch_with",
            cw!(rm_agn_single_epoch_log_mass_msun_with(s; RM_AGN_LINE_MGII, 4000.0, nan)),
        ),
        (
            "rl_set",
            ck!(rm_agn_radius_luminosity_log_radius_light_days("bentz13_rl_all"; nan)),
        ),
        ("hbeta_radius", c!(rm_agn_hbeta_log_radius_light_days(nan))),
        (
            "hbeta_radius_with",
            cw!(rm_agn_hbeta_log_radius_light_days_with(s; -1.0)),
        ),
        (
            "constant_set",
            ck!(rm_agn_bolometric_luminosity_constant_erg_s("heckman04_oiii"; nan)),
        ),
        (
            "power_law_set",
            ck!(rm_agn_bolometric_luminosity_power_law_erg_s("netzer19_5100"; nan)),
        ),
        ("xcorr", c!(rm_agn_xray_bolometric_correction(nan))),
        (
            "xcorr_with",
            cw!(rm_agn_xray_bolometric_correction_with(s; -1.0)),
        ),
        ("bol_xray", c!(rm_agn_bolometric_luminosity_xray_erg_s(nan))),
        (
            "bol_xray_with",
            cw!(rm_agn_bolometric_luminosity_xray_erg_s_with(s; -1.0)),
        ),
        ("alpha_ox", c!(rm_agn_alpha_ox(nan, 1e25))),
        ("alpha_ox_with", cw!(rm_agn_alpha_ox_with(s; 1e30, nan))),
        (
            "continuum",
            c!(rm_agn_bolometric_luminosity_continuum_erg_s(
                RM_AGN_BAND_5100,
                nan
            )),
        ),
        (
            "continuum_bad_band",
            c!(rm_agn_bolometric_luminosity_continuum_erg_s(7, 1e45)),
        ),
        (
            "continuum_with",
            cw!(rm_agn_bolometric_luminosity_continuum_erg_s_with(s; RM_AGN_BAND_1350, -1.0)),
        ),
        ("log2kev", c!(rm_agn_log_luminosity_2_kev_erg_s_hz(nan))),
        (
            "log2kev_with",
            cw!(rm_agn_log_luminosity_2_kev_erg_s_hz_with(s; nan)),
        ),
        ("alpha_ox_expected", c!(rm_agn_alpha_ox_expected(nan))),
        (
            "alpha_ox_expected_with",
            cw!(rm_agn_alpha_ox_expected_with(s; nan)),
        ),
        (
            "band_ratio",
            c!(rm_agn_power_law_band_ratio(nan, 2.0, 10.0, 0.5, 2.0)),
        ),
        (
            "xray_lum",
            c!(rm_agn_xray_luminosity_erg_s(nan, 100.0, 0.1, 1.8)),
        ),
        (
            "xray_lum_with",
            cw!(rm_agn_xray_luminosity_erg_s_with(s; 1e-12, nan, 0.1, 1.8)),
        ),
        (
            "mir",
            c!(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s(nan)),
        ),
        (
            "mir_with",
            cw!(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with(s; nan)),
        ),
        (
            "radio_lum",
            c!(rm_agn_radio_luminosity_w_hz(nan, 100.0, 0.1, -0.7)),
        ),
        (
            "radio_lum_with",
            cw!(rm_agn_radio_luminosity_w_hz_with(s; 1.0, nan, 0.1, -0.7)),
        ),
        (
            "loudness",
            c!(rm_agn_radio_loudness(nan, 5.0, 1.0, -0.5, 1e-3)),
        ),
        (
            "loudness_with",
            cw!(rm_agn_radio_loudness_with(s; 0.01, 1.4, 1.0, -0.5, nan)),
        ),
        ("core", c!(rm_agn_log_radio_core_luminosity_erg_s(nan, 8.0))),
        (
            "core_with",
            cw!(rm_agn_log_radio_core_luminosity_erg_s_with(s; 43.0, nan)),
        ),
        (
            "plane",
            c!(rm_agn_log_mass_msun_from_fundamental_plane(nan, 43.0)),
        ),
        (
            "plane_with",
            cw!(rm_agn_log_mass_msun_from_fundamental_plane_with(s; 38.0, nan)),
        ),
        (
            "cavity_set",
            ck!(rm_agn_log_cavity_power_erg_s("cavagnolo10_14"; nan)),
        ),
    ];
    assert_eq!(bad.len(), 62);
    for (name, (status, _)) in bad {
        assert!(
            status == RM_AGN_OUT_OF_RANGE || status == RM_AGN_NOT_FINITE,
            "{name}: {status}"
        );
    }
}

#[test]
fn a_wrong_set_key_a_null_pointer_and_bad_text_give_their_status() {
    let s = &Settings::DEFAULT;
    assert_eq!(
        ck!(rm_agn_virial_log_mass_msun("nothing"; 4000.0, 1e44)).0,
        RM_AGN_CONFIG_UNKNOWN_SET
    );
    assert_eq!(
        ck!(rm_agn_radius_luminosity_log_radius_light_days("nothing"; 1e44)).0,
        RM_AGN_CONFIG_UNKNOWN_SET
    );
    assert_eq!(
        ck!(rm_agn_bolometric_luminosity_constant_erg_s("nothing"; 1e44)).0,
        RM_AGN_CONFIG_UNKNOWN_SET
    );
    assert_eq!(
        ck!(rm_agn_bolometric_luminosity_power_law_erg_s("nothing"; 1e44)).0,
        RM_AGN_CONFIG_UNKNOWN_SET
    );
    assert_eq!(
        ck!(rm_agn_log_cavity_power_erg_s("nothing"; 44.0)).0,
        RM_AGN_CONFIG_UNKNOWN_SET
    );
    assert_eq!(c!(rm_agn_eddington_luminosity_erg_s(1.0)).0, RM_AGN_OK);
    let status =
        unsafe { rm_agn_eddington_luminosity_erg_s(1.0, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(status, RM_AGN_NULL_POINTER);
    let mut o = 0.0;
    let status = unsafe {
        rm_agn_eddington_luminosity_erg_s_with(ptr::null(), 1.0, &mut o, ptr::null_mut())
    };
    assert_eq!(status, RM_AGN_NULL_POINTER);
    let status = unsafe {
        rm_agn_virial_log_mass_msun(ptr::null(), 0, 4000.0, 1e44, &mut o, ptr::null_mut())
    };
    assert_eq!(status, RM_AGN_NULL_POINTER);
    let bytes = [0xffu8, 0xfe];
    let status = unsafe {
        rm_agn_virial_log_mass_msun(
            bytes.as_ptr().cast(),
            2,
            4000.0,
            1e44,
            &mut o,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, RM_AGN_BAD_UTF8);
    let _ = s;
}

fn c_rate(at: *mut c_void) -> (i32, f64) {
    run(|o, d| unsafe { rm_agn_accretion_rate_msun_yr_with(at, 1.0e45, o, d) })
}

#[test]
fn a_changed_setting_changes_a_with_result_as_in_rust() {
    // The block is made by the C calls; the same change is made in Rust.
    let mut c_block = Box::new(Settings::DEFAULT);
    let at = ptr::from_mut(&mut *c_block).cast::<c_void>();
    let key = "radiative_efficiency";
    let mut r_settings = Settings::DEFAULT;
    let (_, default_value) = c_rate(at);
    unsafe {
        assert_eq!(
            rm_agn_settings_set(
                at,
                key.as_ptr().cast(),
                key.len(),
                0.2,
                0.0,
                ptr::null_mut()
            ),
            RM_AGN_OK
        );
    }
    r_settings
        .set(key, Measured::new(0.2, 0.0).unwrap())
        .unwrap();
    let (status, changed) = c_rate(at);
    assert_eq!(status, RM_AGN_OK);
    assert_ne!(changed, default_value, "the setting changes the result");
    let want = ed::accretion_rate_msun_yr_with(&r_settings, 1.0e45).unwrap();
    assert_eq!(changed.to_bits(), want.to_bits());

    // A named set changes the X-ray bolometric correction as in Rust.
    let mut c_block = Box::new(Settings::DEFAULT);
    let at = ptr::from_mut(&mut *c_block).cast::<c_void>();
    let (set_field, set_key) = ("xray_correction_from_bol", "duras20_kx_lbol_type2");
    unsafe {
        assert_eq!(
            rm_agn_settings_set_named(
                at,
                set_field.as_ptr().cast(),
                set_field.len(),
                set_key.as_ptr().cast(),
                set_key.len(),
                ptr::null_mut()
            ),
            RM_AGN_OK
        );
    }
    let mut r_settings = Settings::DEFAULT;
    r_settings.set_named(set_field, set_key).unwrap();
    let got = run(|o, d| unsafe { rm_agn_xray_bolometric_correction_with(at, 1.0e45, o, d) });
    let default = c!(rm_agn_xray_bolometric_correction(1.0e45));
    assert_ne!(got.1, default.1);
    same(
        b::xray_bolometric_correction_with(&r_settings, 1.0e45),
        got,
        "named set",
    );
}

#[test]
fn every_public_function_of_the_modules_has_an_export_or_a_reason() {
    // Forms that this crate version does not export, with the reason. A form not in this list must have an
    // export in the header.
    let left_out_suffixes = [
        (
            "_u",
            "the call with measured inputs goes in a later task of the C library",
        ),
        (
            "_propagate",
            "the call with covariance goes in a later task of the C library",
        ),
        (
            "_budget",
            "the call with the uncertainty budget goes in a later task of the C library",
        ),
    ];
    let header = fs::read_to_string(format!(
        "{}/include/ricemath_agn.h",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut exported = 0;
    for module in ["eddington", "virial", "bolometric", "xray", "radio"] {
        let src = fs::read_to_string(format!("{}/../src/{module}.rs", env!("CARGO_MANIFEST_DIR")))
            .unwrap();
        for line in src.lines() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name = rest.split('(').next().unwrap();
            if left_out_suffixes
                .iter()
                .any(|(suffix, _)| name.ends_with(suffix))
            {
                continue;
            }
            let wanted = format!(" rm_agn_{name}(");
            assert!(
                header.contains(&wanted),
                "{module}::{name} has no export and no reason"
            );
            exported += 1;
        }
    }
    assert!(exported >= 50, "{exported}");
}
