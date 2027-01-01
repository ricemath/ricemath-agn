//! Coverage of the C header by excel-xll/: each function has its Excel form (plain and uncertain), or the user page
//! names it with a reason. The check reads the header, so a new function of the header fails the test until it is added.

use std::collections::BTreeSet;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

const DERIVED: [&str; 8] = [
    "_with",
    "_u",
    "_propagate",
    "_budget",
    "_batch",
    "_f32",
    "_ratio",
    "_i64",
];

/// Functions of the header: (names of the base functions, names that have a `_u` or `_propagate` form).
fn header_functions(header: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut all = BTreeSet::new();
    for line in header.lines() {
        if let Some(rest) = line.strip_prefix("int32_t rm_agn_") {
            if let Some(end) = rest.find('(') {
                all.insert(rest[..end].to_string());
            }
        }
    }
    let mut base = BTreeSet::new();
    let mut uncertain = BTreeSet::new();
    for name in &all {
        if name.starts_with("settings_") {
            continue;
        }
        let derived = DERIVED
            .iter()
            .find(|s| name.ends_with(*s) && all.contains(&name[..name.len() - s.len()]));
        match derived {
            None => {
                base.insert(name.clone());
            }
            Some(s) if *s == "_u" || *s == "_propagate" => {
                uncertain.insert(name[..name.len() - s.len()].to_string());
            }
            Some(_) => {}
        }
    }
    (base, uncertain)
}

fn listed(text: &str, macro_name: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix(macro_name)?.strip_prefix('('))
        .filter_map(|r| r.split(',').next())
        .map(|s| s.trim().to_string())
        .collect()
}

/// Returns the problems: each function that is neither listed nor named with a reason in the page.
fn check(header: &str, list: &str, ulist: &str, page: &str) -> Vec<String> {
    let (base, uncertain) = header_functions(header);
    let plain = listed(list, "RMX_UDF");
    let unc = listed(ulist, "RMX_UDF_U");
    let mut problems = Vec::new();
    for n in &base {
        if !plain.contains(n) && !named_with_reason(page, n) {
            problems.push(format!(
                "{n}: no Excel function and not named with a reason in excel-xll/README.md"
            ));
        }
    }
    for n in &uncertain {
        if !unc.contains(n)
            && !named_with_reason(page, &format!("{n}_u"))
            && !named_with_reason(page, n)
        {
            problems.push(format!(
                "{n}: no uncertain form in udf_u_list.h and not named with a reason"
            ));
        }
    }
    problems
}

/// A line of the page that names the function in backticks inside the "Left out" list, with a reason that is not
/// "not written yet".
fn named_with_reason(page: &str, name: &str) -> bool {
    let Some(at) = page.find("Left out (") else {
        return false;
    };
    let section = &page[at..];
    let Some(close) = section.find("):") else {
        return false;
    };
    let reason = section[..close].to_lowercase();
    if reason.contains("not written yet") {
        return false;
    }
    section.lines().any(|l| l.trim() == format!("- `{name}`"))
}

#[test]
fn each_function_of_the_header_is_in_excel_xll() {
    let problems = check(
        &read("capi/include/ricemath_agn.h"),
        &read("excel-xll/src/udf_list.h"),
        &read("excel-xll/src/udf_u_list.h"),
        &read("excel-xll/README.md"),
    );
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_header_gives_functions() {
    let (base, uncertain) = header_functions(&read("capi/include/ricemath_agn.h"));
    assert!(!base.is_empty(), "no function found in the header");
    assert!(
        !uncertain.is_empty(),
        "no uncertain form found in the header"
    );
}

#[test]
fn a_copy_without_one_function_fails_and_names_it() {
    let header = read("capi/include/ricemath_agn.h");
    let list = read("excel-xll/src/udf_list.h");
    let ulist = read("excel-xll/src/udf_u_list.h");
    let page = read("excel-xll/README.md");
    let without = |text: &str, name: &str, macro_name: &str| {
        text.lines()
            .filter(|l| !l.starts_with(&format!("{macro_name}({name},")))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let problems = check(
        &header,
        &without(&list, "eddington_ratio", "RMX_UDF"),
        &ulist,
        &page,
    );
    assert!(
        problems.iter().any(|p| p.starts_with("eddington_ratio:")),
        "{problems:?}"
    );
    let problems = check(
        &header,
        &list,
        &without(&ulist, "eddington_ratio", "RMX_UDF_U"),
        &page,
    );
    assert!(
        problems.iter().any(|p| p.starts_with("eddington_ratio:")),
        "{problems:?}"
    );
}

#[test]
fn not_written_yet_is_not_a_reason() {
    let header = read("capi/include/ricemath_agn.h");
    let list = read("excel-xll/src/udf_list.h");
    let ulist = read("excel-xll/src/udf_u_list.h");
    let page = read("excel-xll/README.md");
    let bad = page.replace("Left out (", "Left out (not written yet; ");
    let problems = check(&header, &list, &ulist, &bad);
    assert!(
        !problems.is_empty(),
        "a left out function with the reason 'not written yet' must fail"
    );
}

#[test]
fn the_user_page_has_its_mark() {
    assert!(read("excel-xll/README.md").starts_with("<!-- user-page -->"));
}

#[test]
fn assigned_settings_calls_have_exports_registration_and_user_help() {
    // Given the settings gaps, when built, then each worksheet call is exported and documented.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("excel-xll").is_dir() {
        eprintln!("excel-xll/ is absent from the crate package; skipping repository check");
        return;
    }
    let code = read("excel-xll/src/xll.c");
    let page = read("excel-xll/README.md");
    for name in [
        "SET",
        "SET_FRACTION",
        "SET_NAMED",
        "VALIDATE",
        "FINGERPRINT",
    ] {
        let symbol = format!("RMAGN_SETTINGS_{name}");
        assert!(
            code.contains(&format!("XLOPER12* {symbol}(")),
            "{symbol}: no export"
        );
        assert!(
            code.contains(&format!("{{\"{symbol}\", \"Q")),
            "{symbol}: no registration"
        );
        assert!(page.contains(&symbol), "{symbol}: no user help");
    }
}

#[test]
fn assigned_array_and_record_calls_have_explicit_coverage_reasons() {
    // Given C array/record calls, when checking parity, then each has its own technical reason.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("excel-xll").is_dir() {
        eprintln!("excel-xll/ is absent from the crate package; skipping repository check");
        return;
    }
    let coverage = read("docs/language-coverage.md");
    let page = read("excel-xll/README.md");
    let header = read("capi/include/ricemath_agn.h");
    let mut checked = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_agn_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap();
        if !(name.ends_with("_budget")
            || name.ends_with("_batch")
            || line.contains("rm_agn_line_velocities* out_value")
            || line.contains("rm_agn_mag_parameters* out_value")
            || name == "one_over_va_density"
            || name == "binned_density")
        {
            continue;
        }
        assert!(
            coverage.contains(&format!("| excel-xll | {name} |")),
            "{name}: no coverage reason"
        );
        assert!(
            named_with_reason(&page, name),
            "{name}: no user-page reason"
        );
        checked += 1;
    }
    assert_eq!(checked, 29, "the assigned C array and record layouts");
    let gap = root.join("tools/language_gaps/excel-xll.txt");
    assert!(!gap.exists(), "all 34 assigned XLL gaps must be resolved");
}
