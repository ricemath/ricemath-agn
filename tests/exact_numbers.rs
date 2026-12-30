//! Exact numbers (`spec/exact.md`): `fraction`, `set_fraction`, and written fractions.
//! The reference bits come from `tools/oracle/exact_numbers.py` (`tests/fixtures/exact_numbers.tsv`).

use ricemath_agn::exact::fraction;
use ricemath_agn::{ConfigErrorKind, Measured, Settings};
use std::fs;

struct Line {
    id: String,
    kind: String,
    num: Option<i64>,
    den: Option<i64>,
    bits: u64,
}

fn lines() -> Vec<Line> {
    let text = fs::read_to_string(format!(
        "{}/tests/fixtures/exact_numbers.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Line {
                id: f[0].to_string(),
                kind: f[1].to_string(),
                num: f[2].parse().ok(),
                den: f[3].parse().ok(),
                bits: u64::from_str_radix(f[4], 16).unwrap(),
            }
        })
        .collect()
}

#[test]
fn fraction_gives_the_bits_of_each_line() {
    let mut n = 0;
    for l in lines().iter().filter(|l| l.kind == "fraction") {
        let v = fraction(l.num.unwrap(), l.den.unwrap()).unwrap();
        assert_eq!(v.to_bits(), l.bits, "{}", l.id);
        n += 1;
    }
    assert!(n >= 14);
}

#[test]
fn default_constants_have_the_bits_of_the_generator() {
    let mut n = 0;
    for l in lines().iter().filter(|l| l.kind == "constant") {
        let key = format!("constants.{}", l.id);
        let v = Settings::DEFAULT.get(&key).unwrap();
        assert_eq!(v.value().to_bits(), l.bits, "{}", l.id);
        assert_eq!(v.std_dev(), 0.0);
        n += 1;
    }
    assert_eq!(n, 2);
}

#[test]
fn fraction_refuses_bad_parts() {
    assert_eq!(fraction(1, 0), None);
    assert_eq!(fraction(1, -3), None);
    assert_eq!(fraction(i64::MIN, 1), None);
    assert_eq!(fraction(1, i64::MIN), None);
    assert_eq!(fraction((1 << 53) + 1, 1), None);
    assert_eq!(fraction(1, (1 << 53) + 1), None);
    assert_eq!(fraction(0, 1), Some(0.0));
    assert_eq!(fraction(-(1 << 53), 1), Some(-9_007_199_254_740_992.0));
}

#[test]
fn set_fraction_sets_an_exact_value() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("constants.gravitational_constant", 1, 3)
        .unwrap();
    let m = s.get("constants.gravitational_constant").unwrap();
    assert_eq!(m.value().to_bits(), (1.0f64 / 3.0).to_bits());
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn set_fraction_errors_change_nothing() {
    let mut s = Settings::DEFAULT;
    let kind = |r: Result<(), ricemath_agn::ConfigError>| r.unwrap_err().kind;
    assert_eq!(
        kind(s.set_fraction("constants.speed_of_light", 1, 0)),
        ConfigErrorKind::BadNumber
    );
    assert_eq!(
        kind(s.set_fraction("constants.speed_of_light", 1, i64::MIN)),
        ConfigErrorKind::BadNumber
    );
    assert_eq!(
        kind(s.set_fraction("constants.nope", 1, 3)),
        ConfigErrorKind::UnknownKey
    );
    assert_eq!(
        kind(s.set_fraction("constants.speed_of_light", -1, 3)),
        ConfigErrorKind::OutOfRange
    );
    assert_eq!(s, Settings::DEFAULT);
}

#[test]
fn set_fraction_sets_a_standard_deviation() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("constants.gravitational_constant_sd", 1, 8)
        .unwrap();
    let m = s.get("constants.gravitational_constant").unwrap();
    assert_eq!((m.value(), m.std_dev()), (6.6743e-11, 0.125));
}

fn bits_of(s: &Settings, key: &str) -> u64 {
    s.get(key).unwrap().value().to_bits()
}

#[test]
fn yaml_writes_exact_fractions_and_reads_them_back() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("constants.gravitational_constant", 1, 3)
        .unwrap();
    s.set_fraction("constants.planck_constant", 743, 336)
        .unwrap();
    s.set_fraction("constants.boltzmann_constant", 46, 25515)
        .unwrap();
    let text = s.yaml().to_string();
    assert!(text.contains("gravitational_constant: 1/3  #"), "{text}");
    assert!(text.contains("planck_constant: 743/336  #"), "{text}");
    assert!(text.contains("boltzmann_constant: 46/25515  #"), "{text}");
    let back = Settings::from_yaml(&text).unwrap();
    for key in [
        "constants.gravitational_constant",
        "constants.planck_constant",
        "constants.boltzmann_constant",
    ] {
        assert_eq!(bits_of(&back, key), bits_of(&s, key), "{key}");
    }
    assert_eq!(back, s);
}

#[test]
fn yaml_writes_short_decimals_and_measured_values_as_before() {
    let mut s = Settings::DEFAULT;
    s.set("constants.solar_radius", Measured::exact(0.1))
        .unwrap();
    s.set("constants.solar_luminosity", Measured::exact(6.91))
        .unwrap();
    // A value with a standard deviation above 0 stays a decimal, with its `_sd` line.
    s.set_fraction("constants.proton_mass", 1, 3).unwrap();
    s.set("constants.proton_mass_sd", Measured::exact(0.5))
        .unwrap();
    let text = s.yaml().to_string();
    assert!(text.contains("solar_radius: 0.1  #"), "{text}");
    assert!(text.contains("solar_luminosity: 6.91  #"), "{text}");
    assert!(
        text.contains("proton_mass: 0.3333333333333333  #"),
        "{text}"
    );
    assert!(text.contains("proton_mass_sd: 0.5  #"), "{text}");
    assert_eq!(Settings::from_yaml(&text).unwrap(), s);
}
