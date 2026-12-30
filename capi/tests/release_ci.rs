//! The platform workflow tests the unpacked crate package in each of its three jobs.
//! Given the workflow file, when its jobs are read, then native, Alpine and emulated unpack the package.
//! This test reads the repository, so it runs in tools/gate.sh only.
#![cfg(test)]

use std::fs;

fn workflow() -> String {
    fs::read_to_string(format!(
        "{}/../.github/workflows/platform-tests.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// The text of one job: from its `  name:` line to the next job or the end.
fn job(text: &str, name: &str) -> String {
    let start = text.find(&format!("\n  {name}:\n")).unwrap();
    let rest = &text[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .filter(|(i, _)| {
            rest[i + 3..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
        })
        .map(|(i, _)| i)
        .next()
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

// Scenario: each of the three jobs tests the unpacked package
#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("unpacked"), "{name}");
        assert!(body.contains("--config \"$CORE_PATCH\""), "{name}");
    }
    assert!(job(&text, "emulated").contains("cross test --release --config"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
}

// Scenario: the native and the Alpine job check for exactly one .crate file
#[test]
fn native_and_alpine_check_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        let body = job(&text, name);
        assert!(body.contains("expected exactly one .crate file"), "{name}");
        assert!(body.contains("-ne 1"), "{name}");
    }
}

// Scenario: the Windows path goes through cygpath
#[test]
fn the_windows_path_goes_through_cygpath() {
    let body = job(&workflow(), "native");
    assert!(body.contains("RUNNER_OS\" = Windows"));
    assert!(body.contains("cygpath -u"));
}
