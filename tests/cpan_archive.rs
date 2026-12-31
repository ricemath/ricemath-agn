//! Repository checks for the CPAN archive and its release workflow.
use std::{fs, path::Path};

// Given the checkout, when CPAN metadata is inspected, then it describes this distribution.
#[test]
fn cpan_metadata_and_archive_contents() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("CPAN repository checks skipped: perl/ is absent from the crate archive");
        return;
    }
    let manifest = fs::read_to_string(root.join("perl/MANIFEST")).unwrap();
    for file in [
        "Changes",
        "LICENSE",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "README.md",
        "t/loader.t",
    ] {
        assert!(
            manifest.lines().any(|line| line == file),
            "MANIFEST lacks {file}"
        );
        assert!(root.join("perl").join(file).is_file(), "missing {file}");
    }
    let makefile = fs::read_to_string(root.join("perl/Makefile.PL")).unwrap();
    for required in [
        "Kevin J. Rice <info@ricemath.com>",
        "apache_2_0",
        "FFI::CheckLib",
        "META_MERGE",
    ] {
        assert!(makefile.contains(required), "metadata lacks {required}");
    }
    assert!(
        !makefile.contains("'Alien::RiceMath' =>"),
        "Alien must remain optional"
    );
}

// Given the checkout, when the workflow is inspected, then only matching tags publish tested archives.
#[test]
fn cpan_workflow_tests_and_guards_publication() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").is_dir() {
        eprintln!("CPAN workflow checks skipped: .github/ is absent from the crate archive");
        return;
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/cpan.yml")).unwrap();
    for required in [
        "Math-RiceMath-Agn-",
        "ricemath-agn-capi",
        "RICEMATH_CAPI_LIB=",
        "make distcheck",
        "make test",
        "needs: test",
        "environment: cpan",
        "if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/perl-v'))",
        "tag version",
        "MetaCPAN returned HTTP",
        "steps.metacpan.outputs.exists != 'true'",
    ] {
        assert!(workflow.contains(required), "workflow lacks {required}");
    }
    assert!(!workflow.contains("Beams"));
}
