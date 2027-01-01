//! Checks the plain-language sections and the checker used by the site gate.

use std::path::Path;
use std::process::Command;

#[test]
fn plain_words_checker_and_short_sections() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        return;
    }
    // Given the site sources, when checked, then coverage and regression cases pass.
    let output = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(root)
        .output()
        .expect("the repository checks need python3");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let page = std::fs::read_to_string(root.join("docs/pages/plain-words/part-1.md"))
        .expect("the first plain-language page must exist");
    // Given the assigned names, when the page is read, then each has its own section.
    let required = "batch_kernel force_scalar_kernel
        bolometric_luminosity_constant_erg_s bolometric_luminosity_constant_erg_s_budget
        bolometric_luminosity_power_law_erg_s xray_bolometric_correction
        xray_bolometric_correction_with xray_bolometric_correction_budget
        bolometric_luminosity_xray_erg_s bolometric_luminosity_xray_erg_s_with
        bolometric_luminosity_xray_erg_s_budget alpha_ox alpha_ox_with
        bolometric_luminosity_continuum_erg_s bolometric_luminosity_continuum_erg_s_with
        log_luminosity_2_kev_erg_s_hz log_luminosity_2_kev_erg_s_hz_with
        log_luminosity_2_kev_erg_s_hz_budget alpha_ox_expected alpha_ox_expected_with
        by_key is_valid apply_yaml apply_env_text apply_env_var from_yaml yaml fingerprint
        demarcation_log_ratio demarcation_excess_dex nii_class nii_class_with sii_class
        sii_class_with oi_class oi_class_with combined_class combined_class_with
        electron_density_cm3 electron_density_cm3_with electron_temperature_oiii_k
        electron_temperature_oiii_k_with eddington_luminosity_erg_s
        eddington_luminosity_erg_s_with eddington_luminosity_opacity_erg_s
        eddington_luminosity_opacity_erg_s_with electron_scattering_opacity_cm2_g
        electron_scattering_opacity_cm2_g_with";
    for name in required.split_whitespace() {
        let heading = format!("### {name}");
        assert_eq!(
            page.lines().filter(|line| *line == heading).count(),
            1,
            "{name}"
        );
    }
    // Given a section, when its text is read, then it stays short and starts with a verb.
    let mut count = 0;
    for text in page
        .lines()
        .filter_map(|line| line.strip_prefix("**In plain words:** "))
    {
        count += 1;
        assert!(text.split_whitespace().count() <= 45, "{text}");
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Answers "]
                .iter()
                .any(|verb| text.starts_with(verb)),
            "{text}"
        );
        assert!(!text.contains(['`', '=', '^', '_']), "{text}");
    }
    assert_eq!(count, required.split_whitespace().count());
}
