//! Java batch bindings must be generated, documented and replayed in the Java package.
use std::{fs, path::Path};

#[test]
fn java_batch_bindings_are_generated_and_replayed() {
    // Given the repository, when Java batches are generated, then all ten have bindings and replay coverage.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("java").is_dir() {
        eprintln!("java/ is absent from the crate package; skipping repository check");
        return;
    }
    let source = fs::read_to_string(root.join("java/generated/com/ricemath/agn/Agn.java")).unwrap();
    let replay =
        fs::read_to_string(root.join("java/test/com/ricemath/agn/BatchTest.java")).unwrap();
    let readme = fs::read_to_string(root.join("java/README.md")).unwrap();
    for name in [
        "bolometric_lf_per_dex_mpc3_batch",
        "bolometric_luminosity_continuum_erg_s_batch",
        "double_power_law_per_dex_batch",
        "double_power_law_per_mag_batch",
        "eddington_ratio_batch",
        "nii_class_batch",
        "oi_class_batch",
        "sii_class_batch",
        "single_epoch_log_mass_msun_batch",
        "virial_log_mass_msun_batch",
    ] {
        assert!(
            source.contains(&format!("public static void {name}(")),
            "missing {name}"
        );
        assert!(replay.contains(name), "missing replay {name}");
        assert!(
            readme.contains(&format!("`{name}(")),
            "missing documentation {name}"
        );
    }
}

#[test]
fn kotlin_generator_maps_java_batch_types() {
    // Given Java batch bindings, when Kotlin wrappers are rendered, then their types use Kotlin syntax.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_kotlin.py").is_file() {
        eprintln!("tools/ is absent from the crate package; skipping repository check");
        return;
    }
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"import runpy
m = runpy.run_path('tools/gen_kotlin.py')
assert m['kotlin_type']('void', set()) == 'Unit'
assert m['kotlin_type']('AgnClass[]', set()) == 'Array<AgnClass>'
methods, nested = m['parse_java']()
text = m['wrappers_text'](methods, nested)
assert '): void' not in text
assert 'AgnClass[]' not in text
for name in methods:
    if name.endswith('_batch'):
        wrapper = '\n'.join(m['wrapper'](name, methods[name], nested))
        assert '): Unit =' in wrapper, name
        assert f'Agn.{name}(' in wrapper, name
"#,
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
