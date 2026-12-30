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
