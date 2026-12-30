//! Keeps the table format of docs/benchmarks.md and the README lines on the feature `simd`.

use std::fs;

const CALLS: [&str; 10] = [
    "virial_log_mass_msun_batch",
    "single_epoch_log_mass_msun_batch",
    "eddington_ratio_batch",
    "bolometric_luminosity_continuum_erg_s_batch",
    "nii_class_batch",
    "sii_class_batch",
    "oi_class_batch",
    "double_power_law_per_dex_batch",
    "double_power_law_per_mag_batch",
    "bolometric_lf_per_dex_mpc3_batch",
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn the_table_has_a_row_for_each_call_and_size() {
    let doc = read("docs/benchmarks.md");
    let start = doc.find("## Measured numbers").expect("section");
    let rows: Vec<Vec<&str>> = doc[start..]
        .lines()
        .filter(|l| l.starts_with("| ") && l.contains("_batch |"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), CALLS.len() * 3);
    for call in CALLS {
        for n in ["64", "1000", "100000"] {
            let row = rows
                .iter()
                .find(|r| r[0] == call && r[1] == n)
                .unwrap_or_else(|| panic!("{call} {n}"));
            assert_eq!(row.len(), 5);
            for cell in &row[2..4] {
                assert!(cell.parse::<f64>().unwrap() > 0.0);
            }
            assert!(row[4] == "-" || row[4].parse::<f64>().unwrap() > 0.0);
        }
    }
    assert!(doc[start..].contains("| Batch call | Elements | Loop ns/element | Scalar batch ns/element | SIMD batch ns/element |"));
    assert!(doc[start..].contains("cargo bench --offline --locked --features simd --bench batch"));
}

#[test]
fn the_readme_shows_the_feature_and_the_same_bits() {
    let readme = read("README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("eddington_ratio_batch"));
    assert!(readme.contains("same bits"));
}
