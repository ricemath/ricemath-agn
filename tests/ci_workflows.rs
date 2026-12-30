//! Reads the workflow files of .github/workflows/ and checks the pins and the names.
//! Given the workflow files, when each line is read, then the rules of the task hold.

use std::fs;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn workflows() -> Vec<(String, String)> {
    let dir = format!("{ROOT}/.github/workflows");
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    out.sort();
    out
}

fn text(name: &str) -> String {
    fs::read_to_string(format!("{ROOT}/.github/workflows/{name}")).unwrap()
}

fn toml_name(path: &str) -> String {
    let body = fs::read_to_string(format!("{ROOT}/{path}")).unwrap();
    let line = body.lines().find(|l| l.starts_with("name = ")).unwrap();
    line.split('"').nth(1).unwrap().to_string()
}

// Scenario: each action has a full commit id
#[test]
fn every_action_has_a_full_commit_id() {
    let files = workflows();
    assert!(files.len() >= 6, "expected the workflow files");
    for (name, body) in &files {
        for line in body.lines() {
            let line = line.trim_start_matches([' ', '-']).trim_start();
            let Some(rest) = line.strip_prefix("uses:") else {
                continue;
            };
            let target = rest.split('#').next().unwrap().trim();
            if target.starts_with("./") {
                continue;
            }
            let (_, id) = target
                .split_once('@')
                .unwrap_or_else(|| panic!("{name}: no pin: {target}"));
            assert!(
                id.len() == 40
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                "{name}: not a full commit id: {target}"
            );
        }
    }
}

// Scenario: no workflow uses a workflow of another repository
#[test]
fn no_workflow_uses_a_ricemath_repository() {
    for (name, body) in workflows() {
        assert!(
            !body.contains("uses: ricemath/"),
            "{name}: uses a ricemath repository"
        );
    }
}

// Scenario: no retired runner is named
#[test]
fn no_retired_runner_is_named() {
    for (name, body) in workflows() {
        for retired in ["macos-13", "macos-14"] {
            assert!(!body.contains(retired), "{name}: names {retired}");
        }
    }
}

// Scenario: the gate runs only when this repository is public, and no step hides a failure
#[test]
fn gate_runs_only_when_public_without_step_conditions() {
    let body = text("ci.yml");
    let gate = body
        .lines()
        .skip_while(|line| line.trim() != "gate:")
        .skip(1)
        .take_while(|line| !line.starts_with("  ") || line.starts_with("    "));
    let gate: Vec<&str> = gate.collect();
    let expected = "if: ${{ !github.event.repository.private }}";
    let mut matching_job_conditions = 0;
    for line in &gate {
        let indentation = line.len() - line.trim_start().len();
        if indentation == 4 && line.trim_start().starts_with("if:") {
            matching_job_conditions += 1;
            assert_eq!(
                line.trim_start().split('#').next().unwrap().trim(),
                expected
            );
        }
        assert!(
            !line.trim_start().starts_with("if:") || indentation == 4,
            "a step condition can hide a failure: {line}"
        );
    }
    assert_eq!(
        matching_job_conditions, 1,
        "gate must have exactly one condition"
    );
}

// Scenario: the workflows name the crates and packages of this repository
#[test]
fn names_are_those_of_this_repository() {
    let crate_name = toml_name("Cargo.toml");
    let capi = toml_name("capi/Cargo.toml");
    let wasm = toml_name("wasm/Cargo.toml");
    let python = toml_name("python/pyproject.toml");
    assert_eq!(crate_name, "ricemath-agn");
    assert_eq!(python, "pyrmathagn");

    let tests = text("release-ci.yml");
    assert!(tests.contains("uses: ./.github/workflows/platform-tests.yml"));
    for (key, value) in [
        ("crate-name", &crate_name),
        ("c-library-package", &capi),
        ("wasm-package", &wasm),
    ] {
        assert!(
            tests.contains(&format!("{key}: {value}\n")),
            "release-ci.yml: {key}"
        );
    }

    let wheels = text("wheels.yml");
    assert!(wheels.contains("uses: ./.github/workflows/platform-wheels.yml"));
    let stem = capi.replace('-', "_");
    for (key, value) in [
        ("python-package", python.as_str()),
        ("package-kind", "ctypes"),
        ("library-stem", stem.as_str()),
        ("c-library-package", capi.as_str()),
        ("c-library-dir", "capi"),
    ] {
        assert!(
            wheels.contains(&format!("{key}: {value}\n")),
            "wheels.yml: {key}"
        );
    }
    assert!(wheels.contains("python/tests"));

    let release = text("c-release.yml");
    assert!(release.contains(&format!("LIB_CAPI_PACKAGE: {capi}\n")));
    assert!(release.contains(&format!("LIB_CAPI_FILE: {stem}\n")));
    assert!(release.contains("LIB_HEADER: ricemath_agn.h\n"));
    assert!(!release.contains("roots"));
    assert!(fs::metadata(format!("{ROOT}/capi/include/ricemath_agn.h")).is_ok());
}

// Scenario: only a tag publishes; the wheel and test callers have no publish job
#[test]
fn only_a_tag_publishes() {
    let release = text("c-release.yml");
    assert!(
        release
            .contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
    for name in ["release-ci.yml", "wheels.yml"] {
        let body = text(name);
        assert!(
            body.contains("workflow_dispatch:") && body.contains("tags: [\"v*\"]"),
            "{name}"
        );
        assert!(!body.contains("\n  publish"), "{name} has a publish job");
        assert!(!body.contains("pypi-publish"), "{name} uploads to PyPI");
    }
}
