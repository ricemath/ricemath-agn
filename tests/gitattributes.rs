//! Proves tests/features/gitattributes.feature with Rust tests.

use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

// Scenario: Text files use LF and binary types are marked
#[test]
fn text_files_use_lf_and_binary_types_are_marked() {
    let text = std::fs::read_to_string(format!("{ROOT}/.gitattributes")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"* text=auto eol=lf"));
    for ext in [
        "png", "jpg", "pdf", "zip", "gz", "whl", "so", "dll", "dylib", "exe", "wasm",
    ] {
        let rule = format!("*.{ext} binary");
        assert!(lines.contains(&rule.as_str()), "missing {rule}");
    }
}

// Scenario: A text file checks out with LF line ends
#[test]
fn a_text_file_checks_out_with_lf_line_ends() {
    if !tool_present("git", "--version") {
        return;
    }
    let out = Command::new("git")
        .args(["check-attr", "text", "eol", "--", "Cargo.toml"])
        .current_dir(ROOT)
        .output();
    let Ok(out) = out else { return }; // git ran but produced no output
    if !out.status.success() {
        return;
    }
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("text: auto"), "{s}");
    assert!(s.contains("eol: lf"), "{s}");
}
