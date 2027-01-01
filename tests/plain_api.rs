//! Plain calls and shortest round-trip text pins. Generated before behavior fixes.
//! ARM64 and native gate runs compare the same `tests/data/plain_api.tsv`.
use core::fmt::Debug;
use ricemath_agn::{
    bolometric::*, diagnostics::*, eddington::*, lf::*, outflow::*, radio::*, scaling::*,
    settings::*, virial::*, xray::*, *,
};
use std::collections::BTreeMap;

macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}
fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}
fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}
fn calls_0() -> Vec<(&'static str, String)> {
    pins! {
    eddington_luminosity_erg_s(2.713e8);
    eddington_luminosity_erg_s_with(&Settings::DEFAULT, 2.713e8);
    eddington_luminosity_opacity_erg_s(2.713e8, 0.337);
    eddington_luminosity_opacity_erg_s_with(&Settings::DEFAULT, 2.713e8, 0.337);
    electron_scattering_opacity_cm2_g(0.713);
    electron_scattering_opacity_cm2_g_with(&Settings::DEFAULT, 0.713);
    eddington_ratio(2.713e45, 2.713e8);
    eddington_ratio_with(&Settings::DEFAULT, 2.713e45, 2.713e8);
    accretion_rate_msun_yr(2.713e45);
    accretion_rate_msun_yr_with(&Settings::DEFAULT, 2.713e45);
    eddington_accretion_rate_msun_yr(2.713e8);
    eddington_accretion_rate_msun_yr_with(&Settings::DEFAULT, 2.713e8);
    salpeter_time_yr(0.371);
    salpeter_time_yr_with(&Settings::DEFAULT, 0.371);
    mass_after_growth_msun(2.713e8, 0.371, 2.713e6);
    mass_after_growth_msun_with(&Settings::DEFAULT, 2.713e8, 0.371, 2.713e6);
    accretion_rate_thin_disc_msun_yr(2.713e44, 2.713e8, 0.713);
    accretion_rate_thin_disc_msun_yr_with(&Settings::DEFAULT, 2.713e44, 2.713e8, 0.713);
    dimensionless_accretion_rate_thin_disc(2.713e44, 2.713e8, 0.713);
    dimensionless_accretion_rate_thin_disc_with(&Settings::DEFAULT, 2.713e44, 2.713e8, 0.713);
    rest_frame_lag_days(27.13, 0.713);
    virial_product_msun(27.13, 3713.7);
    virial_product_msun_with(&Settings::DEFAULT, 27.13, 3713.7);
    reverberation_log_mass_msun(LineWidthKind::Fwhm, 27.13, 3713.7);
    reverberation_log_mass_msun_with(&Settings::DEFAULT, LineWidthKind::Fwhm, 27.13, 3713.7);
    virial_log_mass_msun(&Settings::DEFAULT.virial_hbeta, 3713.7, 2.713e44);
    single_epoch_log_mass_msun(BroadLine::HBeta, 3713.7, 2.713e44);
    single_epoch_log_mass_msun_with(&Settings::DEFAULT, BroadLine::HBeta, 3713.7, 2.713e44);
    radius_luminosity_log_radius_light_days(&Settings::DEFAULT.radius_luminosity_hbeta, 2.713e44);
    hbeta_log_radius_light_days(2.713e44);
    hbeta_log_radius_light_days_with(&Settings::DEFAULT, 2.713e44);
    bolometric_luminosity_constant_erg_s(&Settings::DEFAULT.constant_correction, 2.713e44);
    bolometric_luminosity_power_law_erg_s(&Settings::DEFAULT.power_law_correction, 2.713e44);
    xray_bolometric_correction(2.713e45);
    xray_bolometric_correction_with(&Settings::DEFAULT, 2.713e45);
    }
    .to_vec()
}
fn calls_1() -> Vec<(&'static str, String)> {
    pins! {
bolometric_luminosity_xray_erg_s(2.713e43);
bolometric_luminosity_xray_erg_s_with(&Settings::DEFAULT, 2.713e43);
alpha_ox(2.713e30, 2.713e26);
alpha_ox_with(&Settings::DEFAULT, 2.713e30, 2.713e26);
bolometric_luminosity_continuum_erg_s(ContinuumBand::Angstrom5100, 2.713e44);
bolometric_luminosity_continuum_erg_s_with(&Settings::DEFAULT, ContinuumBand::Angstrom5100, 2.713e44);
log_luminosity_2_kev_erg_s_hz(30.713);
log_luminosity_2_kev_erg_s_hz_with(&Settings::DEFAULT, 30.713);
alpha_ox_expected(30.713);
alpha_ox_expected_with(&Settings::DEFAULT, 30.713);
power_law_band_ratio(1.713, 0.713, 2.713, 2.713, 9.713);
xray_luminosity_erg_s(2.713e-12, 271.3, 0.713, 1.713);
xray_luminosity_erg_s_with(&Settings::DEFAULT, 2.713e-12, 271.3, 0.713, 1.713);
log_luminosity_2_10_kev_from_mir_erg_s(44.713);
log_luminosity_2_10_kev_from_mir_erg_s_with(&Settings::DEFAULT, 44.713);
radio_luminosity_w_hz(0.03713, 271.3, 0.713, -0.713);
radio_luminosity_w_hz_with(&Settings::DEFAULT, 0.03713, 271.3, 0.713, -0.713);
radio_loudness(0.03713, 4.713, 0.713, -0.713, 0.000_271_3);
radio_loudness_with(&Settings::DEFAULT, 0.03713, 4.713, 0.713, -0.713, 0.000_271_3);
log_radio_core_luminosity_erg_s(43.713, 8.713);
log_radio_core_luminosity_erg_s_with(&Settings::DEFAULT, 43.713, 8.713);
log_mass_msun_from_fundamental_plane(39.713, 43.713);
log_mass_msun_from_fundamental_plane_with(&Settings::DEFAULT, 39.713, 43.713);
log_cavity_power_erg_s(&Settings::DEFAULT.cavity_power_radio, 40.713);
host_log_mass_msun(&Settings::DEFAULT.scaling_velocity_dispersion, 271.3);
log_mass_msun_from_velocity_dispersion(271.3);
log_mass_msun_from_bulge_mass(2.713e10);
log_mass_msun_from_bulge_luminosity_k(2.713e10);
log_mass_msun_from_bulge_luminosity_v(2.713e10);
log_mass_msun_from_stellar_mass(2.713e10);
sphere_of_influence_radius_pc(2.713e8, 271.3);
sphere_of_influence_radius_pc_with(&Settings::DEFAULT, 2.713e8, 271.3);
sphere_of_influence_angle_arcsec(2.713e8, 271.3, 27.13);
sphere_of_influence_angle_arcsec_with(&Settings::DEFAULT, 2.713e8, 271.3, 27.13);
demarcation_log_ratio(&Demarcation::Hyperbola(Settings::DEFAULT.nii_star_forming_limit), -0.713);
}.to_vec()
}
fn calls_2() -> Vec<(&'static str, String)> {
    pins! {
demarcation_excess_dex(&Demarcation::Hyperbola(Settings::DEFAULT.nii_star_forming_limit), -0.713, 0.713);
nii_class(-0.713, 0.713);
nii_class_with(&Settings::DEFAULT, -0.713, 0.713);
sii_class(-0.713, 0.713);
sii_class_with(&Settings::DEFAULT, -0.713, 0.713);
oi_class(-1.713, 0.713);
oi_class_with(&Settings::DEFAULT, -1.713, 0.713);
combined_class(-0.713, -0.713, -1.713, 0.713);
combined_class_with(&Settings::DEFAULT, -0.713, -0.713, -1.713, 0.713);
electron_density_cm3(DensityDoublet::Sii, 1.13);
electron_density_cm3_with(&Settings::DEFAULT, DensityDoublet::Sii, 1.13);
electron_temperature_oiii_k(137.13);
electron_temperature_oiii_k_with(&Settings::DEFAULT, 137.13);
outflow_max_velocity_km_s(-271.3, 271.3);
outflow_max_velocity_km_s_with(&Settings::DEFAULT, -271.3, 271.3);
ionised_gas_mass_balmer_msun(GasMassLine::Hbeta, 2.713e44, 271.3);
ionised_gas_mass_balmer_msun_with(&Settings::DEFAULT, GasMassLine::Hbeta, 2.713e44, 271.3);
ionised_gas_mass_oiii_msun(2.713e44, 271.3, 0.137);
ionised_gas_mass_oiii_msun_with(&Settings::DEFAULT, 2.713e44, 271.3, 0.137);
mass_outflow_rate_msun_yr(2.713e8, 713.7, 2.713);
mass_outflow_rate_msun_yr_with(&Settings::DEFAULT, 2.713e8, 713.7, 2.713);
outflow_kinetic_power_erg_s(27.13, 713.7, 271.3);
outflow_kinetic_power_erg_s_with(&Settings::DEFAULT, 27.13, 713.7, 271.3);
outflow_momentum_rate_dyn(27.13, 713.7);
outflow_momentum_rate_dyn_with(&Settings::DEFAULT, 27.13, 713.7);
double_power_law_per_dex(44.713, 45.713, 2.713e-6, 0.713, 2.713);
double_power_law_per_mag(-23.713, -24.713, 2.713e-6, -1.713, -3.713);
double_power_law_mag_parameters(2.713e-6, 0.713, 2.713);
bolometric_lf_per_dex_mpc3(45.713, 0.713);
bolometric_lf_per_dex_mpc3_with(&Settings::DEFAULT, 45.713, 0.713);
xray_lf_per_dex_mpc3(43.713, 0.713);
xray_lf_per_dex_mpc3_with(&Settings::DEFAULT, 43.713, 0.713);
irac_agn_selected(1.713, 2.713, 4.713, 8.713);
irac_agn_selected_with(&Settings::DEFAULT, 1.713, 2.713, 4.713, 8.713);
single_epoch_log_mass_msun(BroadLine::HAlpha, 3713.7, 2.713e44);
}.to_vec()
}
fn calls_3() -> Vec<(&'static str, String)> {
    pins! {
single_epoch_log_mass_msun(BroadLine::MgII, 3713.7, 2.713e44);
single_epoch_log_mass_msun(BroadLine::CIV, 3713.7, 2.713e44);
profile_velocities(&[-271.3, 13.7, 371.3], &[0.137, 2.713, 0.713]);
gaussian_sum_velocities(&[GaussianComponent { flux: 2.713, velocity_km_s: 13.7, sigma_km_s: 271.3 }]);
one_over_va_density(&[271.3, 371.3], 0.713);
binned_density(13, &[43.713, 44.713], &[271.3, 371.3]);
exact::fraction(2713, 713);
uncertain::linear_from_log10(Measured::new(2.713, 0.137).unwrap());
uncertain::log10_from_linear(Measured::new(271.3, 1.713).unwrap());
Constants::CODATA2022_IAU2015.solar_mass();
Settings::DEFAULT.get("radiative_efficiency");
Settings::DEFAULT.validate();
Settings::DEFAULT.fingerprint();
Settings::from_yaml("agn:\n  radiative_efficiency: 0.137\n");
format!("{}", Settings::DEFAULT.yaml());
named_set_value("codata2022_iau2015", "speed_of_light");
LineGasMass::by_key(LineGasMass::KEYS[0]);
Constants::by_key(Constants::KEYS[0]);
ThinDiscRate::by_key(ThinDiscRate::KEYS[0]);
ConstantCorrection::by_key(ConstantCorrection::KEYS[0]);
ConstantCorrection::by_key(ConstantCorrection::KEYS[0]).unwrap().is_valid();
PowerLawCorrection::by_key(PowerLawCorrection::KEYS[0]);
PowerLawCorrection::by_key(PowerLawCorrection::KEYS[0]).unwrap().is_valid();
LogPowerCorrection::by_key(LogPowerCorrection::KEYS[0]);
LogPowerCorrection::by_key(LogPowerCorrection::KEYS[0]).unwrap().is_valid();
ContinuumCorrections::by_key(ContinuumCorrections::KEYS[0]);
ContinuumCorrections::by_key(ContinuumCorrections::KEYS[0]).unwrap().is_valid();
LogLinearRelation::by_key(LogLinearRelation::KEYS[0]);
LogLinearRelation::by_key(LogLinearRelation::KEYS[0]).unwrap().is_valid();
LogPlaneRelation::by_key(LogPlaneRelation::KEYS[0]);
LogPlaneRelation::by_key(LogPlaneRelation::KEYS[0]).unwrap().is_valid();
DemarcationHyperbola::by_key(DemarcationHyperbola::KEYS[0]);
DemarcationHyperbola::by_key(DemarcationHyperbola::KEYS[0]).unwrap().is_valid();
DemarcationLine::by_key(DemarcationLine::KEYS[0]);
DemarcationLine::by_key(DemarcationLine::KEYS[0]).unwrap().is_valid();
}.to_vec()
}
fn calls_4() -> Vec<(&'static str, String)> {
    pins! {
DoubletDensity::by_key(DoubletDensity::KEYS[0]);
DoubletDensity::by_key(DoubletDensity::KEYS[0]).unwrap().is_valid();
OiiiTemperature::by_key(OiiiTemperature::KEYS[0]);
OiiiTemperature::by_key(OiiiTemperature::KEYS[0]).unwrap().is_valid();
VirialCalibration::by_key(VirialCalibration::KEYS[0]);
VirialCalibration::by_key(VirialCalibration::KEYS[0]).unwrap().is_valid();
RadiusLuminosity::by_key(RadiusLuminosity::KEYS[0]);
RadiusLuminosity::by_key(RadiusLuminosity::KEYS[0]).unwrap().is_valid();
HostScaling::by_key(HostScaling::KEYS[0]);
HostScaling::by_key(HostScaling::KEYS[0]).unwrap().is_valid();
BolometricLf::by_key(BolometricLf::KEYS[0]);
BolometricLf::by_key(BolometricLf::KEYS[0]).unwrap().is_valid();
LddeLf::by_key(LddeLf::KEYS[0]);
LddeLf::by_key(LddeLf::KEYS[0]).unwrap().is_valid();
IracWedge::by_key(IracWedge::KEYS[0]);
IracWedge::by_key(IracWedge::KEYS[0]).unwrap().is_valid();

{ let mut s = Settings::DEFAULT; (s.apply_yaml("agn:\n  radiative_efficiency: 0.137\n"), s.radiative_efficiency) };
{ let mut s = Settings::DEFAULT; (s.apply_env_text("RICEMATH_AGN_RADIATIVE_EFFICIENCY=0.137"), s.radiative_efficiency) };
{ let mut s = Settings::DEFAULT; (s.apply_env_var("RICEMATH_AGN_RADIATIVE_EFFICIENCY", "0.137"), s.radiative_efficiency) };
{ let mut s = Settings::DEFAULT; (s.set("radiative_efficiency", Measured::new(0.137,0.017).unwrap()), s.radiative_efficiency) };
{ let mut s = Settings::DEFAULT; (s.set_fraction("radiative_efficiency",137,713), s.radiative_efficiency) };
{ let mut s = Settings::DEFAULT; (s.set_named("constants", "codata2022_iau2015"), s.constants) };
Settings::info();
}.to_vec()
}
fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [calls_0(), calls_1(), calls_2(), calls_3(), calls_4()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}
#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}
#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}
#[test]
fn the_version_of_libm_is_exact() {
    let cargo =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs =0.2.16 in Cargo.toml"
    );
}
// not here: batch_kernel: kernel selection has no numeric arguments; exercised in tests/batch.rs.
// not here: force_scalar_kernel: kernel selection has no numeric arguments; exercised in tests/batch.rs.
// not here: settings_align: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_apply_env_text: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_apply_env_var: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_apply_yaml: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_default: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_fingerprint: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_get: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_info: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_info_count: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_set: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_set_fraction: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_set_named: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_size: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_validate: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_yaml: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
