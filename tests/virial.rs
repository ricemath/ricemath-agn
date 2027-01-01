//! Tests of the module `virial`: reference values from `tools/oracle/virial.py` (mpmath, 50 digits), identities,
//! limits, warnings, named sets and a Monte Carlo check with a fixed seed.

#[path = "support/numeric.rs"]
mod numeric;
use numeric::draw_as_f64;

use core::f64::consts::LN_10;
use ricemath_agn::settings::{RadiusLuminosity, VirialCalibration, named_set_value};
use ricemath_agn::uncertain::WarningKind;
use ricemath_agn::virial as v;
use ricemath_agn::virial::{BroadLine, LineWidthKind};
use ricemath_agn::{Error, Measured, Settings, UncertainError};

fn rel(a: f64, b: f64) -> f64 {
    ((a - b) / b).abs()
}

fn m(value: f64, sd: f64) -> Measured<f64> {
    Measured::new(value, sd).unwrap()
}

fn nums(t: &str) -> Vec<f64> {
    t.split(';').map(|x| x.parse().unwrap()).collect()
}

/// The set of the oracle with a standard deviation on every coefficient.
fn custom_virial() -> VirialCalibration {
    VirialCalibration {
        zero_point: m(1.5, 0.1),
        coefficient: m(3.0, 0.2),
        log_virial_factor: m(0.3, 0.05),
        luminosity_exponent: m(0.6, 0.03),
        width_exponent: m(1.7, 0.04),
        reference_luminosity_erg_s: m(1.0e44, 1.0e43),
        reference_width_km_s: m(1000.0, 100.0),
        ..VirialCalibration::VP06_HBETA_FWHM_L5100
    }
}

fn custom_radius() -> RadiusLuminosity {
    RadiusLuminosity {
        zero_point: m(0.8, 0.1),
        coefficient: m(2.0, 0.1),
        luminosity_exponent: m(0.7, 0.02),
        reference_luminosity_erg_s: m(1.0e43, 1.0e42),
        radius_unit_light_days: m(1.5, 0.1),
        ..RadiusLuminosity::BENTZ13_RL_ALL
    }
}

fn virial_set(key: &str) -> VirialCalibration {
    if key == "custom" {
        custom_virial()
    } else {
        VirialCalibration::by_key(key).unwrap()
    }
}

fn radius_set(key: &str) -> RadiusLuminosity {
    if key == "custom" {
        custom_radius()
    } else {
        RadiusLuminosity::by_key(key).unwrap()
    }
}

fn evaluate(name: &str, key: &str, a: &[f64], sd: f64) -> (f64, Vec<f64>, f64) {
    let s = Settings::DEFAULT;
    match name {
        "virial_product_msun" => {
            let p = v::virial_product_msun_propagate(&s, &[a[0], a[1]], &[0.0, 0.0], None).unwrap();
            assert_eq!(v::virial_product_msun(a[0], a[1]).unwrap(), p.output.value);
            (p.output.value, p.gradient.to_vec(), 0.0)
        }
        "reverberation_log_mass_msun" => {
            let kind = if key == "fwhm" {
                LineWidthKind::Fwhm
            } else {
                LineWidthKind::LineDispersion
            };
            let p = v::reverberation_log_mass_msun_propagate(
                &s,
                kind,
                &[a[0], a[1]],
                &[0.0, 0.0],
                None,
            )
            .unwrap();
            (p.output.value, p.gradient.to_vec(), p.output.std_dev)
        }
        "virial_log_mass_msun" => {
            let set = virial_set(key);
            let p =
                v::virial_log_mass_msun_propagate(&set, &[a[0], a[1]], &[0.0, 0.0], None).unwrap();
            let b =
                v::virial_log_mass_msun_budget(&set, Measured::exact(a[0]), Measured::exact(a[1]))
                    .unwrap();
            assert_eq!(b.from_inputs, 0.0);
            assert!(rel(p.output.std_dev, b.from_settings.max(1e-300)) < 1e-12 || sd == 0.0);
            (p.output.value, p.gradient.to_vec(), b.from_settings)
        }
        _ => {
            let set = radius_set(key);
            let p =
                v::radius_luminosity_log_radius_light_days_propagate(&set, &[a[0]], &[0.0], None)
                    .unwrap();
            (p.output.value, p.gradient.to_vec(), p.output.std_dev)
        }
    }
}

