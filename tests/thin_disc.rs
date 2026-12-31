//! Tests of `accretion_rate_thin_disc_msun_yr` and the kind `ThinDiscRate`: reference values from
//! `tools/oracle/thin_disc.py` (mpmath, 50 digits), limits, budget, named set and Monte Carlo.

#[path = "support/numeric.rs"]
mod numeric;
use numeric::draw_as_f64;

use ricemath_agn::eddington as ed;
use ricemath_agn::settings::{ThinDiscRate, named_set_value};
use ricemath_agn::{Error, Measured, Settings, UncertainError};
use std::fs;

fn rel(a: f64, b: f64) -> f64 {
    ((a - b) / b).abs()
}

/// The default set with the standard deviations of the oracle.
fn settings() -> Settings {
    let mut s = Settings::DEFAULT;
    let r = &mut s.thin_disc_rate;
    r.coefficient = Measured::new(2.6, 0.2).unwrap();
    r.luminosity_exponent = Measured::new(1.5, 0.05).unwrap();
    r.mass_exponent = Measured::new(-1.0, 0.03).unwrap();
    r.reference_luminosity = Measured::new(1.0e45, 1.0e44).unwrap();
    r.reference_mass = Measured::new(1.0e8, 1.0e7).unwrap();
    s
}

fn nums(t: &str) -> Vec<f64> {
    t.split(';').map(|x| x.parse().unwrap()).collect()
}

#[test]
fn values_gradients_and_set_deviations_equal_the_oracle() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/thin_disc.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let s = settings();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let v = [
            f[1].parse::<f64>().unwrap(),
            f[2].parse().unwrap(),
            f[3].parse().unwrap(),
        ];
        let value: f64 = f[4].parse().unwrap();
        let grad = nums(f[5]);
        let sd: f64 = f[6].parse().unwrap();
        let p = ed::accretion_rate_thin_disc_msun_yr_propagate(&s, &v, &[0.0; 3], None).unwrap();
        assert!(rel(p.output.value, value) < 1e-12, "{}", f[0]);
        assert!(rel(p.output.std_dev, sd) < 1e-9, "{}", f[0]);
        for i in 0..3 {
            assert!(rel(p.gradient[i], grad[i]) < 1e-9, "{} {i}", f[0]);
        }
        let plain = ed::accretion_rate_thin_disc_msun_yr_with(&s, v[0], v[1], v[2]).unwrap();
        assert_eq!(plain, p.output.value);
        let b = ed::accretion_rate_thin_disc_msun_yr_budget(
            &s,
            Measured::exact(v[0]),
            Measured::exact(v[1]),
            Measured::exact(v[2]),
        )
        .unwrap();
        assert_eq!(b.from_inputs, 0.0);
        assert!(rel(b.from_settings, sd) < 1e-9);
        assert_eq!(b.scatter, 0.0);
        assert!(rel(b.total, sd) < 1e-9);
        n += 1;
    }
    assert_eq!(n, 4);
}

#[test]
fn the_default_set_is_the_equation_of_the_paper() {
    let m = ed::accretion_rate_thin_disc_msun_yr(1.0e45, 1.0e8, 1.0).unwrap();
    assert_eq!(m, 2.6);
    // L x 4 -> 8; M x 2 -> 1/2; cos i 0.5 -> 2^1.5
    let m = ed::accretion_rate_thin_disc_msun_yr(4.0e45, 2.0e8, 0.5).unwrap();
    assert!(rel(m, 2.6 * 8.0 / 2.0 * 2.0_f64.powf(1.5)) < 1e-12);
    assert_eq!(Settings::DEFAULT.thin_disc_rate.key, "davislaor11_mdot");
    assert_eq!(
        named_set_value("davislaor11_mdot", "mass_exponent")
            .unwrap()
            .value(),
        -1.0
    );
    assert!(named_set_value("davislaor11_mdot", "nothing").is_none());
}

#[test]
fn the_set_is_selected_by_key_and_other_keys_are_refused() {
    let mut s = Settings::DEFAULT;
    s.set_named("thin_disc_rate", "davislaor11_mdot").unwrap();
    assert!(s.set_named("thin_disc_rate", "codata2022_iau2015").is_err());
    assert!(s.set_named("constants", "davislaor11_mdot").is_err());
    assert_eq!(
        ThinDiscRate::KEYS,
        &["davislaor11_mdot", "du16_dimensionless_mdot"]
    );
    assert!(
        s.set_named("thin_disc_rate", "du16_dimensionless_mdot")
            .is_err()
    );
    let t = Settings::from_yaml(&s.yaml().to_string()).unwrap();
    assert_eq!(t, s);
}

#[test]
fn a_changed_set_changes_only_this_function() {
    let mut s = Settings::DEFAULT;
    s.thin_disc_rate.coefficient = Measured::exact(5.2);
    let m = ed::accretion_rate_thin_disc_msun_yr_with(&s, 1.0e45, 1.0e8, 1.0).unwrap();
    assert_eq!(m, 5.2);
    assert_eq!(
        ed::eddington_luminosity_erg_s_with(&s, 1.0e8).unwrap(),
        ed::eddington_luminosity_erg_s(1.0e8).unwrap()
    );
    s.thin_disc_rate.reference_mass = Measured::exact(0.0);
    assert!(ed::accretion_rate_thin_disc_msun_yr_with(&s, 1.0e45, 1.0e8, 1.0).is_err());
}

#[test]
fn invalid_arguments_give_errors() {
    let bad = |name| Err(Error::OutOfRange { argument: name });
    for x in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            ed::accretion_rate_thin_disc_msun_yr(x, 1e8, 1.0),
            bad("luminosity_opt_erg_s")
        );
        assert_eq!(
            ed::accretion_rate_thin_disc_msun_yr(1e45, x, 1.0),
            bad("mass_msun")
        );
        assert_eq!(
            ed::accretion_rate_thin_disc_msun_yr(1e45, 1e8, x),
            bad("cos_inclination")
        );
    }
    assert_eq!(
        ed::accretion_rate_thin_disc_msun_yr(1e45, 1e8, 1.0001),
        bad("cos_inclination")
    );
    let e = ed::accretion_rate_thin_disc_msun_yr_u(
        &Settings::DEFAULT,
        Measured::exact(1e45),
        Measured::exact(1e8),
        Measured::exact(0.0),
    );
    assert!(matches!(e, Err(UncertainError::Plain(_))));
}

#[test]
fn monte_carlo_agrees_with_propagation() {
    let s = Settings::DEFAULT;
    let v = [1.0e45, 1.0e8, 0.8];
    let u = [1.0e44, 5.0e6, 0.02];
    let p = ed::accretion_rate_thin_disc_msun_yr_propagate(&s, &v, &u, None).unwrap();
    // xorshift64* with a fixed seed and Box-Muller
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut uni = move || {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let r = state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11;
        (draw_as_f64(r) + 0.5) / 9_007_199_254_740_992.0
    };
    let n = 40_000;
    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        let mut w = [0.0; 3];
        for i in 0..3 {
            let g = (-2.0 * uni().ln()).sqrt() * (2.0 * core::f64::consts::PI * uni()).cos();
            w[i] = v[i] + u[i] * g;
        }
        xs.push(ed::accretion_rate_thin_disc_msun_yr(w[0], w[1], w[2]).unwrap());
    }
    let mean = xs.iter().sum::<f64>() / f64::from(u32::try_from(n).unwrap());
    let var = xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>()
        / (f64::from(u32::try_from(n).unwrap()) - 1.0);
    assert!(rel(var.sqrt(), p.output.std_dev) < 0.03);
}
