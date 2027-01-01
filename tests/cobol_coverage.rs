//! The COBOL package in cobol/: the coverage test of the C header, the mutation of a copy, and the user page.
//! The names come from `capi/include/ricemath_agn.h`; the test fails when it finds none.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// The names of the functions of the C header, `rm_agn_*` followed by `(`, in the order of the file.
fn header_names() -> Vec<String> {
    let text = fs::read_to_string(root().join("capi/include/ricemath_agn.h")).expect("header");
    let mut names = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("int32_t ") {
            if let Some(end) = rest.find('(') {
                if rest.starts_with("rm_agn_") {
                    names.push(rest[..end].to_string());
                }
            }
        }
    }
    assert!(!names.is_empty(), "no function found in the C header");
    names
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// True when `name` is in `text` as a whole word (so `rm_agn_x` is not found in `rm_agn_x_u`).
fn has_word(text: &str, name: &str) -> bool {
    let bytes = text.as_bytes();
    text.match_indices(name).any(|(i, _)| {
        let before = i == 0 || !is_word_byte(bytes[i - 1]);
        let after = i + name.len() >= bytes.len() || !is_word_byte(bytes[i + name.len()]);
        before && after
    })
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read_dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            collect(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// The text of the files of cobol/ that give the functions: not the user page, not the C shim.
fn cobol_sources() -> Vec<String> {
    let mut paths = Vec::new();
    collect(&root().join("cobol"), &mut paths);
    paths.sort();
    paths
        .iter()
        .filter(|p| p.file_name().and_then(|n| n.to_str()) != Some("README.md"))
        .filter(|p| p.extension().and_then(|e| e.to_str()) != Some("c"))
        .filter(|p| p.extension().and_then(|e| e.to_str()) != Some("expected"))
        .map(|p| fs::read_to_string(p).expect("cobol file"))
        .collect()
}

/// The names that the user page leaves out with a reason: lines `not-in-cobol: <name>: <reason>`.
fn declared_gaps(readme: &str) -> Vec<(String, String)> {
    readme
        .lines()
        .filter_map(|l| l.strip_prefix("not-in-cobol: "))
        .filter_map(|l| l.split_once(": "))
        .map(|(n, r)| (n.to_string(), r.to_string()))
        .collect()
}

/// The functions that neither the sources nor the user page (with a real reason) give.
fn missing(names: &[String], sources: &[String], readme: &str) -> Vec<String> {
    let gaps = declared_gaps(readme);
    names
        .iter()
        .filter(|n| !sources.iter().any(|s| has_word(s, n)))
        .filter(|n| {
            !gaps.iter().any(|(g, reason)| {
                g == *n && !reason.trim().is_empty() && !reason.contains("not written yet")
            })
        })
        .cloned()
        .collect()
}

fn readme() -> String {
    fs::read_to_string(root().join("cobol/README.md")).expect("cobol/README.md")
}

#[test]
fn every_function_of_the_header_is_in_cobol() {
    let names = header_names();
    let lacking = missing(&names, &cobol_sources(), &readme());
    assert!(
        lacking.is_empty(),
        "functions that cobol/ lacks: {lacking:?}"
    );
    // Each plain form and each uncertain form is a name of its own in the header.
    assert!(
        names.iter().any(|n| n.ends_with("_u")),
        "the header has no _u form"
    );
    assert!(
        names.iter().any(|n| n.ends_with("_propagate")),
        "the header has no _propagate form"
    );
}

#[test]
fn a_copy_without_one_function_fails_and_names_it() {
    let all_names = header_names();
    let page = readme();
    let names: Vec<_> = all_names
        .iter()
        .filter(|n| !page.contains(&format!("not-in-cobol: {n}:")))
        .cloned()
        .collect();
    let sources = cobol_sources();
    let plain = names
        .iter()
        .find(|n| n.ends_with("_u"))
        .expect("a _u name")
        .clone();
    for victim in [
        names[names.len() / 2].clone(),
        plain,
        names.last().unwrap().clone(),
    ] {
        let copy: Vec<String> = sources
            .iter()
            .map(|s| {
                s.lines()
                    .filter(|l| !has_word(l, &victim))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect();
        assert_eq!(
            missing(&names, &copy, &readme()),
            vec![victim.clone()],
            "victim {victim}"
        );
    }
}

#[test]
fn a_reason_that_says_not_written_yet_does_not_count() {
    let names = vec!["rm_agn_a".to_string(), "rm_agn_b".to_string()];
    let sources = vec!["CALL \"rm_agn_a\"".to_string()];
    let page = "not-in-cobol: rm_agn_b: not written yet";
    assert_eq!(
        missing(&names, &sources, page),
        vec!["rm_agn_b".to_string()]
    );
    let page = "not-in-cobol: rm_agn_b: a C varargs function that COBOL cannot call";
    assert_eq!(missing(&names, &sources, page), Vec::<String>::new());
}

#[test]
fn the_user_page_has_the_mark_the_example_and_its_output() {
    let page = readme();
    assert!(page.starts_with("<!-- user-page -->"));
    let expected = fs::read_to_string(root().join("cobol/examples/example.expected"))
        .expect("expected output");
    assert_ne!(expected.trim(), "");
    assert!(
        page.contains(expected.trim_end()),
        "the output of the example is not on the page"
    );
    let source = fs::read_to_string(root().join("cobol/examples/example.cob")).expect("example");
    assert!(
        page.contains(source.trim_end()),
        "the example is not on the page"
    );
    let lower = page.to_lowercase();
    for word in ["crates.io", "pypi", "registry"] {
        assert!(
            !lower.contains(word),
            "the page names a package registry: {word}"
        );
    }
}

#[test]
fn the_functions_of_the_page_are_all_the_functions_of_the_header() {
    let page = readme();
    for name in header_names()
        .iter()
        .filter(|n| !n.starts_with("rm_agn_settings_"))
    {
        let paragraph = format!("`{}`", name.to_uppercase().replace('_', "-"));
        assert!(
            page.contains(&paragraph)
                || page.contains(&format!(
                    "not-in-cobol: {name}: the forms of this language come with its own task"
                )),
            "the page lacks {paragraph}"
        );
    }
}