#[test]
fn values_gradients_and_set_deviations_equal_the_oracle() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/virial.tsv"
    ))
    .unwrap();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (name, key) = (f[0], f[1]);
        let a = nums(f[2]);
        let want = f[3].parse::<f64>().unwrap();
        let grad = nums(f[4]);
        let sd = f[5].parse::<f64>().unwrap();
        let (value, gradient, sets) = evaluate(name, key, &a, sd);
        assert!(
            rel(value, want) < 1e-12,
            "{name} {key} {a:?}: {value} vs {want}"
        );
        for (g, w) in gradient.iter().zip(&grad) {
            assert!(rel(*g, *w) < 1e-9, "{name} {key} gradient {g} vs {w}");
        }
        if sd == 0.0 {
            assert_eq!(sets, 0.0, "{name} {key}");
        } else {
            assert!(
                rel(sets, sd) < 1e-9,
                "{name} {key} settings sd {sets} vs {sd}"
            );
        }
        n += 1;
    }
    assert_eq!(n, 66);
}

#[test]
fn rest_frame_lag_divides_by_one_plus_z() {
    assert!(rel(v::rest_frame_lag_days(30.0, 0.5).unwrap(), 20.0) < 1e-15);
    assert_eq!(v::rest_frame_lag_days(30.0, 0.0).unwrap(), 30.0);
    let p = v::rest_frame_lag_days_propagate(&[30.0, 0.5], &[0.0, 0.0], None).unwrap();
    assert!(rel(p.gradient[1], -30.0 / 2.25) < 1e-14);
    let u = v::rest_frame_lag_days_u(m(30.0, 3.0), m(0.5, 0.0)).unwrap();
    assert!(rel(u.std_dev, 2.0) < 1e-14);
    assert!(v::rest_frame_lag_days(0.0, 0.5).is_err());
    assert!(v::rest_frame_lag_days(30.0, -0.1).is_err());
    assert!(v::rest_frame_lag_days(f64::NAN, 0.5).is_err());
}

#[test]
fn virial_product_of_one_day_and_1000_km_s() {
    let vp = v::virial_product_msun(1.0, 1000.0).unwrap();
    assert!(vp > 1.9e5 && vp < 2.0e5);
    let log_m = v::reverberation_log_mass_msun(LineWidthKind::Fwhm, 1.0, 1000.0).unwrap();
    assert!((log_m - (vp.log10() + 0.05)).abs() < 1e-12);
}

#[test]
fn at_the_reference_the_mass_is_the_zero_point_and_a_doubled_width_adds_the_exponent() {
    for key in VirialCalibration::KEYS {
        let set = VirialCalibration::by_key(key).unwrap();
        let at_ref = v::virial_log_mass_msun(
            &set,
            set.reference_width_km_s.value(),
            set.reference_luminosity_erg_s.value(),
        )
        .unwrap();
        let want = set.zero_point.value()
            + set.coefficient.value().log10()
            + set.log_virial_factor.value();
        assert!((at_ref - want).abs() < 1e-12, "{key}");
        let doubled = v::virial_log_mass_msun(
            &set,
            2.0 * set.reference_width_km_s.value(),
            set.reference_luminosity_erg_s.value(),
        )
        .unwrap();
        assert!(
            (doubled - at_ref - set.width_exponent.value() * 2.0_f64.log10()).abs() < 1e-12,
            "{key}"
        );
    }
    for key in RadiusLuminosity::KEYS {
        let set = RadiusLuminosity::by_key(key).unwrap();
        let r = v::radius_luminosity_log_radius_light_days(
            &set,
            set.reference_luminosity_erg_s.value(),
        )
        .unwrap();
        assert!((r - set.zero_point.value()).abs() < 1e-12, "{key}");
    }
}

