//! Ada coverage of the twelve calls in AGN-LANGUAGE-GAPS-ADA-1.

#[test]
fn ada_task_calls_have_bindings_and_no_gap_rows() {
    // Given the Ada package, when checked, then all twelve task calls have bindings.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada").is_dir() || !root.join("tools").is_dir() {
        eprintln!("Ada repository sources are absent; skipping repository coverage");
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", r"
import runpy
m = runpy.run_path('tools/check_language_functions.py')
from pathlib import Path
root = Path('.')
calls = {
    'bolometric_lf_per_dex_mpc3_batch',
    'bolometric_luminosity_continuum_erg_s_batch',
    'double_power_law_per_dex_batch', 'double_power_law_per_mag_batch',
    'eddington_ratio_batch', 'nii_class_batch', 'oi_class_batch',
    'settings_fingerprint', 'settings_set_fraction', 'sii_class_batch',
    'single_epoch_log_mass_msun_batch', 'virial_log_mass_msun_batch',
}
have = m['names'](root, 'ada')
rows = m['exceptions'](root)
from fnmatch import fnmatch
for name in sorted(calls):
    assert m['spellings'](name) & have or any(
        lang == 'ada' and fnmatch(name, pattern) for lang, pattern, _ in rows
    ), name
assert not {('ada', name) for name in calls} & m['read_gaps'](root / m['GAPS'])
"])
        .current_dir(root)
        .output()
        .expect("run the repository language coverage checker");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
