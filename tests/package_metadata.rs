//! Regression checks for the crate search metadata audit.
use std::{env, path::PathBuf, process::Command};

// Given a checkout or unpacked crate, when Cargo reads its metadata, then every required field is set.
#[test]
fn crate_has_required_search_metadata() {
    for (key, value) in [
        ("description", env!("CARGO_PKG_DESCRIPTION")),
        ("repository", env!("CARGO_PKG_REPOSITORY")),
        ("readme", env!("CARGO_PKG_README")),
        ("rust-version", env!("CARGO_PKG_RUST_VERSION")),
    ] {
        assert!(!value.trim().is_empty(), "{key} must be set");
    }
    for (key, value) in [
        ("keywords", env!("CARGO_PKG_KEYWORDS")),
        ("categories", env!("CARGO_PKG_CATEGORIES")),
    ] {
        assert!(
            value.split(':').all(|item| !item.trim().is_empty()),
            "{key} must contain nonempty entries"
        );
    }
    assert!(env!("CARGO_PKG_KEYWORDS").split(':').count() <= 5);
}

// Given the package metadata, when a required field is removed or invalid, then the checker rejects it.
#[test]
fn metadata_checker_rejects_missing_and_invalid_fields() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    if !root.join("tools").is_dir() {
        eprintln!("Tools folder is absent from the unpacked crate; skipping metadata checker test");
        return;
    }
    let script = r#"
import importlib.util
from pathlib import Path
import tempfile

spec = importlib.util.spec_from_file_location('basics', 'tools/check_basics.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
assert module.metadata in module.CHECKS
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    original = Path('Cargo.toml').read_text(encoding='utf-8')
    manifest = root / 'Cargo.toml'
    manifest.write_text(original, encoding='utf-8')
    assert module.metadata(root) == []
    for key in ('description', 'repository', 'readme', 'keywords', 'categories', 'rust-version'):
        for replacement in ('', f'{key} = ""', f'{key} = " "', f'{key} = []', f'{key} = 1'):
            changed = '\n'.join(
                replacement if line.startswith(key + ' =') else line
                for line in original.splitlines()
            )
            manifest.write_text(changed, encoding='utf-8')
            found = module.metadata(root)
            assert any(key in error for error in found), (key, replacement, found)
    for replacement in ('keywords = ["a", "b", "c", "d", "e", "f"]',
                        'keywords = [""]', 'categories = [1]'):
        key = replacement.split(' =')[0]
        changed = '\n'.join(
            replacement if line.startswith(key + ' =') else line
            for line in original.splitlines()
        )
        manifest.write_text(changed, encoding='utf-8')
        assert any(key in error for error in module.metadata(root)), replacement
"#;
    let output = Command::new("python3")
        .current_dir(root)
        .args(["-I", "-c", script])
        .output()
        .expect("run package metadata regression check");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
