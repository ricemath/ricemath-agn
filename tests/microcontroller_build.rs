//! The gate builds the library for a microcontroller, and the README names that build without claiming tests on it.

use std::fs;
use std::path::Path;

fn read(relative: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(relative)).expect("read file of the repository")
}

#[test]
fn gate_builds_for_thumbv7em_with_and_without_simd() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("--no-default-features --target thumbv7em-none-eabihf\n"));
    assert!(
        gate.contains("--no-default-features --features simd --target thumbv7em-none-eabihf\n")
    );
    assert!(gate.contains("gate: missing Rust target: thumbv7em-none-eabihf"));
}

#[test]
fn readme_names_tested_build_and_no_tests_on_target() {
    let readme = read("README.md");
    let line = "The library also runs on small processors without an operating system (tested build: ARM Cortex-M4F and M7, Rust target `thumbv7em-none-eabihf`).";
    assert!(readme.contains(line));
    let lower = readme.to_lowercase();
    assert!(!lower.contains("tests run on"));
    assert!(!lower.contains("tested on"));
    assert!(!lower.contains("tests pass on"));
}