#[test]
fn single_epoch_equals_the_default_set_and_a_changed_set_changes_one_line() {
    let s = Settings::DEFAULT;
    let cases = [
        (BroadLine::HBeta, s.virial_hbeta),
        (BroadLine::MgII, s.virial_mgii),
        (BroadLine::CIV, s.virial_civ),
        (BroadLine::HAlpha, s.virial_halpha),
    ];
    assert_eq!(s.virial_hbeta.key, "vp06_hbeta_fwhm_l5100");
    assert_eq!(s.virial_mgii.key, "vo09_mgii_fwhm_l3000");
    assert_eq!(s.virial_civ.key, "vp06_civ_fwhm_l1350");
    assert_eq!(s.virial_halpha.key, "woo15_halpha_fwhm");
    assert_eq!(s.radius_luminosity_hbeta.key, "bentz13_rl_all");
    for (line, set) in cases {
        let e = v::single_epoch_log_mass_msun(line, 3500.0, 4.0e44).unwrap();
        assert_eq!(e, v::virial_log_mass_msun(&set, 3500.0, 4.0e44).unwrap());
    }
    assert_eq!(
        v::hbeta_log_radius_light_days(2.0e44).unwrap(),
        v::radius_luminosity_log_radius_light_days(&RadiusLuminosity::BENTZ13_RL_ALL, 2.0e44)
            .unwrap()
    );
    let mut t = s;
    t.set_named("virial_mgii", "shen11_mgii").unwrap();
    for (line, _) in cases {
        let a = v::single_epoch_log_mass_msun(line, 3500.0, 4.0e44).unwrap();
        let b = v::single_epoch_log_mass_msun_with(&t, line, 3500.0, 4.0e44).unwrap();
        assert_eq!(
            a.to_bits() == b.to_bits(),
            line != BroadLine::MgII,
            "{line:?}"
        );
    }
}

#[test]
fn a_changed_virial_factor_changes_only_its_kind_of_width_in_function_c() {
    let mut t = Settings::DEFAULT;
    t.set("log_virial_factor_fwhm", Measured::exact(0.5))
        .unwrap();
    let fw = |s: &Settings| {
        v::reverberation_log_mass_msun_with(s, LineWidthKind::Fwhm, 10.0, 2000.0).unwrap()
    };
    let ld = |s: &Settings| {
        v::reverberation_log_mass_msun_with(s, LineWidthKind::LineDispersion, 10.0, 2000.0).unwrap()
    };
    assert!((fw(&t) - fw(&Settings::DEFAULT) - 0.45).abs() < 1e-12);
    assert_eq!(ld(&t), ld(&Settings::DEFAULT));
    for line in [
        BroadLine::HBeta,
        BroadLine::MgII,
        BroadLine::CIV,
        BroadLine::HAlpha,
    ] {
        assert_eq!(
            v::single_epoch_log_mass_msun_with(&t, line, 3000.0, 1.0e44).unwrap(),
            v::single_epoch_log_mass_msun(line, 3000.0, 1.0e44).unwrap()
        );
    }
    let set = VirialCalibration::VP06_CIV_FWHM_L1350;
    assert_eq!(
        v::virial_log_mass_msun(&set, 3000.0, 1.0e44).unwrap(),
        v::virial_log_mass_msun(&set, 3000.0, 1.0e44).unwrap()
    );
}

#[test]
fn budget_parts_of_exact_and_measured_sets() {
    let b = v::virial_log_mass_msun_budget(
        &VirialCalibration::SHEN11_MGII,
        m(4000.0, 400.0),
        m(1.0e45, 1.0e44),
    )
    .unwrap();
    assert_eq!(b.from_settings, 0.0);
    assert_eq!(b.scatter, 0.0);
    assert!(b.from_inputs > 0.0 && rel(b.total, b.from_inputs) < 1e-15);
    let b = v::virial_log_mass_msun_budget(
        &VirialCalibration::VP06_HBETA_FWHM_L5100,
        m(4000.0, 0.0),
        m(1.0e44, 0.0),
    )
    .unwrap();
    assert_eq!(
        (b.from_inputs, b.from_settings, b.scatter),
        (0.0, 0.02, 0.43)
    );
    assert!(rel(b.total, (0.02_f64 * 0.02 + 0.43 * 0.43).sqrt()) < 1e-14);
    let r = v::hbeta_log_radius_light_days_budget(&Settings::DEFAULT, m(1.0e44, 0.0)).unwrap();
    assert!(rel(r.from_settings, 0.031) < 1e-14 && rel(r.scatter, 0.036_f64.sqrt()) < 1e-14);
    let e = v::single_epoch_log_mass_msun_budget(
        &Settings::DEFAULT,
        BroadLine::HAlpha,
        m(2000.0, 0.0),
        m(1.0e42, 0.0),
    )
    .unwrap();
    assert!(
        rel(e.from_settings, 0.12) < 1e-14,
        "the log f of the set, with its sd"
    );
    assert_eq!(e.scatter, 0.0);
}

