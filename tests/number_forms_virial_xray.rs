//! Number-form contracts for virial and X-ray calls.
use ricemath_agn::{Fraction, virial, xray};

#[test]
fn rest_frame_exact_ratio_and_integer_widths() {
    // Given exact lags, when converted to the rest frame, then fractions stay exact.
    assert_eq!(
        virial::rest_frame_lag_days_ratio(30_i32, (1_i64, 2_i64)),
        Ok(Fraction::new(20, 1).unwrap())
    );
    assert_eq!(
        virial::rest_frame_lag_days_ratio(i64::MAX, 0_i32),
        Ok(Fraction::from_int(i64::MAX.into()))
    );
    assert!(virial::rest_frame_lag_days_ratio(0_i32, 0_i32).is_err());
    assert!(virial::rest_frame_lag_days_ratio(30_i32, (1_i64, 0_i64)).is_err());
}

#[test]
fn rounded_forms_keep_plain_errors() {
    // Given invalid inputs, when a generated form runs, then plain validation still applies.
    assert_eq!(
        xray::power_law_band_ratio_ratio(2_i32, -1_i32, 10_i64, (1_i64, 2_i64), 2_i64),
        xray::power_law_band_ratio(2.0, -1.0, 10.0, 0.5, 2.0)
    );
    assert!(virial::rest_frame_lag_days_f32(f32::NAN, 0.0).is_err());
    assert!(xray::power_law_band_ratio_f32(2.0, -1.0, 10.0, 0.5, 2.0).is_err());
}

#[test]
fn module_lists_have_examples_and_reasons_for_missing_forms() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        println!("repository check skipped: docs/number-forms/ is absent");
        return;
    }
    // Given module lists, when each row is read, then forms and omissions are documented.
    for module in ["virial", "xray"] {
        let list =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let generated =
            std::fs::read_to_string(root.join(format!("src/generated/{module}.rs"))).unwrap();
        for row in list.lines().skip(1) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9);
            assert!(!cells.contains(&"?"), "{module}: {row}");
            assert!(!cells[7].is_empty(), "{module}: missing example");
            for (column, suffix) in [(2, "f32"), (4, "ratio")] {
                if cells[column] != "-" {
                    assert!(generated.contains(&format!("pub fn {}_{suffix}(", cells[0])));
                }
            }
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason");
            }
        }
    }
}
