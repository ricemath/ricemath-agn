//! The worked ratio example of `docs/guide/numbers-with-an-uncertainty.md`: the output of
//! `examples/guide_ratio_section.rs` must equal the text block that starts with "ratio:".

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
fn ratio_section_output_equals_example_output() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let run = Command::new(cargo)
        .args([
            "run",
            "-q",
            "--offline",
            "--locked",
            "--example",
            "guide_ratio_section",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(run.status.success());
    let out = String::from_utf8(run.stdout).unwrap();
    let text = page();
    let marker = "```text\nratio:";
    let start = text.find(marker).expect("ratio output block missing") + 8;
    let end = start + text[start..].find("```").unwrap();
    assert_eq!(text[start..end].trim_end(), out.trim_end());
}

#[test]
fn ratio_section_names_the_three_rules() {
    let text = page();
    assert!(text.contains("## When the plus-or-minus error is misleading"));
    assert!(text.contains("ratio_interval"));
    assert!(text.contains("Monte Carlo"));
    assert!(text.contains("logarithm"));
    assert!(text.contains("5 %"));
}
