//! The validation report: `tools/validation_report.py --check` names a function that is in neither
//! file, and a second `--write` gives the same bytes.
#![expect(
    clippy::unwrap_used,
    reason = "test code: a failed unwrap is a failed test"
)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// False in the unpacked crate package, which has no tools/ or spec/.
fn available() -> bool {
    std::path::Path::new(ROOT)
        .join("tools/validation_report.py")
        .is_file()
        && std::path::Path::new(ROOT).join("spec/functions").is_dir()
        && Command::new("python3").arg("--version").output().is_ok()
}

fn run(args: &[&str]) -> Output {
    Command::new("python3")
        .args(["-I", "tools/validation_report.py"])
        .args(args)
        .current_dir(ROOT)
        .output()
        .unwrap()
}

fn diffs_file(dir: &std::path::Path) -> String {
    let path = dir.join("diffs.txt");
    fs::write(&path, "").unwrap();
    path.to_str().unwrap().to_string()
}

/// A copy of the inputs of the tool in a temporary folder (spec/functions, tests/data, tests/*.rs, docs).
fn copy_root(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    drop(fs::remove_dir_all(&dir));
    for sub in ["spec/functions", "tests/data", "docs"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
        for entry in fs::read_dir(format!("{ROOT}/{sub}")).unwrap() {
            let path = entry.unwrap().path();
            if path.is_file() {
                fs::copy(&path, dir.join(sub).join(path.file_name().unwrap())).unwrap();
            }
        }
    }
    for entry in fs::read_dir(format!("{ROOT}/tests")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            fs::copy(&path, dir.join("tests").join(path.file_name().unwrap())).unwrap();
        }
    }
    dir
}

#[test]
fn a_function_in_neither_file_fails_the_check_and_is_named() {
    if !available() {
        return;
    }
    let dir = copy_root("validation_missing");
    let diffs = diffs_file(&dir);
    let root = dir.to_str().unwrap();
    assert!(
        run(&["--write", "--root", root, "--diffs", &diffs])
            .status
            .success()
    );
    let gaps = dir.join("docs/validation-gaps.tsv");
    let kept: String = fs::read_to_string(&gaps)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with("binned_density\t"))
        .map(|l| format!("{l}\n"))
        .collect();
    fs::write(&gaps, kept).unwrap();
    let out = run(&["--check", "--root", root, "--diffs", &diffs]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("binned_density"));
}

#[test]
fn a_second_run_writes_the_same_bytes() {
    if !available() {
        return;
    }
    let dir = copy_root("validation_same");
    let diffs = diffs_file(&dir);
    let root = dir.to_str().unwrap();
    let names = [
        "validation-report.json",
        "validation-report.md",
        "validation-gaps.tsv",
    ];
    assert!(
        run(&["--write", "--root", root, "--diffs", &diffs])
            .status
            .success()
    );
    let first: Vec<Vec<u8>> = names
        .iter()
        .map(|n| fs::read(dir.join("docs").join(n)).unwrap())
        .collect();
    assert!(
        run(&["--write", "--root", root, "--diffs", &diffs])
            .status
            .success()
    );
    let second: Vec<Vec<u8>> = names
        .iter()
        .map(|n| fs::read(dir.join("docs").join(n)).unwrap())
        .collect();
    assert_eq!(first, second);
    assert!(
        run(&["--check", "--root", root, "--diffs", &diffs])
            .status
            .success()
    );
}
