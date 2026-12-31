//! The validation report: `tools/validation_report.py --check` names a function that is in neither
//! file, and a second `--write` gives the same bytes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type Fail = Box<dyn core::error::Error>;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const NAMES: [&str; 3] = [
    "validation-report.json",
    "validation-report.md",
    "validation-gaps.tsv",
];

/// False in the unpacked crate package, which has no tools/ or spec/.
fn available() -> bool {
    Path::new(ROOT).join("tools/validation_report.py").is_file()
        && Path::new(ROOT).join("spec/functions").is_dir()
        && Command::new("python3").arg("--version").output().is_ok()
}

fn run(root: &Path, mode: &str) -> Result<Output, Fail> {
    let diffs = root.join("diffs.txt");
    Ok(Command::new("python3")
        .args(["-I", "tools/validation_report.py", mode, "--root"])
        .arg(root)
        .arg("--diffs")
        .arg(diffs)
        .current_dir(ROOT)
        .output()?)
}

fn copy_files(from: &Path, to: &Path, extension: Option<&str>) -> Result<(), Fail> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let path = entry?.path();
        let wanted = extension.is_none_or(|e| path.extension().is_some_and(|x| x == e));
        if let (true, Some(name)) = (path.is_file() && wanted, path.file_name()) {
            fs::copy(&path, to.join(name))?;
        }
    }
    Ok(())
}

/// A copy of the inputs of the tool in a temporary folder; the example output is empty there.
fn copy_root(name: &str) -> Result<PathBuf, Fail> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    drop(fs::remove_dir_all(&dir));
    for sub in ["spec/functions", "tests/data", "docs"] {
        copy_files(&Path::new(ROOT).join(sub), &dir.join(sub), None)?;
    }
    copy_files(
        &Path::new(ROOT).join("tests"),
        &dir.join("tests"),
        Some("rs"),
    )?;
    fs::write(dir.join("diffs.txt"), "")?;
    Ok(dir)
}

#[test]
fn a_function_in_neither_file_fails_the_check_and_is_named() -> Result<(), Fail> {
    if !available() {
        return Ok(());
    }
    let dir = copy_root("validation_missing")?;
    assert!(run(&dir, "--write")?.status.success());
    let gaps = dir.join("docs/validation-gaps.tsv");
    let text = fs::read_to_string(&gaps)?;
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with("binned_density\t"))
        .collect();
    let kept = kept.join("\n") + "\n";
    fs::write(&gaps, kept)?;
    let out = run(&dir, "--check")?;
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("binned_density"));
    Ok(())
}

#[test]
fn a_second_run_writes_the_same_bytes() -> Result<(), Fail> {
    if !available() {
        return Ok(());
    }
    let dir = copy_root("validation_same")?;
    let read = || -> Result<Vec<Vec<u8>>, Fail> {
        NAMES
            .iter()
            .map(|n| fs::read(dir.join("docs").join(n)).map_err(Into::into))
            .collect()
    };
    assert!(run(&dir, "--write")?.status.success());
    let first = read()?;
    assert!(run(&dir, "--write")?.status.success());
    assert_eq!(first, read()?);
    assert!(run(&dir, "--check")?.status.success());
    Ok(())
}
