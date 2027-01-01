//! Each plain public name has pins, edge coverage and a validation entry.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const PREFIX: &str = "rm_agn_";
const FORMS: [&str; 10] = [
    "_u",
    "_propagate",
    "_f32",
    "_ratio",
    "_i64",
    "_batch",
    "_exact",
    "_with",
    "_budget",
    "_u_with",
];

fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap_or_default()
}
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}
fn plain_functions() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header: String = fs::read_dir(root.join("capi/include"))
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let mut register = read("docs/bibliography/functions.toml");
    for file in fs::read_dir(root.join("docs/bibliography/functions.d"))
        .into_iter()
        .flatten()
        .flatten()
    {
        register += &fs::read_to_string(file.path()).unwrap_or_default();
        register.push('\n');
    }
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name.trim()));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    all.iter()
        .filter(|name| {
            !FORMS.iter().any(|form| {
                name.strip_suffix(form)
                    .is_some_and(|base| all.contains(base))
            })
        })
        .map(ToString::to_string)
        .collect()
}
fn missing(text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}
#[test]
fn each_function_has_a_pin_an_edge_test_and_a_place_in_the_report() {
    let report = read("docs/validation-report.json") + &read("docs/validation-gaps.tsv");
    for (what, text) in [
        ("tests/plain_api.rs", read("tests/plain_api.rs")),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
        ("the validation report", report),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}
#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}
