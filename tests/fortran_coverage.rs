//! Each function of the C header is covered by the Fortran package, or the user page of fortran/ names it
//! with a reason. A copy of fortran/ without one function must fail and name that function.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn header_names(root: &Path) -> Vec<String> {
    let text = fs::read_to_string(root.join("capi/include/ricemath_agn.h")).unwrap();
    let mut names = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("int32_t rm_agn_") {
            if let Some(end) = rest.find('(') {
                names.push(rest[..end].to_string());
            }
        }
    }
    names
}

fn fortran_text(dir: &Path) -> String {
    let mut all = String::new();
    let mut stack = vec![dir.join("src")];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "f90")
                && !p.ends_with("ricemath_agn_c.f90")
            {
                all.push_str(&fs::read_to_string(&p).unwrap());
                all.push('\n');
            }
        }
    }
    all
}

/// The names of the C functions that neither a `! covers` comment before a function nor a README line covers.
fn missing(root: &Path, dir: &Path) -> Vec<String> {
    let names = header_names(root);
    assert!(!names.is_empty(), "no function found in the C header");
    let code: Vec<String> = fortran_text(dir)
        .lines()
        .map(|l| l.trim().to_string())
        .collect();
    let readme = fs::read_to_string(dir.join("README.md")).unwrap_or_default();
    let mut out = Vec::new();
    for n in names {
        let tag = format!("! covers rm_agn_{n}");
        let in_code = code.iter().enumerate().any(|(i, l)| {
            *l == tag
                && code[i + 1..].iter().take(4).any(|m| {
                    m.starts_with("function ")
                        || m.starts_with("subroutine ")
                        || m.starts_with("! covers")
                        || m.starts_with("!>")
                })
        });
        let in_readme = readme.lines().any(|line| {
            line.strip_prefix("- ")
                .and_then(|line| line.split_once(": "))
                .is_some_and(|(names, reason)| {
                    names.split(", ").any(|name| name == format!("`{n}`"))
                        && reason.len() > 10
                        && !reason.to_lowercase().contains("not written yet")
                })
        });
        if !in_code && !in_readme {
            out.push(n);
        }
    }
    out
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        let t = to.join(e.file_name());
        if p.is_dir() {
            copy_dir(&p, &t);
        } else {
            fs::copy(&p, &t).unwrap();
        }
    }
}

#[test]
fn each_c_function_is_in_fortran_or_named_with_a_reason() {
    let r = root();
    let m = missing(&r, &r.join("fortran"));
    assert!(m.is_empty(), "not covered by fortran/: {m:?}");
}

#[test]
fn a_copy_without_one_function_fails_and_names_it() {
    let r = root();
    let tmp = std::env::temp_dir().join(format!("fortran_cov_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    copy_dir(&r.join("fortran/src"), &tmp.join("src"));
    fs::copy(r.join("fortran/README.md"), tmp.join("README.md")).unwrap();
    let file = tmp.join("src/ricemath_agn_functions.f90");
    let text = fs::read_to_string(&file).unwrap();
    let cut = text
        .replace("! covers rm_agn_eddington_ratio\n", "")
        .replace("! covers rm_agn_eddington_ratio_with\n", "");
    assert_ne!(cut, text, "the tag was not found");
    fs::write(&file, cut).unwrap();
    let m = missing(&r, &tmp);
    let _ = fs::remove_dir_all(&tmp);
    assert_eq!(
        m,
        vec![
            "eddington_ratio".to_string(),
            "eddington_ratio_with".to_string()
        ]
    );
}

// Given grouped omissions, coverage still rejects a missing name or an absent reason.
#[test]
fn grouped_omissions_require_each_name_and_a_reason() {
    let r = root();
    let tmp = std::env::temp_dir().join(format!("fortran_group_cov_{}", std::process::id()));
    fs::create_dir_all(&tmp).unwrap();
    copy_dir(&r.join("fortran/src"), &tmp.join("src"));
    let page = fs::read_to_string(r.join("fortran/README.md")).unwrap();
    let name = "eddington_ratio_f32";
    let line = page
        .lines()
        .find(|line| line.starts_with("- `eddington_ratio_f32`"))
        .unwrap();
    fs::write(
        tmp.join("README.md"),
        page.replace(line, &line.replace(&format!("`{name}`, "), "")),
    )
    .unwrap();
    assert_eq!(missing(&r, &tmp), vec![name.to_string()]);
    let (names, _) = line.split_once(": ").unwrap();
    fs::write(
        tmp.join("README.md"),
        page.replace(line, &format!("{names}: not written yet")),
    )
    .unwrap();
    assert_eq!(
        missing(&r, &tmp),
        vec![
            "eddington_ratio_f32",
            "eddington_ratio_i64",
            "eddington_ratio_ratio"
        ]
    );
    fs::remove_dir_all(tmp).unwrap();
}
