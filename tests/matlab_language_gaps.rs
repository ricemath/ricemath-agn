//! Repository-only regression for the MATLAB gap task.
use std::path::Path;

#[test]
fn matlab_task_functions_have_bindings_or_reasons() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("matlab").is_dir() {
        eprintln!("matlab/ absent from crate package; skipping repository coverage");
        return;
    }
    let names = [
        "accretion_rate_thin_disc_msun_yr_budget",
        "binned_density",
        "bolometric_lf_per_dex_mpc3_batch",
        "bolometric_luminosity_constant_erg_s_budget",
        "bolometric_luminosity_continuum_erg_s_batch",
        "bolometric_luminosity_xray_erg_s_budget",
        "dimensionless_accretion_rate_thin_disc_budget",
        "double_power_law_mag_parameters",
        "double_power_law_per_dex_batch",
        "double_power_law_per_mag_batch",
        "eddington_ratio_batch",
        "gaussian_sum_velocities",
        "hbeta_log_radius_light_days_budget",
        "host_log_mass_msun_budget",
        "log_cavity_power_erg_s_budget",
        "log_luminosity_2_kev_erg_s_hz_budget",
        "log_mass_msun_from_fundamental_plane_budget",
        "log_radio_core_luminosity_erg_s_budget",
        "nii_class_batch",
        "oi_class_batch",
        "one_over_va_density",
        "profile_velocities",
        "radius_luminosity_log_radius_light_days_budget",
        "settings_fingerprint",
        "settings_set_fraction",
        "settings_validate",
        "sii_class_batch",
        "single_epoch_log_mass_msun_batch",
        "single_epoch_log_mass_msun_budget",
        "virial_log_mass_msun_batch",
        "virial_log_mass_msun_budget",
        "xray_bolometric_correction_budget",
    ];
    let reasons = std::fs::read_to_string(root.join("docs/language-coverage.md")).unwrap();
    let gap_path = root.join("tools/language_gaps/matlab.txt");
    let gaps = if gap_path.exists() {
        std::fs::read_to_string(gap_path).unwrap()
    } else {
        String::new()
    };
    // Given the 32 C names, when coverage is checked, then each is implemented or justified
    // and none remains in the generated MATLAB gaps.
    for name in names {
        assert!(
            root.join(format!("matlab/+ricemath/+agn/{name}.m"))
                .is_file()
                || reasons.contains(&format!("| matlab | {name} | ")),
            "MATLAB has no binding or reason for {name}"
        );
        assert!(!gaps.lines().any(|line| line == name), "stale gap: {name}");
    }
}
