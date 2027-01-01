//! The gate scope program passes its own self-test (`python3 -I tools/gate_scope.py --self-test`).

use std::path::Path;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn gate_scope_self_test_passes() {
    if !Path::new(ROOT).join("tools/gate_scope.py").is_file() {
        eprintln!("tools/gate_scope.py is not here (crate package): test passes with no check");
        return;
    }
    let Ok(out) = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(ROOT)
        .output()
    else {
        eprintln!("python3 is not here: test passes with no check");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("self-test: ok"), "{text}");
}

/// Given changed repository paths, review selection keeps only their owners and prerequisites.
#[test]
fn review_scope_owners_and_rust_steps() {
    if !Path::new(ROOT).join("tools/gate_scope.py").is_file() {
        return;
    }
    let Ok(out) = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import runpy
scope = runpy.run_path('tools/gate_scope.py')
kept = scope['kept']
assert kept(['php/tests/check.php']) == {'php'}
assert kept(['tests/gate_scope.rs']) == {'rust'}
assert kept(['tools/gate.d/55-csharp-package.sh']) == {'csharp', 'vb'}
assert kept(['tools/language_gaps/php.txt']) == {'php'}
assert kept(['tools/lint/php.toml']) == {'php'}
assert kept(['AGENTS.md', 'README.md', 'docs/pages/functions.md']) == set()
assert kept(['src/lib.rs']) is None
assert kept(['capi/tests/smoke.c']) is None
assert kept(['tools/gate.d/50-basics.sh']) is None
assert kept(['unknown/file']) is None
"#,
        ])
        .current_dir(ROOT)
        .output()
    else {
        panic!("python3 runs the review scope regression");
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
