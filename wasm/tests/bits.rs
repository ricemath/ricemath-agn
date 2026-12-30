//! Host tests of the crate, and the writer of the Rust bits that `wasm/tests/replay.mjs` compares.
//!
//! The rows of the reference files `tests/data/*.tsv` (calls with no set and the default settings) and the
//! cases of `spec/config_cases.tsv` are run with the Rust functions. When `RM_AGN_BITS_OUT` names a file,
//! the test writes one line per row: the id, then the bits of the result as 16 hex digits (or the config
//! result). Nothing is written in the repository.
#![expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "test code: a failed unwrap or index is a failed test"
)]

use core::fmt::Write as _;
use ricemath_agn::{Settings, bolometric, radio, virial, xray};
use ricemath_agn_wasm::{rm_agn_wasm_alloc, rm_agn_wasm_blocks, rm_agn_wasm_free};
use std::fs;

fn root(path: &str) -> String {
    format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))
}

fn call(name: &str, a: &[f64]) -> Option<f64> {
    let r = match name {
        "alpha_ox" => bolometric::alpha_ox(a[0], a[1]),
        "virial_product_msun" => virial::virial_product_msun(a[0], a[1]),
        "power_law_band_ratio" => xray::power_law_band_ratio(a[0], a[1], a[2], a[3], a[4]),
        "radio_luminosity_w_hz" => radio::radio_luminosity_w_hz(a[0], a[1], a[2], a[3]),
        "xray_luminosity_erg_s" => xray::xray_luminosity_erg_s(a[0], a[1], a[2], a[3]),
        _ => return None,
    };
    Some(r.unwrap())
}

fn unescape(t: &str) -> String {
    t.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

/// The result line of a config case: the apply result, then the bits of each checked key.
fn config_line(form: &str, text: &str, checks: &str) -> String {
    let mut s = Settings::DEFAULT;
    let r = if form == "yaml" {
        s.apply_yaml(text)
    } else {
        s.apply_env_text(text)
    };
    let mut out = match r {
        Ok(n) => format!("ok {n}"),
        Err(e) => format!("error {:?} {}", e.kind, e.line),
    };
    for c in checks.split(';').filter(|c| !c.is_empty()) {
        let key = c.split_once('=').unwrap().0;
        let m = s.get(key).unwrap();
        write!(
            out,
            " {key}={:016x} {:016x}",
            m.value().to_bits(),
            m.std_dev().to_bits()
        )
        .unwrap();
    }
    out
}

#[test]
fn rust_bits_of_the_reference_rows_and_config_cases() {
    let mut lines = String::new();
    let mut rows = 0;
    for file in ["bolometric", "virial", "xray_radio"] {
        let text = fs::read_to_string(root(&format!("tests/data/{file}.tsv"))).unwrap();
        for (n, line) in text.lines().enumerate().skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            if f[1] != "-" {
                continue;
            }
            let a: Vec<f64> = f[2].split(';').map(|t| t.parse().unwrap()).collect();
            let Some(v) = call(f[0], &a) else { continue };
            let reference: f64 = f[3].parse().unwrap();
            assert!(
                (v - reference).abs() <= 1e-11 * reference.abs().max(1e-300),
                "{file}:{} {}",
                n + 1,
                f[0]
            );
            writeln!(lines, "{file}:{}\t{}\t{:016x}", n + 1, f[0], v.to_bits()).unwrap();
            rows += 1;
        }
    }
    assert!(rows >= 10, "rows: {rows}");
    let text = fs::read_to_string(root("spec/config_cases.tsv")).unwrap();
    let mut cases = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let got = config_line(f[1], &unescape(f[2]), f.get(4).copied().unwrap_or(""));
        assert!(got.starts_with(f[3]), "case {}: {got}", f[0]);
        writeln!(lines, "config:{}\t{got}", f[0]).unwrap();
        cases += 1;
    }
    assert_eq!(cases, 41);
    if let Ok(path) = std::env::var("RM_AGN_BITS_OUT") {
        fs::write(path, lines).unwrap();
    }
}

#[test]
fn memory_of_the_caller_gives_errors_and_not_traps() {
    let before = rm_agn_wasm_blocks();
    assert_eq!(rm_agn_wasm_alloc(0), 0, "no block of length zero");
    let p = rm_agn_wasm_alloc(64);
    assert_ne!(p, 0);
    assert_eq!(p % 16, 0);
    assert_eq!(rm_agn_wasm_blocks(), before + 1);
    assert_eq!(rm_agn_wasm_free(p, 63), 6, "wrong length");
    assert_eq!(rm_agn_wasm_free(p + 1, 64), 1, "unknown block");
    assert_eq!(rm_agn_wasm_blocks(), before + 1);
    assert_eq!(rm_agn_wasm_free(p, 64), 0);
    assert_eq!(rm_agn_wasm_free(p, 64), 1, "second free");
    assert_eq!(rm_agn_wasm_blocks(), before);
}
