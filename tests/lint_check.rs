//! The lint check fails and names the file when `#[allow]` is added to src/.

use std::fs;
use std::path::Path;
use std::process::Command;

fn run_check(root: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_lints.py"))
        .output()
        .expect("python3 runs");
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.success(), text)
}

#[test]
fn allow_attribute_in_src_fails_and_names_the_file() {
    let real = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tmp = std::env::temp_dir().join(format!("lint_check_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("tools/lint")).unwrap();
    fs::create_dir_all(tmp.join("src")).unwrap();
    fs::copy(
        real.join("tools/lint/check_lints.py"),
        tmp.join("tools/lint/check_lints.py"),
    )
    .unwrap();
    fs::copy(real.join("Cargo.toml"), tmp.join("Cargo.toml")).unwrap();
    fs::write(tmp.join("src/lib.rs"), "#![forbid(unsafe_code)]\n").unwrap();
    fs::write(tmp.join("tools/lint/baseline.txt"), "# none\n").unwrap();
    let (_, before) = run_check(&tmp);
    assert!(!before.contains("src/bad.rs"), "{before}");
    fs::write(
        tmp.join("src/bad.rs"),
        format!("#[{}(dead_code)]\nfn f() {{}}\n", "allow"),
    )
    .unwrap();
    let (ok, text) = run_check(&tmp);
    let _ = fs::remove_dir_all(&tmp);
    assert!(!ok);
    assert!(text.contains("src/bad.rs"), "{text}");
}
