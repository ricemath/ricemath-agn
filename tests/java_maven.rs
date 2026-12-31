//! Packaging contracts for the Java distribution.
use std::{env, fs, path::PathBuf, process::Command};

fn root() -> Option<PathBuf> {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    if !root.join("java").is_dir() {
        eprintln!("Java package is absent from the unpacked crate; skipping repository check");
        return None;
    }
    Some(root)
}

// Given Maven metadata, when versions differ, then the gate checker rejects the POM.
#[test]
fn gate_rejects_mismatched_pom_version() {
    let Some(root) = root() else { return };
    if !root.join("tools").is_dir() {
        eprintln!("Tools folder is absent from the unpacked crate; skipping repository check");
        return;
    }
    let checker = root.join("tools/check_java_maven.py");
    assert!(checker.is_file(), "Java Maven gate checker is missing");
    let output = Command::new("python3")
        .args(["-I"])
        .arg(checker)
        .arg("--self-test")
        .output()
        .expect("run Maven checker self-test");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

// Given this checkout, when Maven packaging is inspected, then it bundles the existing Java sources.
#[test]
fn pom_packages_existing_sources_and_native_resources() {
    let Some(root) = root() else { return };
    let pom = fs::read_to_string(root.join("java/pom.xml")).expect("Java POM");
    for expected in [
        "<artifactId>ricemath-agn</artifactId>",
        "<sourceDirectory>src</sourceDirectory>",
        "${project.basedir}/generated",
        "src/main/resources",
        "maven-source-plugin",
        "maven-javadoc-plugin",
    ] {
        assert!(pom.contains(expected), "POM missing {expected}");
    }
    assert!(!pom.contains("<dependencies>"));
}