#[test]
fn a_coefficient_of_10_equals_a_zero_point_larger_by_1() {
    let a = VirialCalibration {
        coefficient: Measured::exact(10.0),
        ..VirialCalibration::VP06_HBETA_FWHM_L5100
    };
    let mut z = VirialCalibration::VP06_HBETA_FWHM_L5100;
    z.zero_point = m(6.91 + 1.0, 0.02);
    let (x, y) = (
        v::virial_log_mass_msun(&a, 3000.0, 2.0e44).unwrap(),
        v::virial_log_mass_msun(&z, 3000.0, 2.0e44).unwrap(),
    );
    assert!((x - y).abs() < 1e-12);
    let ra = RadiusLuminosity {
        coefficient: Measured::exact(10.0),
        ..RadiusLuminosity::BENTZ13_RL_ALL
    };
    let mut rz = RadiusLuminosity::BENTZ13_RL_ALL;
    rz.zero_point = m(1.527 + 1.0, 0.031);
    let (x, y) = (
        v::radius_luminosity_log_radius_light_days(&ra, 2.0e44).unwrap(),
        v::radius_luminosity_log_radius_light_days(&rz, 2.0e44).unwrap(),
    );
    assert!((x - y).abs() < 1e-12);
}

#[test]
fn invalid_inputs_give_errors() {
    let set = VirialCalibration::VP06_HBETA_FWHM_L5100;
    let rs = RadiusLuminosity::BENTZ13_RL_ALL;
    let bad = [0.0, -1.0, f64::NAN, f64::INFINITY];
    for x in bad {
        assert!(v::virial_product_msun(x, 1000.0).is_err());
        assert!(v::virial_product_msun(1.0, x).is_err());
        assert!(v::reverberation_log_mass_msun(LineWidthKind::Fwhm, x, 1000.0).is_err());
        assert!(v::reverberation_log_mass_msun(LineWidthKind::Fwhm, 1.0, x).is_err());
        assert!(v::virial_log_mass_msun(&set, x, 1.0e44).is_err());
        assert!(v::virial_log_mass_msun(&set, 3000.0, x).is_err());
        assert!(v::single_epoch_log_mass_msun(BroadLine::CIV, x, 1.0e44).is_err());
        assert!(v::single_epoch_log_mass_msun(BroadLine::CIV, 3000.0, x).is_err());
        assert!(v::radius_luminosity_log_radius_light_days(&rs, x).is_err());
        assert!(v::hbeta_log_radius_light_days(x).is_err());
    }
    assert_eq!(
        v::virial_log_mass_msun(&set, 0.0, 1.0e44),
        Err(Error::OutOfRange {
            argument: "line_width_km_s"
        })
    );
}

