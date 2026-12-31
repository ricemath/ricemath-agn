//! Tests of `tools/bibliography.py --check` on a small sample tree (tests/bibliography/sample).
//! Each test copies the sample to a temporary folder, breaks one rule and expects the check to fail
//! with the name of the problem. Each test runs in well under a second.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", flag, "--root"])
        .arg(root)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A sample tree whose written files are up to date.
fn sample(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("bibliography-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy_tree(Path::new("tests/bibliography/sample"), &root);
    assert!(run(&root, "--write").0, "write of the sample");
    root
}

fn edit(root: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let path = root.join(rel);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, f(text)).unwrap();
}

fn fails_with(name: &str, rel: &str, f: impl FnOnce(String) -> String, needle: &str) {
    let root = sample(name);
    edit(&root, rel, f);
    let (ok, err) = run(&root, "--check");
    assert!(!ok, "the check must fail: {name}");
    assert!(
        err.contains(needle),
        "stderr of {name} lacks `{needle}`: {err}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn sample_passes() {
    let root = sample("pass");
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn new_public_function_without_entry_fails_and_is_named() {
    fails_with(
        "noentry",
        "src/m.rs",
        |t| t + "\npub fn gamma() {}\n",
        "gamma",
    );
}

#[test]
fn complete_function_in_gap_list_fails() {
    fails_with(
        "complete",
        "docs/missing-citations.txt",
        |t| t + "alpha\tx\n",
        "alpha",
    );
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    fails_with(
        "firstgaps",
        "docs/bibliography/first-gaps.txt",
        |_| String::new(),
        "beta",
    );
}

#[test]
fn incomplete_function_missing_from_gap_list_fails() {
    fails_with(
        "incomplete",
        "docs/missing-citations.txt",
        |_| String::new(),
        "beta",
    );
}

#[test]
fn name_not_in_source_fails() {
    fails_with(
        "nosrc",
        "src/m.rs",
        |t| t.replace("pub fn beta", "fn beta"),
        "beta",
    );
}

#[test]
fn ref_to_unknown_work_fails() {
    fails_with(
        "nowork",
        "docs/bibliography/functions.toml",
        |t| {
            t.replace(
                "work = \"smith2000\", locator = \"Eq. 1\"",
                "work = \"nobody1999\", locator = \"Eq. 1\"",
            )
        },
        "nobody1999",
    );
}

#[test]
fn via_without_via_key_fails() {
    fails_with(
        "via",
        "docs/bibliography/functions.toml",
        |t| t.replace("read = \"direct\"", "read = \"via\""),
        "via",
    );
}

#[test]
fn missing_heading_fails() {
    fails_with(
        "heading",
        "docs/methods/m.md",
        |t| t.replace("## alpha", "## other"),
        "heading",
    );
}

#[test]
fn direct_ref_without_locator_fails() {
    fails_with(
        "locator",
        "docs/bibliography/functions.toml",
        |t| t.replace("locator = \"Eq. 1\"", "locator = \"\""),
        "locator",
    );
}

#[test]
fn written_file_that_differs_fails() {
    fails_with(
        "written",
        "src/m.rs",
        |t| t.replacen("# References", "# Refs", 1),
        "differs",
    );
}

#[test]
fn made_files_are_written_and_not_compared() {
    let root = sample("made");
    edit(&root, "docs/pages/bibliography.md", |t| t + "extra\n");
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    let page = fs::read_to_string(root.join("docs/pages/bibliography.md")).unwrap();
    assert!(page.contains("## Sources and methods") && !page.ends_with("extra\n"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn spec_that_claims_more_than_the_register_fails() {
    let root = sample("spec");
    fs::create_dir_all(root.join("spec/functions")).unwrap();
    fs::write(
        root.join("spec/functions/beta.yaml"),
        "name: beta\nwork: smith2000\ncitation: smith2000; read: direct\n",
    )
    .unwrap();
    let (ok, err) = run(&root, "--check");
    assert!(!ok && err.contains("beta"), "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn generated_forms_inherit_the_plain_citation() {
    if !Path::new("tools").is_dir() {
        println!("repository check skipped: tools/ is absent");
        return;
    }
    // Given generated forms, when citations are checked, then their plain citation suffices.
    let root = sample("generated");
    fs::create_dir_all(root.join("src/generated")).unwrap();
    fs::write(
        root.join("src/generated/m.rs"),
        "pub fn alpha_f32(x: f32) -> f32 { x }\npub fn alpha_ratio(x: i64) -> i64 { x }\n",
    )
    .unwrap();
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
}

#[test]
fn handwritten_number_form_still_needs_a_citation() {
    if !Path::new("tools").is_dir() {
        println!("repository check skipped: tools/ is absent");
        return;
    }
    // Given a hand-written form, when citations are checked, then it still needs an entry.
    fails_with(
        "handwritten-form",
        "src/m.rs",
        |text| text + "\npub fn alpha_f32(x: f32) -> f32 { x }\n",
        "alpha_f32",
    );
}
