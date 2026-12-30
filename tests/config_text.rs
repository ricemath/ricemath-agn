//! Tests of the config text: error ranges, atomic apply, written text and fingerprint.

use ricemath_agn::{ConfigErrorKind as K, Measured, Settings};

fn err(text: &str) -> ricemath_agn::ConfigError {
    let mut s = Settings::DEFAULT;
    let e = s.apply_yaml(text).unwrap_err();
    assert_eq!(s, Settings::DEFAULT, "settings are not changed on error");
    e
}

#[test]
fn errors_have_kind_line_and_byte_range() {
    let e = err("agn:\n  constants.gravity: 1\n");
    assert_eq!((e.kind, e.line, e.start, e.end), (K::UnknownKey, 2, 7, 24));
    let e = err("agn:\n  constants.speed_of_light: fast\n");
    assert_eq!((e.kind, e.line, e.start, e.end), (K::BadNumber, 2, 33, 37));
    let e = err("agn:\n  constants.speed_of_light_sd: -1\n");
    assert_eq!(
        (e.kind, e.line, e.start, e.end),
        (K::NegativeStdDev, 2, 36, 38)
    );
    let e = err("agn:\n  constants:\n    set:\n      deep: 1\n");
    assert_eq!((e.kind, e.line, e.start, e.end), (K::TooDeep, 4, 33, 40));
    let e = err("agn:\n  constants.speed_of_light: -5\n");
    assert_eq!((e.kind, e.line), (K::OutOfRange, 2));
    assert_eq!(e.to_string(), "line 2: the value is outside its range");
}

#[test]
fn text_rules_of_the_yaml_form() {
    let mut s = Settings::DEFAULT;
    assert_eq!(s.apply_yaml("").unwrap(), 0);
    assert!(s.apply_yaml("agn: 5\n").is_err());
    assert_eq!(err("agn:\n  constants.parsec: [1]\n").kind, K::NotSupported);
    assert_eq!(err("agn:\n  constants.parsec: *a\n").kind, K::NotSupported);
    assert_eq!(err("agn:\n  constants.parsec 3\n").kind, K::BadSyntax);
    assert_eq!(err("agn:\n  constants.parsec: inf\n").kind, K::BadNumber);
    assert_eq!(err("agn:\n---\n").kind, K::BadSyntax);
    // A coefficient before the set that replaces the whole set still wins.
    let mut s = Settings::DEFAULT;
    s.apply_yaml("agn:\n  constants.parsec: 3e16\n  constants: codata2022_iau2015\n")
        .unwrap();
    assert_eq!(s.constants.parsec.value(), 3e16);
}

#[test]
fn env_forms() {
    let mut s = Settings::DEFAULT;
    assert!(!s.apply_env_var("HOME", "x").unwrap());
    assert!(
        s.apply_env_var("RICEMATH_AGN_CONSTANTS__PARSEC", "3e16")
            .unwrap()
    );
    assert!(
        s.apply_env_var("RICEMATH_AGN_CONSTANTS__PARSEC_SD", "1e10")
            .unwrap()
    );
    assert_eq!(s.get("constants.parsec").unwrap().std_dev(), 1e10);
    let before = s;
    assert!(s.apply_env_var("RICEMATH_AGN_BAD", "1").is_err());
    assert!(
        s.apply_env_var("RICEMATH_AGN_CONSTANTS__PARSEC", "-1")
            .is_err()
    );
    assert_eq!(s, before);
}

#[test]
fn written_text_gives_the_same_settings_and_fingerprint() {
    let d = Settings::DEFAULT;
    assert_eq!(Settings::from_yaml(&d.yaml().to_string()).unwrap(), d);
    let mut s = d;
    s.set(
        "constants.speed_of_light",
        Measured::new(3.0e8, 5.0).unwrap(),
    )
    .unwrap();
    s.set("constants.gravitational_constant_sd", Measured::exact(0.0))
        .unwrap();
    let back = Settings::from_yaml(&s.yaml().to_string()).unwrap();
    assert_eq!(back, s);
    assert_eq!(back.fingerprint(), s.fingerprint());
    assert_ne!(s.fingerprint(), d.fingerprint());
}

#[test]
fn get_set_and_validate() {
    let mut s = Settings::DEFAULT;
    assert!(s.get("constants.nothing").is_none());
    assert!(s.set("constants.nothing", Measured::exact(1.0)).is_err());
    assert!(
        s.set("constants.parsec", Measured::exact(f64::NAN))
            .is_err()
    );
    assert!(s.set_named("constants", "nope").is_err());
    let sm = s.constants.solar_mass();
    assert!((sm.value() / 1.9884e30 - 1.0).abs() < 1e-3 && sm.std_dev() > 0.0);
    s.constants.parsec = Measured::exact(-1.0);
    assert!(s.validate().is_err());
}
