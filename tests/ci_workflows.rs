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

// Scenario: only a tag publishes; the crate test caller has no publish job
#[test]
fn only_a_tag_publishes() {
    let release = text("c-release.yml");
    assert!(
        release
            .contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
    let body = text("release-ci.yml");
    assert!(
        body.contains("workflow_dispatch:") && body.contains("tags: [\"v*\"]"),
        "release-ci.yml"
    );
    assert!(
        !body.contains("\n  publish"),
        "release-ci.yml has a publish job"
    );
    assert!(
        !body.contains("pypi-publish"),
        "release-ci.yml uploads to PyPI"
    );
}

// The job `publish` of wheels.yml as text: its header line and its indented lines.
fn publish_job(body: &str) -> Vec<&str> {
    body.lines()
        .skip_while(|line| *line != "  publish:")
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with("    "))
        .collect()
}

// Scenario: the job publish needs the job wheels, runs only for a py-v tag, uses the environment pypi,
// and is the only job with id-token: write
#[test]
fn publish_job_is_gated_by_py_v_tag_only() {
    let body = text("wheels.yml");
    assert!(body.contains("tags: [\"py-v*\"]"));
    assert!(
        !body.contains("tags: [\"v*\"]"),
        "wheels.yml starts on a v tag"
    );
    assert!(body.contains("workflow_dispatch:"));
    let job = publish_job(&body);
    assert!(!job.is_empty(), "wheels.yml has no publish job");
    assert!(job.contains(&"    needs: wheels"));
    assert!(job.contains(&"    if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(job.contains(&"    environment: pypi"));
    assert_eq!(
        body.matches("id-token: write").count(),
        1,
        "only one job has id-token: write"
    );
    assert!(job.contains(&"      id-token: write"));
}

// Scenario: a manual run does not start the job publish
#[test]
fn manual_run_does_not_publish() {
    let body = text("wheels.yml");
    let job = publish_job(&body);
    let condition = job
        .iter()
        .find_map(|line| line.trim_start().strip_prefix("if: "))
        .expect("publish has a condition");
    // On a manual run github.ref is a branch, so the condition does not hold.
    let prefix = "startsWith(github.ref, 'refs/tags/py-v')";
    assert_eq!(condition, prefix);
    for manual_ref in ["refs/heads/main", "refs/heads/task/x"] {
        assert!(!manual_ref.starts_with("refs/tags/py-v"));
    }
}

// The version step of the job publish, as a script (the lines of its run block, dedented).
fn version_script(body: &str) -> String {
    let job = publish_job(body);
    let start = job
        .iter()
        .position(|line| line.contains("The version of each wheel is the version of the tag"))
        .expect("version step");
    let run = job[start..]
        .iter()
        .position(|line| line.trim_start() == "run: |")
        .expect("run block")
        + start;
    let mut out = String::new();
    for line in &job[run + 1..] {
        if !line.is_empty() && !line.starts_with("          ") {
            break;
        }
        out.push_str(line.get(10..).unwrap_or(""));
        out.push('\n');
    }
    out
}

// Scenario: a wheel with another version than the tag makes the version step end with an error
#[test]
fn version_step_rejects_a_wheel_of_another_version() {
    let script = version_script(&text("wheels.yml"));
    let dir = std::env::temp_dir().join(format!("ricemath-agn-version-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("dist")).unwrap();
    fs::write(dir.join("script.sh"), &script).unwrap();
    let run = |wheel: &str, tag: &str| {
        let _ = fs::remove_dir_all(dir.join("dist"));
        fs::create_dir_all(dir.join("dist")).unwrap();
        fs::write(dir.join("dist").join(wheel), b"").unwrap();
        std::process::Command::new("bash")
            .arg("script.sh")
            .current_dir(&dir)
            .env("GITHUB_REF_NAME", tag)
            .status()
            .unwrap()
            .success()
    };
    assert!(run("pyrmathagn-0.1.0-py3-none-any.whl", "py-v0.1.0"));
    assert!(!run("pyrmathagn-0.2.0-py3-none-any.whl", "py-v0.1.0"));
    let _ = fs::remove_dir_all(&dir);
}

// Scenario: the publish job uses full commit ids and python/pyproject.toml names the repository address
#[test]
fn pyproject_names_the_repository_and_keeps_the_version() {
    let body = fs::read_to_string(format!("{ROOT}/python/pyproject.toml")).unwrap();
    assert!(body.contains("[project.urls]"));
    assert!(body.contains("Homepage = \"https://ricemath.com\""));
    assert!(body.contains("Repository = \"https://github.com/ricemath/ricemath-agn\""));
    assert!(body.contains("version = \"0.1.0\""));
}

// Scenario: the gate job runs in the shared image by digest and the setup script fetches the locked crates
#[test]
fn gate_runs_in_the_shared_image() {
    let body = text("ci.yml");
    assert!(body.contains("\npermissions:\n  contents: read\n"));
    assert!(body.contains(
        "image: ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed"
    ));
    assert!(body.contains("run: bash .github/workflows/gate-setup.sh"));
    assert!(body.contains("run: tools/gate.sh"));
    assert!(!body.contains("octave"));
    assert!(!body.contains("dtolnay/rust-toolchain"));
    let setup = fs::read_to_string(format!("{ROOT}/.github/workflows/gate-setup.sh")).unwrap();
    assert!(setup.contains("cargo fetch --locked --manifest-path"));
    assert!(setup.contains("git ls-files '*Cargo.lock'"));
}

// Scenario: the matrix of c-release.yml has Windows on ARM and the levels v3 and v4; baseline names stay
#[test]
fn c_release_matrix_has_arm_windows_and_levels() {
    let release = text("c-release.yml");
    assert!(release.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n            shared: dll\n            static: lib\n            level: baseline"));
    assert_eq!(release.matches("level: baseline").count(), 6);
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let entry = format!("target: {target}\n            os: ");
            assert!(release.contains(&entry));
            assert!(release.contains(&format!(
                "level: {level}\n            rustflags: \"-C target-cpu={level} -C target-feature=-fma\"\n"
            )));
        }
    }
    assert_eq!(release.matches("level: x86-64-v").count(), 4);
    assert!(!release.contains("target-cpu=native"));
    assert!(release.contains("-arch=$arch"));
    assert!(release.contains("\"${LIB_CAPI_PACKAGE}-${version}-${TARGET}\""));
    assert!(release.contains("-eq 10"));
}

// Scenario: the npm workflow publishes only for a tag npm-v*, with trusted publishing; a manual run is a dry run
#[test]
fn npm_workflow_publishes_only_for_a_tag_and_a_manual_run_is_a_dry_run() {
    if !std::path::Path::new(&format!("{ROOT}/.github/workflows")).is_dir() {
        println!("no .github/workflows folder here (unpacked crate): skipped");
        return;
    }
    let body = text("npm.yml");
    assert!(body.contains("tags: ['npm-v*']"));
    assert!(body.contains("workflow_dispatch:"));
    assert!(
        !body.contains("tags: ['v*']") && !body.contains("tags: [\"v*\"]"),
        "npm.yml starts on a v tag"
    );
    let job = publish_job(&body);
    assert!(!job.is_empty(), "npm.yml has no publish job");
    assert!(job.contains(&"    needs: build"));
    assert!(
        job.contains(&"    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')")
    );
    assert!(job.contains(&"    environment: npm"));
    assert!(job.contains(&"      id-token: write"));
    assert_eq!(
        body.matches("id-token: write").count(),
        1,
        "only the publish job has id-token: write"
    );
    assert_eq!(
        body.matches("npm publish").count(),
        2,
        "one dry run, one publish"
    );
    assert!(body.contains("if: github.event_name == 'workflow_dispatch'"));
    assert!(body.contains("npm publish --dry-run --access public"));
    assert!(!job.iter().any(|l| l.contains("--dry-run")));
    assert!(job.iter().any(|l| l.contains("npm publish --provenance")));
    assert!(!body.contains("NODE_AUTH_TOKEN") && !body.contains("secrets."));
}

// Scenario: Maven bundles exactly five platforms and replays the jar before a tag can publish.
#[test]
fn maven_bundles_native_platforms_before_publishing() {
    let root = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"),
    );
    let folder = root.join(".github/workflows");
    if !folder.is_dir() {
        eprintln!("Workflow folder is absent from the unpacked crate; skipping repository check");
        return;
    }
    let body = fs::read_to_string(folder.join("maven.yml")).expect("Maven workflow");
    assert!(!body.contains("beams"));
    assert_eq!(body.matches("            platform: ").count(), 5);
    for platform in [
        "linux-x86_64",
        "linux-aarch64",
        "macos-x86_64",
        "macos-aarch64",
        "windows-x86_64",
    ] {
        assert!(body.contains(&format!("platform: {platform}\n")));
    }
    assert!(body.contains("-p ricemath-agn-capi"));
    assert!(body.contains("tools/check_java_maven.py"));
    assert!(body.contains("java/test/com/ricemath/agn/Check.java"));
    assert!(body.contains("java/test/com/ricemath/agn/ReplayTest.java"));
    assert!(body.contains("env -u RMJ_LIBRARY -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH"));
    assert!(body.contains("-u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS"));
    assert!(body.contains("com.ricemath.agn.ReplayTest"));
    let job = publish_job(&body);
    assert!(job.contains(&"    needs: [assemble, replay]"));
    assert!(
        job.contains(
            &"    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"
        )
    );
    assert!(job.contains(&"    environment: maven-central"));
    assert!(body.contains("com/ricemath/ricemath-agn/{version}"));
}
