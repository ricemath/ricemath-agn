//! The gate check `tools/check_exact_numbers.py` of the repository: it names file, line and literal,
//! and it passes on the repository. These tests start python3, so they are not in the crate package.
#![cfg(test)]

use std::fs;
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

#[test]
fn the_check_names_file_line_and_literal() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = std::env::temp_dir().join(format!("ricemath_agn_exact_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sample.rs");
    fs::write(&file, "fn third() -> f64 {\n    0.3333333333333333\n}\n").unwrap();
    let run = Command::new("python3")
        .args(["-I", "tools/check_exact_numbers.py", "--src"])
        .arg(&dir)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&run.stdout).into_owned();
    fs::remove_dir_all(&dir).unwrap();
    assert!(!run.status.success(), "{out}");
    assert!(out.contains("sample.rs:2:"), "{out}");
    assert!(out.contains("0.3333333333333333"), "{out}");
}

#[test]
fn the_check_passes_on_the_repository() {
    if !tool_present("python3", "--version") {
        return;
    }
    let run = Command::new("python3")
        .args(["-I", "tools/check_exact_numbers.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}
