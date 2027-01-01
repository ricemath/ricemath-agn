//! Fixed-seed validation laws and coverage reasons for six calibration and X-ray modules.
#![cfg(test)]

use ricemath_agn::{Measured, Settings};

// no law: calibration_outflow | Its only public function looks up a named record by key; it performs no calculation.
// law elsewhere: xray | tests/properties.rs::xray_band_reversal_and_radio_scale

const CASES: u32 = 2000;

struct Random(u64);

impl Random {
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for case in 0..CASES {
        let input = limits.map(|(low, high)| random.number(low, high));
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| check(input)));
        assert!(result.is_ok(), "seed {seed}, case {case}, input {input:?}");
    }
}

// Tolerance: exact Boolean equality, from docs/methods/calibration.md sections
// VirialCalibration::is_valid and RadiusLuminosity::is_valid: signed bounds are
// symmetric about zero. Bounds 100 and 10 are documented there; positive
// references and coefficients remain unchanged. No numerical approximation.
#[test]
fn calibration_validity_is_symmetric_in_signed_coefficients() {
    law(
        41,
        [
            (-100.0, 100.0),
            (-100.0, 100.0),
            (-10.0, 10.0),
            (-10.0, 10.0),
        ],
        |[zero, factor, luminosity, width]| {
            let mut virial = Settings::DEFAULT.virial_hbeta;
            virial.zero_point = Measured::exact(zero);
            virial.log_virial_factor = Measured::exact(factor);
            virial.luminosity_exponent = Measured::exact(luminosity);
            virial.width_exponent = Measured::exact(width);
            assert!(virial.is_valid());
            let mut reflected = virial;
            reflected.zero_point = Measured::exact(-zero);
            reflected.log_virial_factor = Measured::exact(-factor);
            reflected.luminosity_exponent = Measured::exact(-luminosity);
            reflected.width_exponent = Measured::exact(-width);
            assert_eq!(virial.is_valid(), reflected.is_valid());
            virial.zero_point = Measured::exact(100.0 + zero.abs() + 1.0);
            reflected.zero_point = Measured::exact(-virial.zero_point.value());
            assert!(!virial.is_valid());
            assert_eq!(virial.is_valid(), reflected.is_valid());

            let mut radius = Settings::DEFAULT.radius_luminosity_hbeta;
            radius.zero_point = Measured::exact(zero);
            radius.luminosity_exponent = Measured::exact(luminosity);
            assert!(radius.is_valid());
            let mut reflected = radius;
            reflected.zero_point = Measured::exact(-zero);
            reflected.luminosity_exponent = Measured::exact(-luminosity);
            assert_eq!(radius.is_valid(), reflected.is_valid());
            radius.zero_point = virial.zero_point;
            reflected.zero_point = Measured::exact(-radius.zero_point.value());
            assert!(!radius.is_valid());
            assert_eq!(radius.is_valid(), reflected.is_valid());
        },
    );
}

// Tolerance: exact Boolean equality, from docs/methods/settings.md,
// LogLinearRelation::is_valid and its doc comment: all four coefficients need
// only be finite, so permuting them preserves validity. The sampled finite
// interval is a subset of that domain; no numerical approximation is involved.
#[test]
fn calibration_bolometric_validity_is_invariant_under_coefficient_permutation() {
    law(43, [(-100.0, 100.0); 4], |[a, b, x, y]| {
        let mut set = Settings::DEFAULT.xray_mir;
        set.intercept = Measured::exact(a);
        set.slope = Measured::exact(b);
        set.log_reference_x = Measured::exact(x);
        set.log_reference_y = Measured::exact(y);
        assert!(set.is_valid());
        let mut permuted = set;
        permuted.intercept = set.log_reference_y;
        permuted.slope = set.intercept;
        permuted.log_reference_x = set.slope;
        permuted.log_reference_y = set.log_reference_x;
        assert_eq!(set.is_valid(), permuted.is_valid());
        // Check every position of the permutation also rejects a nonfinite value.
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            set.intercept = Measured::exact(invalid);
            for _ in 0..4 {
                assert!(!set.is_valid(), "nonfinite coefficient accepted: {set:?}");
                (
                    set.intercept,
                    set.slope,
                    set.log_reference_x,
                    set.log_reference_y,
                ) = (
                    set.log_reference_y,
                    set.intercept,
                    set.slope,
                    set.log_reference_x,
                );
            }
        }
    });
}

// Tolerance: exact Boolean equality, from docs/methods/settings.md,
// DemarcationHyperbola::is_valid and its doc comment: the three coefficients
// have the same finite-value and nonnegative-standard-deviation constraints.
// The sampled finite interval is within the domain; there is no rounding step.
#[test]
fn calibration_diagnostics_validity_is_invariant_under_coefficient_permutation() {
    law(47, [(-100.0, 100.0); 3], |[a, b, c]| {
        let mut set = Settings::DEFAULT.nii_star_forming_limit;
        set.a = Measured::exact(a);
        set.b = Measured::exact(b);
        set.c = Measured::exact(c);
        assert!(set.is_valid());
        let mut permuted = set;
        permuted.a = set.c;
        permuted.b = set.a;
        permuted.c = set.b;
        assert_eq!(set.is_valid(), permuted.is_valid());
        // Check every position of the permutation also rejects a nonfinite value.
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            set.a = Measured::exact(invalid);
            for _ in 0..3 {
                assert!(!set.is_valid(), "nonfinite coefficient accepted: {set:?}");
                (set.a, set.b, set.c) = (set.c, set.a, set.b);
            }
        }
    });
}

// Tolerance: exact Boolean equality, from docs/methods/settings.md,
// IracWedge::is_valid and its doc comment: finite offsets must satisfy
// lower <= upper. Negating and reversing the offsets preserves that order,
// including rejected reversed pairs; negation is exact for these finite f64s.
#[test]
fn calibration_lf_offset_order_is_invariant_under_reflection() {
    law(53, [(-100.0, 100.0); 2], |[lower, upper]| {
        let mut set = Settings::DEFAULT.irac_wedge;
        set.offset_lower = Measured::exact(lower);
        set.offset_upper = Measured::exact(upper);
        assert_eq!(set.is_valid(), lower <= upper);
        let mut reflected = set;
        reflected.offset_lower = Measured::exact(-upper);
        reflected.offset_upper = Measured::exact(-lower);
        assert_eq!(set.is_valid(), reflected.is_valid());
    });
}

const MODULES: [&str; 6] = [
    "calibration",
    "calibration_bolometric",
    "calibration_diagnostics",
    "calibration_lf",
    "calibration_outflow",
    "xray",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
