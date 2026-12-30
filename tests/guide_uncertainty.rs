//! The example of `docs/guide/numbers-with-an-uncertainty.md`: the output of
//! `examples/guide_uncertainty.rs` must equal the text block of the page, line by line.

use std::fs;
use std::process::Command;

fn page() -> String {
    fs::read_to_string(format!(
        "{}/docs/guide/numbers-with-an-uncertainty.md",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn guide_output_equals_example_output() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let run = Command::new(cargo)
        .args([
            "run",
            "-q",
            "--offline",
            "--locked",
            "--example",
            "guide_uncertainty",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(run.status.success());
    let out = String::from_utf8(run.stdout).unwrap();
    let text = page();
    let marker = "```text\nplain:";
    let start = text.find(marker).expect("output block missing") + 8;
    let end = start + text[start..].find("```").unwrap();
    assert_eq!(text[start..end].trim_end(), out.trim_end());
}

#[test]
fn guide_starts_with_plain_call_then_second_section() {
    let text = page();
    let plain = text.find("eddington_luminosity_erg_s(1.0e8)").unwrap();
    let second = text.find("## Without uncertainty nothing changes").unwrap();
    assert!(plain < second);
}

#[test]
fn guide_is_linked() {
    let root = env!("CARGO_MANIFEST_DIR");
    for (file, needle) in [
        ("docs/guide/index.md", "numbers-with-an-uncertainty.md"),
        ("README.md", "docs/guide/numbers-with-an-uncertainty.md"),
        ("docs/pages/functions.md", "numbers-with-an-uncertainty.md"),
    ] {
        let t = fs::read_to_string(format!("{root}/{file}")).unwrap();
        assert!(t.contains(needle), "{file}");
    }
}
