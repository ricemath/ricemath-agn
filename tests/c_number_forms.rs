//! Shared-index coverage of the C number forms and their generated example calls.
use std::{collections::BTreeMap, fs, path::Path};

#[test]
fn every_index_form_has_a_c_export_and_example_or_a_page_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    check_number_forms(root);
}

fn check_number_forms(root: &Path) {
    // The Rust package contains neither the bindings nor the repository tools.
    // A checkout must still fail if any coverage input is missing.
    if !root.join("capi").exists() && !root.join("tools").exists() {
        return;
    }
    let read = |p: &str| {
        fs::read_to_string(root.join(p)).unwrap_or_else(|error| panic!("{p}: {error}"))
    };
    let index = read("docs/number-forms.tsv");
    let manifest = read("docs/c-number-forms.tsv");
    let header = read("capi/include/ricemath_agn.h");
    let examples = read("capi/tests/number_forms_generated.rs");
    let page = read("docs/c-api.md");
    let rows: BTreeMap<_, _> = manifest
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            ((cells[0], cells[1]), cells)
        })
        .collect();
    for line in index.lines().skip(1) {
        let source: Vec<_> = line.split('\t').collect();
        let row = rows.get(&(source[0], source[1])).expect("C coverage row");
        for (index_column, c_column, suffix) in [(3, 2, "f32"), (5, 3, "ratio"), (6, 4, "i64")] {
            let name = format!("rm_agn_{}_{}", source[1], suffix);
            if source[index_column] == "-" {
                assert_eq!(row[c_column], "-", "{name}");
                assert!(!header.contains(&format!(" {name}(")), "{name}");
            } else if row[c_column] == "-" {
                assert!(!row[5].is_empty(), "{name}: no reason");
                assert!(
                    page.contains(&format!("`{}`", source[1])),
                    "{name}: no page reason"
                );
            } else {
                assert_eq!(row[c_column], name);
                assert!(header.contains(&format!(" {name}(")), "{name}: no export");
                assert!(
                    examples.contains(&format!("fn {}_{}_example()", source[1], suffix)),
                    "{name}: no example"
                );
            }
        }
    }
}

// Given an unpacked Rust package, when C coverage runs, then absent repository files are not required.
#[test]
fn unpacked_crate_does_not_require_c_binding_files() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-number-forms-package");
    fs::create_dir_all(&root).unwrap();
    assert!(!root.join("capi").exists());
    assert!(!root.join("tools").exists());
    check_number_forms(&root);
}

// Given a checkout, when coverage inputs are missing, then the coverage test still fails.
#[test]
#[should_panic(expected = "docs/number-forms.tsv:")]
fn checkout_still_requires_coverage_inputs() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-number-forms-incomplete-checkout");
    fs::create_dir_all(root.join("tools")).unwrap();
    check_number_forms(&root);
}
