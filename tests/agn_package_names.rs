//! Reads the Go module file, the Go package comment and the Ada package file at run time.
//! Given the Go module and the Ada package file, when the check runs, then the names and fields of the task text are there.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    // The unpacked crate has no go/ or ada/ folder: the check is then skipped.
    if !root.join("go").is_dir() || !root.join("ada").is_dir() {
        eprintln!("Go or Ada folder is absent from the unpacked crate; skipping repository check");
        return None;
    }
    Some(root)
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

// Scenario: the Go module has its final path
#[test]
fn go_module_is_ricemath_agn() {
    let Some(root) = root() else { return };
    let gomod = read(&root, "go/go.mod");
    assert_eq!(gomod.lines().next(), Some("module ricemath.com/agn"));
}

// Scenario: the Go package comment names the calculations and the function list
#[test]
fn go_doc_has_package_comment() {
    let Some(root) = root() else { return };
    let doc = read(&root, "go/doc.go");
    assert!(
        doc.starts_with("// Package agn "),
        "doc.go starts with the package comment"
    );
    assert!(
        doc.contains("Eddington"),
        "the comment names what is calculated"
    );
    assert!(
        doc.contains("Functions"),
        "the comment says where the functions are listed"
    );
    assert!(doc.contains("package agn\n"), "doc.go is in package agn");
}

// Scenario: the Ada package has its fixed author and maintainer fields
#[test]
fn ada_package_authors_and_maintainers() {
    let Some(root) = root() else { return };
    let alire = read(&root, "ada/alire.toml");
    let lines: Vec<&str> = alire.lines().collect();
    assert!(
        lines.contains(&r#"authors = ["Kevin J. Rice"]"#),
        "authors field"
    );
    assert!(
        lines.contains(&r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#),
        "maintainers field"
    );
    assert!(
        lines.iter().any(|l| l.starts_with("maintainers-logins = ")),
        "logins field kept"
    );
}