#[test]
fn invalid_sets_and_deviations_give_errors() {
    let set = VirialCalibration::VP06_HBETA_FWHM_L5100;
    let rs = RadiusLuminosity::BENTZ13_RL_ALL;
    // A set with a coefficient outside its range.
    let mut s2 = set;
    s2.reference_width_km_s = Measured::exact(0.0);
    assert_eq!(
        v::virial_log_mass_msun(&s2, 3000.0, 1.0e44),
        Err(Error::OutOfRange { argument: "set" })
    );
    let mut s3 = rs;
    s3.luminosity_exponent = Measured::exact(11.0);
    assert!(v::radius_luminosity_log_radius_light_days(&s3, 1.0e44).is_err());
    // A bad setting and a bad standard deviation.
    let mut t = Settings::DEFAULT;
    t.virial_hbeta.zero_point = Measured::exact(101.0);
    assert!(v::single_epoch_log_mass_msun_with(&t, BroadLine::HBeta, 3000.0, 1.0e44).is_err());
    assert!(matches!(
        v::virial_log_mass_msun_u(&set, Measured::exact(0.0), m(1.0e44, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(
        v::virial_log_mass_msun_propagate(&set, &[3000.0, 1.0e44], &[-1.0, 0.0], None).is_err()
    );
    let rho = [[1.0, 0.5], [0.4, 1.0]];
    assert!(
        v::virial_log_mass_msun_propagate(&set, &[3000.0, 1.0e44], &[1.0, 1.0], Some(&rho))
            .is_err()
    );
    // The ranges of the new settings.
    let mut u = Settings::DEFAULT;
    assert!(
        u.set("log_virial_factor_fwhm", Measured::exact(3.5))
            .is_err()
    );
    assert!(
        u.set("log_virial_factor_line_dispersion", Measured::exact(-3.5))
            .is_err()
    );
    assert!(
        u.set("virial_hbeta.coefficient", Measured::exact(0.0))
            .is_err()
    );
    assert!(
        u.set("virial_hbeta.width_exponent", Measured::exact(10.5))
            .is_err()
    );
    assert!(
        u.set("radius_luminosity_hbeta.zero_point", Measured::exact(100.5))
            .is_err()
    );
    assert!(
        u.set("virial_hbeta.zero_point", Measured::exact(7.0))
            .is_ok()
    );
}

#[test]
fn warnings_near_limit_and_outside_calibration() {
    let mut set = VirialCalibration::VP06_HBETA_FWHM_L5100;
    set.valid_min_log_luminosity_erg_s = 43.0;
    set.valid_max_log_luminosity_erg_s = 46.0;
    let ok = v::virial_log_mass_msun_u(&set, m(3000.0, 0.0), m(1.0e44, 0.0)).unwrap();
    assert!(ok.warning.is_none());
    let out = v::virial_log_mass_msun_u(&set, m(3000.0, 0.0), m(1.0e42, 0.0)).unwrap();
    let w = out.warning.unwrap();
    assert_eq!(
        (w.kind, w.input),
        (WarningKind::OutsideCalibration, "luminosity_erg_s")
    );
    let near = v::virial_log_mass_msun_u(&set, m(100.0, 60.0), m(1.0e44, 0.0)).unwrap();
    let w = near.warning.unwrap();
    assert_eq!(
        (w.kind, w.input),
        (WarningKind::NearLimit, "line_width_km_s")
    );
    let mut rs = RadiusLuminosity::BENTZ13_RL_ALL;
    rs.valid_max_log_luminosity_erg_s = 45.0;
    let r = v::radius_luminosity_log_radius_light_days_u(&rs, m(1.0e46, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::OutsideCalibration);
    // The value of the uncertain form has the bits of the plain form.
    let plain = v::virial_log_mass_msun(&set, 3000.0, 1.0e42).unwrap();
    assert_eq!(out.value.to_bits(), plain.to_bits());
}

#[test]
fn correlated_inputs_use_the_correlation_matrix() {
    let set = VirialCalibration::VO09_MGII_FWHM_L3000;
    let (w, l) = (4000.0, 1.0e45);
    let (uw, ul) = (400.0, 2.0e44);
    let r = 0.6;
    let p =
        v::virial_log_mass_msun_propagate(&set, &[w, l], &[uw, ul], Some(&[[1.0, r], [r, 1.0]]))
            .unwrap();
    let gw = 2.0 / (w * LN_10);
    let gl = 0.5 / (l * LN_10);
    let var = (gw * uw).powi(2) + (gl * ul).powi(2) + 2.0 * r * gw * gl * uw * ul;
    assert!(rel(p.output.std_dev, var.sqrt()) < 1e-12);
}

/// A generator of normal numbers with a fixed seed (xorshift and Box-Muller).
struct Normal(u64);

impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (draw_as_f64(self.0 >> 11) + 0.5) / 9_007_199_254_740_992.0
    }
    fn next(&mut self) -> f64 {
        (-2.0 * self.uniform().ln()).sqrt() * (2.0 * core::f64::consts::PI * self.uniform()).cos()
    }
}

#[test]
fn monte_carlo_agrees_with_propagation() {
    let set = custom_virial();
    let (w, l) = (m(3000.0, 150.0), m(2.0e44, 2.0e43));
    let u = v::virial_log_mass_msun_u(&set, w, l).unwrap();
    let mut g = Normal(0x9E37_79B9_7F4A_7C15);
    let n = 40_000;
    let (mut s1, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let mut draw = |x: Measured<f64>| x.value() + x.std_dev() * g.next();
        let c = VirialCalibration {
            zero_point: Measured::exact(draw(set.zero_point)),
            coefficient: Measured::exact(draw(set.coefficient)),
            log_virial_factor: Measured::exact(draw(set.log_virial_factor)),
            luminosity_exponent: Measured::exact(draw(set.luminosity_exponent)),
            width_exponent: Measured::exact(draw(set.width_exponent)),
            reference_luminosity_erg_s: Measured::exact(draw(set.reference_luminosity_erg_s)),
            reference_width_km_s: Measured::exact(draw(set.reference_width_km_s)),
            ..set
        };
        let x = v::virial_log_mass_msun(&c, draw(w), draw(l)).unwrap();
        s1 += x;
        s2 += x * x;
    }
    let mean = s1 / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        rel(sd, u.std_dev) < 0.03,
        "monte carlo {sd} vs {}",
        u.std_dev
    );
    assert!((mean - u.value).abs() < 0.02);
}

#[test]
fn named_sets_belong_to_their_fields() {
    let mut s = Settings::DEFAULT;
    assert!(
        s.set_named("virial_hbeta", "vp06_hbeta_fwhm_lhbeta")
            .is_ok()
    );
    assert!(s.set_named("virial_halpha", "shen11_eq10_halpha").is_ok());
    assert!(s.set_named("virial_civ", "vp06_civ_sigma_l1350").is_ok());
    assert!(
        s.set_named("radius_luminosity_hbeta", "bentz13_rl_clean")
            .is_ok()
    );
    assert!(s.set_named("virial_mgii", "vp06_civ_fwhm_l1350").is_err());
    assert!(s.set_named("virial_hbeta", "bentz13_rl_all").is_err());
    assert!(
        s.set_named("radius_luminosity_hbeta", "vo09_mgii_fwhm_l3000")
            .is_err()
    );
    assert!(s.validate().is_ok());
    assert_eq!(
        named_set_value("woo15_halpha_sigma", "log_virial_factor").unwrap(),
        m(0.65, 0.12)
    );
    assert_eq!(
        Settings::DEFAULT.get("log_virial_factor_fwhm").unwrap(),
        m(0.05, 0.12)
    );
    assert_eq!(
        Settings::DEFAULT.get("virial_mgii.zero_point").unwrap(),
        Measured::exact(6.86)
    );
}

#[test]
fn shen_sets_belong_to_their_fields() {
    let mut s = Settings::DEFAULT;
    for key in SHEN24_SE.iter().chain(SHEN24_RL.iter()) {
        assert!(named_set_value(key, "zero_point").is_some(), "{key}");
    }
    assert!(named_set_value("shen24_x", "zero_point").is_none());
    // Each field takes its own Shen et al. 2024 set; a set of another line is refused.
    assert!(s.set_named("virial_hbeta", "shen24_se_hbeta").is_ok());
    assert!(s.set_named("virial_mgii", "shen24_se_mgii").is_ok());
    assert!(s.set_named("virial_civ", "shen24_se_civ").is_ok());
    assert!(s.set_named("virial_civ", "shen24_se_mgii").is_err());
    assert!(
        s.set_named("radius_luminosity_hbeta", "shen24_rl_hbeta")
            .is_ok()
    );
    assert!(
        s.set_named("radius_luminosity_hbeta", "shen24_rl_civ")
            .is_err()
    );
}

const SHEN24_SE: [&str; 3] = ["shen24_se_hbeta", "shen24_se_mgii", "shen24_se_civ"];
const SHEN24_RL: [&str; 3] = ["shen24_rl_hbeta", "shen24_rl_mgii", "shen24_rl_civ"];

#[test]
fn the_shen24_single_epoch_sets_have_the_printed_constants_and_exact_coefficients() {
    // (zero point C, luminosity exponent, width exponent, reference luminosity, scatter)
    let want = [
        (0.85, 0.5, 2.0, 1.0e44, 0.45),
        (-2.05, 0.6, 3.0, 1.0e45, 0.47),
        (1.40, 0.5, 2.0, 1.0e45, 0.58),
    ];
    for (key, (c, a, b, l0, sc)) in SHEN24_SE.iter().zip(want) {
        let set = VirialCalibration::by_key(key).unwrap();
        assert_eq!(set.zero_point, Measured::exact(c), "{key}");
        assert_eq!(set.luminosity_exponent, Measured::exact(a), "{key}");
        assert_eq!(set.width_exponent, Measured::exact(b), "{key}");
        assert_eq!(set.reference_luminosity_erg_s, Measured::exact(l0), "{key}");
        assert_eq!(set.reference_width_km_s, Measured::exact(1.0), "{key}");
        assert_eq!(set.scatter, sc, "{key}");
        // At the reference luminosity and width the mass is the zero point.
        let at_ref = v::virial_log_mass_msun(&set, 1.0, l0).unwrap();
        let want_mass = set.zero_point.value()
            + set.coefficient.value().log10()
            + set.log_virial_factor.value();
        assert!((at_ref - want_mass).abs() < 1e-12, "{key}");
        // No coefficient has a deviation: the settings part is 0 and the scatter part is the scatter.
        let bud = v::virial_log_mass_msun_budget(&set, m(3000.0, 0.0), m(l0, 0.0)).unwrap();
        assert_eq!((bud.from_settings, bud.scatter), (0.0, sc), "{key}");
    }
}

#[test]
fn the_shen24_radius_luminosity_sets_have_the_printed_constants_and_a_valid_range() {
    // (a, sd a, b, sd b, pivot, scatter, valid min, valid max)
    let want = [
        (1.458, 0.038, 0.41, 0.07, 1.0e44, 0.32, 42.87, 45.40),
        (2.086, 0.031, 0.31, 0.06, 1.0e45, 0.32, 43.58, 46.28),
        (1.840, 0.075, 0.32, 0.11, 1.0e45, 0.51, 44.22, 46.95),
    ];
    for (key, (a, sa, b, sb, l0, sc, lo, hi)) in SHEN24_RL.iter().zip(want) {
        let set = RadiusLuminosity::by_key(key).unwrap();
        assert_eq!(set.zero_point, m(a, sa), "{key}");
        assert_eq!(set.luminosity_exponent, m(b, sb), "{key}");
        assert_eq!(set.reference_luminosity_erg_s, Measured::exact(l0), "{key}");
        assert_eq!(set.scatter, sc, "{key}");
        assert_eq!(
            (
                set.valid_min_log_luminosity_erg_s,
                set.valid_max_log_luminosity_erg_s
            ),
            (lo, hi),
            "{key}"
        );
        // At the reference luminosity the log radius is the zero point.
        let r = v::radius_luminosity_log_radius_light_days(&set, l0).unwrap();
        assert!(
            (r - (a + (set.coefficient.value() * set.radius_unit_light_days.value()).log10()))
                .abs()
                < 1e-12
        );
        // A luminosity above the range gives the warning; a luminosity inside gives none.
        let out = v::radius_luminosity_log_radius_light_days_u(&set, m(10f64.powf(hi + 1.0), 0.0))
            .unwrap();
        assert_eq!(
            out.warning.unwrap().kind,
            WarningKind::OutsideCalibration,
            "{key}"
        );
        let low = v::radius_luminosity_log_radius_light_days_u(&set, m(10f64.powf(lo - 1.0), 0.0))
            .unwrap();
        assert_eq!(
            low.warning.unwrap().kind,
            WarningKind::OutsideCalibration,
            "{key}"
        );
        let inside = v::radius_luminosity_log_radius_light_days_u(&set, m(l0, 0.0)).unwrap();
        assert!(inside.warning.is_none(), "{key}");
        // The coefficients have deviations: the settings part is above 0.
        let bud = v::radius_luminosity_log_radius_light_days_budget(&set, m(l0, 0.0)).unwrap();
        assert!(bud.from_settings > 0.0, "{key}");
        assert_eq!(bud.scatter, sc, "{key}");
    }
}

#[test]
fn the_virial_factors_of_the_woo_sets_equal_the_settings() {
    let s = Settings::DEFAULT;
    assert_eq!(
        VirialCalibration::WOO15_HALPHA_FWHM.log_virial_factor,
        s.log_virial_factor_fwhm
    );
    assert_eq!(
        VirialCalibration::WOO15_HALPHA_SIGMA.log_virial_factor,
        s.log_virial_factor_line_dispersion
    );
}

#[test]
fn covariance_overflow_does_not_become_zero() {
    let base = custom_virial();
    let set = base;
    let zero_sd =
        v::virial_log_mass_msun_propagate(&set, &[1.0, 1.0e44], &[1.0e200, 0.0], None).unwrap();
    assert!(zero_sd.output.std_dev.is_finite() && zero_sd.output.std_dev > 0.0);
    let correlated = v::virial_log_mass_msun_propagate(
        &set,
        &[1.0, 1.0e44],
        &[1.0e200, 1.0e200],
        Some(&[[1.0, -0.5], [-0.5, 1.0]]),
    )
    .unwrap();
    assert!(correlated.output.std_dev.is_finite() && correlated.output.std_dev > 0.0);
    let ordinary =
        v::virial_log_mass_msun_propagate(&base, &[3000.0, 1.0e44], &[1.0, 1.0], None).unwrap();
    assert!(ordinary.output.std_dev.is_finite() && ordinary.output.std_dev > 0.0);
}
