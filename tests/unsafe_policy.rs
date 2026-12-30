//! The unsafe policy of the crate: `forbid(unsafe_code)` without the feature `simd`, and with it one
//! exception, the module `simd`, whose `unsafe` blocks each have a SAFETY comment. The test reads `src/`.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

fn source() -> Vec<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    files
        .into_iter()
        .map(|p| {
            let text = fs::read_to_string(&p).unwrap();
            (p, text)
        })
        .collect()
}

fn lib() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs");
    fs::read_to_string(path).unwrap()
}

#[test]
fn the_two_crate_lines_are_in_lib_rs() {
    let text = lib();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&r#"#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]"#));
    assert!(lines.contains(&r#"#![cfg_attr(feature = "simd", deny(unsafe_code))]"#));
    assert!(!lines.contains(&"#![forbid(unsafe_code)]"));
}

/// The text of `src/lib.rs` without white space: the formatter may break the long attribute lines.
fn squeezed(text: &str) -> String {
    text.split_whitespace().collect()
}

#[test]
fn the_only_exception_is_the_module_simd_in_lib_rs() {
    let exception = squeezed(
        "expect(unsafe_code, reason = \"SIMD kernels: std::arch intrinsics, scalar kernels are the reference\")",
    );
    assert_eq!(squeezed(&lib()).matches(&exception).count(), 1);
    for (path, text) in source() {
        if path.ends_with("src/lib.rs") {
            continue;
        }
        assert!(
            !text.contains("unsafe_code"),
            "unsafe_code exception in {}",
            path.display()
        );
    }
}

#[test]
fn mod_simd_has_the_feature_gate() {
    let text = squeezed(&lib());
    let gate = squeezed(
        "#[cfg(feature = \"simd\")]\n#[cfg_attr(any(target_arch = \"x86_64\", target_arch = \"aarch64\"), expect(unsafe_code, reason = \"SIMD kernels: std::arch intrinsics, scalar kernels are the reference\"))]\nmod simd;",
    );
    assert_eq!(text.matches(&gate).count(), 1);
    assert_eq!(text.matches("modsimd;").count(), 1);
}

#[test]
fn each_unsafe_block_has_a_safety_comment() {
    let mut blocks = 0;
    for (path, text) in source() {
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if code.contains("unsafe {") {
                blocks += 1;
                let from = i.saturating_sub(4);
                let near = lines[from..=i].iter().any(|l| l.contains("// SAFETY:"));
                assert!(near, "no SAFETY comment at {}:{}", path.display(), i + 1);
                assert!(
                    path.starts_with(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/simd")),
                    "unsafe block outside src/simd: {}",
                    path.display()
                );
            }
        }
    }
    // With the feature the kernels exist; without it none is compiled, but the source still has them.
    assert!(blocks > 0);
}
