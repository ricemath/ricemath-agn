//! Tests of the module `eddington`: reference values from tools/oracle/eddington.py
//! (mpmath, 50 digits), limits, warnings, setting changes and a Monte Carlo check.

#[path = "support/numeric.rs"]
mod numeric;
use numeric::draw_as_f64;

use ricemath_agn::eddington as ed;
use ricemath_agn::{Error, Measured, Settings, UncertainError, WarningKind};
use std::fs;

fn rel(a: f64, b: f64) -> f64 {
    ((a - b) / b).abs()
}

fn settings_of(text: &str) -> Settings {
    let v: Vec<f64> = text.split(';').map(|t| t.parse().unwrap()).collect();
    let mut s = Settings::DEFAULT;
    s.electron_mean_molecular_weight = Measured::new(v[0], 0.1).unwrap();
    s.radiative_efficiency = Measured::new(v[1], 0.02).unwrap();
    s.eddington_rate_efficiency = Measured::new(v[2], 0.03).unwrap();
    s
}

/// The plain value of a function by name.
fn plain(name: &str, s: &Settings, x: &[f64]) -> Result<f64, Error> {
    match name {
        "eddington_luminosity_erg_s" => ed::eddington_luminosity_erg_s_with(s, x[0]),
        "eddington_luminosity_opacity_erg_s" => {
            ed::eddington_luminosity_opacity_erg_s_with(s, x[0], x[1])
        }
        "electron_scattering_opacity_cm2_g" => ed::electron_scattering_opacity_cm2_g_with(s, x[0]),
        "eddington_ratio" => ed::eddington_ratio_with(s, x[0], x[1]),
        "accretion_rate_msun_yr" => ed::accretion_rate_msun_yr_with(s, x[0]),
        "eddington_accretion_rate_msun_yr" => ed::eddington_accretion_rate_msun_yr_with(s, x[0]),
        "salpeter_time_yr" => ed::salpeter_time_yr_with(s, x[0]),
        "mass_after_growth_msun" => ed::mass_after_growth_msun_with(s, x[0], x[1], x[2]),
        other => panic!("unknown function {other}"),
    }
}

/// Value, standard deviation and gradient from the `_propagate` form with zero input deviations.
fn propagated(name: &str, s: &Settings, x: &[f64]) -> (f64, f64, Vec<f64>) {
    macro_rules! go {
        ($f:path, $n:literal) => {{
            let mut v = [0.0; $n];
            v.copy_from_slice(x);
            let p = $f(s, &v, &[0.0; $n], None).unwrap();
            (p.output.value, p.output.std_dev, p.gradient.to_vec())
        }};
    }
    match name {
        "eddington_luminosity_erg_s" => go!(ed::eddington_luminosity_erg_s_propagate, 1),
        "eddington_luminosity_opacity_erg_s" => {
            go!(ed::eddington_luminosity_opacity_erg_s_propagate, 2)
        }
        "electron_scattering_opacity_cm2_g" => {
            go!(ed::electron_scattering_opacity_cm2_g_propagate, 1)
        }
        "eddington_ratio" => go!(ed::eddington_ratio_propagate, 2),
        "accretion_rate_msun_yr" => go!(ed::accretion_rate_msun_yr_propagate, 1),
        "eddington_accretion_rate_msun_yr" => {
            go!(ed::eddington_accretion_rate_msun_yr_propagate, 1)
        }
        "salpeter_time_yr" => go!(ed::salpeter_time_yr_propagate, 1),
        "mass_after_growth_msun" => go!(ed::mass_after_growth_msun_propagate, 3),
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn values_gradients_and_setting_deviations_equal_the_oracle() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/eddington.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let s = settings_of(f[2]);
        let x: Vec<f64> = f[3].split(';').map(|t| t.parse().unwrap()).collect();
        let want: f64 = f[4].parse().unwrap();
        let grad: Vec<f64> = f[5].split(';').map(|t| t.parse().unwrap()).collect();
        let sd: f64 = f[6].parse().unwrap();
        let got = plain(f[1], &s, &x).unwrap();
        assert!(rel(got, want) < 1e-12, "{} value {got} vs {want}", f[0]);
        let (value, std_dev, g) = propagated(f[1], &s, &x);
        assert_eq!(value, got, "{}: same bits", f[0]);
        for (a, b) in g.iter().zip(&grad) {
            assert!(
                a.to_bits() == b.to_bits() || rel(*a, *b) < 1e-9,
                "{} gradient {a} vs {b}",
                f[0]
            );
        }
        assert!(
            std_dev.to_bits() == sd.to_bits() || rel(std_dev, sd) < 1e-9,
            "{} sd {std_dev} vs {sd}",
            f[0]
        );
        n += 1;
    }
    assert_eq!(n, 40);
}

#[test]
fn eddington_luminosity_of_one_solar_mass() {
    let l = ed::eddington_luminosity_erg_s(1.0).unwrap();
    assert!(l > 1.25e38 && l < 1.27e38, "{l}");
}

#[test]
fn opacity_form_agrees_with_the_pure_hydrogen_form() {
    let s = Settings::DEFAULT;
    let kappa = ed::electron_scattering_opacity_cm2_g(1.0).unwrap();
    let b = ed::eddington_luminosity_opacity_erg_s(3.0e7, kappa).unwrap();
    let a = ed::eddington_luminosity_erg_s(3.0e7).unwrap();
    let ratio = s.constants.atomic_mass_constant.value() / s.constants.proton_mass.value();
    assert!(rel(b, a * ratio) < 1e-12);
}

#[test]
fn eddington_rate_equals_rate_at_the_eddington_luminosity() {
    let mut s = Settings::DEFAULT;
    s.eddington_rate_efficiency = s.radiative_efficiency;
    for m in [1.0, 1.0e7, 4.0e9] {
        let l = ed::eddington_luminosity_erg_s_with(&s, m).unwrap();
        let e = ed::accretion_rate_msun_yr_with(&s, l).unwrap();
        let f = ed::eddington_accretion_rate_msun_yr_with(&s, m).unwrap();
        assert!(rel(e, f) < 1e-13, "{e} {f}");
    }
}

#[test]
fn salpeter_time_agrees_with_the_printed_number() {
    let t = ed::salpeter_time_yr(1.0).unwrap();
    // The record prints t = 4.5e7 yr * eta / (0.1 (1 - eta)); eta = 0.1 gives 5.0e7 yr.
    assert!(rel(t, 4.5e7 * 0.1 / (0.1 * 0.9)) < 0.02, "{t}");
    let mut s = Settings::DEFAULT;
    s.set_fraction("radiative_efficiency", 3, 20).unwrap();
    let t = ed::salpeter_time_yr_with(&s, 1.0).unwrap();
    assert!(rel(t, 4.5e7 * 0.15 / (0.1 * 0.85)) < 0.02, "{t}");
    let t = ed::salpeter_time_yr(1.0).unwrap();
    // Ratio 0.5 doubles the time.
    assert!(rel(ed::salpeter_time_yr(0.5).unwrap(), 2.0 * t) < 1e-13);
}

#[test]
fn growth_with_time_zero_gives_the_mass_and_one_e_fold() {
    assert_eq!(ed::mass_after_growth_msun(1.0e6, 0.7, 0.0).unwrap(), 1.0e6);
    let t = ed::salpeter_time_yr(0.7).unwrap();
    let m = ed::mass_after_growth_msun(1.0e6, 0.7, t).unwrap();
    assert!(rel(m, 1.0e6 * core::f64::consts::E) < 1e-12);
}

#[test]
fn a_changed_setting_changes_only_the_functions_that_use_it() {
    let base = Settings::DEFAULT;
    let all = |s: &Settings| -> Vec<f64> {
        vec![
            ed::eddington_luminosity_erg_s_with(s, 1.0e8).unwrap(),
            ed::eddington_luminosity_opacity_erg_s_with(s, 1.0e8, 0.4).unwrap(),
            ed::electron_scattering_opacity_cm2_g_with(s, 0.7).unwrap(),
            ed::eddington_ratio_with(s, 1.0e46, 1.0e8).unwrap(),
            ed::accretion_rate_msun_yr_with(s, 1.0e46).unwrap(),
            ed::eddington_accretion_rate_msun_yr_with(s, 1.0e8).unwrap(),
            ed::salpeter_time_yr_with(s, 1.0).unwrap(),
            ed::mass_after_growth_msun_with(s, 1.0e8, 1.0, 1.0e7).unwrap(),
        ]
    };
    let b = all(&base);
    let changed = |key: &str, v: f64| -> Vec<bool> {
        let mut s = base;
        s.set(key, Measured::exact(v)).unwrap();
        all(&s)
            .iter()
            .zip(&b)
            .map(|(x, y)| x.to_bits() != y.to_bits())
            .collect()
    };
    // Order: a, b, c, d, e, f, g, h.
    assert_eq!(
        changed("electron_mean_molecular_weight", 1.2),
        [true, false, false, true, false, true, true, true]
    );
    assert_eq!(
        changed("radiative_efficiency", 0.2),
        [false, false, false, false, true, false, true, true]
    );
    assert_eq!(
        changed("eddington_rate_efficiency", 0.5),
        [false, false, false, false, false, true, false, false]
    );
    assert_eq!(
        changed("constants.proton_mass", 1.7e-27),
        [true, false, false, true, false, true, true, true]
    );
    assert_eq!(
        changed("constants.atomic_mass_constant", 1.7e-27),
        [false, false, true, false, false, false, false, false]
    );
    assert_eq!(
        changed("constants.julian_year", 3.1e7),
        [false, false, false, false, true, true, true, true]
    );
}

#[test]
fn invalid_arguments_give_errors() {
    let bad = |name| Error::OutOfRange { argument: name };
    for m in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(ed::eddington_luminosity_erg_s(m), Err(bad("mass_msun")));
        assert_eq!(
            ed::eddington_accretion_rate_msun_yr(m),
            Err(bad("mass_msun"))
        );
    }
    assert_eq!(
        ed::eddington_luminosity_opacity_erg_s(1.0, 0.0),
        Err(bad("opacity_cm2_g"))
    );
    assert_eq!(
        ed::eddington_luminosity_opacity_erg_s(-1.0, 0.4),
        Err(bad("mass_msun"))
    );
    assert_eq!(
        ed::electron_scattering_opacity_cm2_g(1.01),
        Err(bad("hydrogen_mass_fraction"))
    );
    assert_eq!(
        ed::electron_scattering_opacity_cm2_g(-0.01),
        Err(bad("hydrogen_mass_fraction"))
    );
    assert_eq!(
        ed::eddington_ratio(0.0, 1.0),
        Err(bad("luminosity_bol_erg_s"))
    );
    assert_eq!(ed::eddington_ratio(1.0, 0.0), Err(bad("mass_msun")));
    assert_eq!(
        ed::accretion_rate_msun_yr(-1.0),
        Err(bad("luminosity_bol_erg_s"))
    );
    assert_eq!(ed::salpeter_time_yr(0.0), Err(bad("eddington_ratio")));
    assert_eq!(
        ed::mass_after_growth_msun(1.0, 0.0, 1.0),
        Err(bad("eddington_ratio"))
    );
    assert_eq!(
        ed::mass_after_growth_msun(0.0, 1.0, 1.0),
        Err(bad("mass_msun"))
    );
    assert_eq!(
        ed::mass_after_growth_msun(1.0, 1.0, -1.0),
        Err(bad("time_yr"))
    );
    assert!(matches!(
        ed::mass_after_growth_msun(1.0, 1.0e300, 1.0e30),
        Err(Error::NotFinite { .. })
    ));
}

#[test]
fn bad_settings_give_an_error_and_do_not_panic() {
    let mut s = Settings::DEFAULT;
    s.radiative_efficiency = Measured::exact(1.0);
    assert!(ed::salpeter_time_yr_with(&s, 1.0).is_err());
    let mut s = Settings::DEFAULT;
    s.electron_mean_molecular_weight = Measured::exact(0.5);
    assert!(ed::eddington_luminosity_erg_s_with(&s, 1.0).is_err());
    let mut s = Settings::DEFAULT;
    assert!(
        s.set("eddington_rate_efficiency", Measured::exact(1.5))
            .is_err()
    );
    assert!(
        s.set("eddington_rate_efficiency", Measured::exact(1.0))
            .is_ok()
    );
    assert!(s.set("radiative_efficiency", Measured::exact(0.0)).is_err());
    assert!(
        s.set("electron_mean_molecular_weight", Measured::exact(2.5))
            .is_ok()
    );
    assert!(
        s.set("electron_mean_molecular_weight", Measured::exact(2.6))
            .is_err()
    );
}

#[test]
fn uncertain_forms_warn_and_refuse() {
    let s = Settings::DEFAULT;
    // Mass within 2 standard deviations of 0: near_limit, full result.
    let r = ed::eddington_luminosity_erg_s_u(&s, Measured::new(1.0, 0.6).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(r.warning.unwrap().input, "mass_msun");
    let r = ed::eddington_luminosity_erg_s_u(&s, Measured::new(1.0, 0.1).unwrap()).unwrap();
    assert!(r.warning.is_none());
    // Hydrogen fraction near 1.
    let r =
        ed::electron_scattering_opacity_cm2_g_u(&s, Measured::new(0.95, 0.04).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "hydrogen_mass_fraction");
    // A nominal value outside the range is an error.
    assert!(matches!(
        ed::eddington_luminosity_erg_s_u(&s, Measured::exact(-1.0)),
        Err(UncertainError::Plain(_))
    ));
    // Bad standard deviation and bad correlations.
    let bad = ed::eddington_ratio_propagate(&s, &[1.0e45, 1.0e7], &[-1.0, 0.0], None);
    assert!(matches!(bad, Err(UncertainError::BadStdDev { .. })));
    let ok = [1.0e45, 1.0e7];
    for r in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[1.0, 0.5], [0.5, 0.9]],
        [[1.0, 1.5], [1.5, 1.0]],
    ] {
        let e = ed::eddington_ratio_propagate(&s, &ok, &[1.0, 1.0], Some(&r));
        assert!(
            matches!(e, Err(UncertainError::BadCorrelation { .. })),
            "{r:?}"
        );
    }
    // Perfect correlation is allowed (positive semidefinite).
    let r = [[1.0, 1.0], [1.0, 1.0]];
    let p = ed::eddington_ratio_propagate(&s, &ok, &[1.0e44, 1.0e6], Some(&r)).unwrap();
    // Both inputs 10 % high together: the ratio does not change, so the variance is 0 up to the
    // settings part.
    assert!(p.output.std_dev / p.output.value < 1e-6);
    // The _u value has the bits of the plain value.
    let u = ed::eddington_ratio_u(
        &s,
        Measured::new(1.0e45, 1.0e44).unwrap(),
        Measured::exact(1.0e7),
    )
    .unwrap();
    assert_eq!(u.value, ed::eddington_ratio(1.0e45, 1.0e7).unwrap());
    // All inputs and settings exact: standard deviation 0.
    let mut exact = Settings::DEFAULT;
    let keys: Vec<String> = [
        "gravitational_constant",
        "proton_mass",
        "speed_of_light",
        "thomson_cross_section",
        "solar_mass_parameter",
    ]
    .iter()
    .map(|k| format!("constants.{k}_sd"))
    .collect();
    for k in &keys {
        exact.set(k, Measured::exact(0.0)).unwrap();
    }
    let u = ed::eddington_luminosity_erg_s_u(&exact, Measured::exact(1.0e8)).unwrap();
    assert_eq!(u.std_dev, 0.0);
}

/// A generator with a fixed seed (xorshift) and Box-Muller normal draws.
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (draw_as_f64(self.0 >> 11) + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (2.0 * core::f64::consts::PI * v).cos()
    }
}

fn sample_sd(values: &[f64]) -> f64 {
    let n = f64::from(u32::try_from(values.len()).unwrap());
    let mean = values.iter().sum::<f64>() / n;
    (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt()
}

#[test]
fn monte_carlo_agrees_with_propagation() {
    let s = Settings::DEFAULT;
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 40_000;
    let (mut ma, mut md, mut mh) = (vec![], vec![], vec![]);
    let rho = 0.6;
    for _ in 0..n {
        let (z1, z2, z3) = (rng.normal(), rng.normal(), rng.normal());
        let mass = 1.0e8 * (1.0 + 0.03 * z1);
        ma.push(ed::eddington_luminosity_erg_s_with(&s, mass).unwrap());
        // Correlated luminosity and mass (rho 0.6), 5 % each.
        let lum = 1.0e46 * (1.0 + 0.05 * z1);
        let mass2 = 1.0e8 * (1.0 + 0.05 * (rho * z1 + (1.0 - rho * rho).sqrt() * z2));
        md.push(ed::eddington_ratio_with(&s, lum, mass2).unwrap());
        let ratio = f64::midpoint(1.0, 0.04 * z2);
        let time = 4.0e7 * (1.0 + 0.02 * z3);
        mh.push(
            ed::mass_after_growth_msun_with(&s, 1.0e6 * (1.0 + 0.03 * z1), ratio, time).unwrap(),
        );
    }
    let pa = ed::eddington_luminosity_erg_s_propagate(&s, &[1.0e8], &[3.0e6], None).unwrap();
    assert!(rel(sample_sd(&ma), pa.output.std_dev) < 0.02);
    let r = [[1.0, rho], [rho, 1.0]];
    let pd =
        ed::eddington_ratio_propagate(&s, &[1.0e46, 1.0e8], &[5.0e44, 5.0e6], Some(&r)).unwrap();
    // Here the luminosity follows z1 and the mass follows rho z1 + ..., so the correlation is rho.
    assert!(
        rel(sample_sd(&md), pd.output.std_dev) < 0.03,
        "{} {}",
        sample_sd(&md),
        pd.output.std_dev
    );
    let ph =
        ed::mass_after_growth_msun_propagate(&s, &[1.0e6, 0.5, 4.0e7], &[3.0e4, 0.02, 8.0e5], None)
            .unwrap();
    // The mass and the ratio are correlated in the sample (z1 and z2 are independent, but the
    // mass uses z1 only and the ratio z2 only), so the three inputs are independent.
    assert!(
        rel(sample_sd(&mh), ph.output.std_dev) < 0.03,
        "{} {}",
        sample_sd(&mh),
        ph.output.std_dev
    );
}

#[test]
fn covariance_overflow_does_not_become_zero() {
    let s = Settings::DEFAULT;
    // The first input derivative is finite and large; its exact input contributes nothing.
    let p = ed::eddington_ratio_propagate(&s, &[1.0e200, 1.0], &[0.0, 1.0], None);
    assert!(p.unwrap().output.std_dev.is_finite());
    let rho = [[1.0, -0.5], [-0.5, 1.0]];
    let correlated =
        ed::eddington_ratio_propagate(&s, &[1.0e45, 1.0e8], &[1.0e200, 1.0e200], Some(&rho))
            .unwrap();
    assert!(correlated.output.std_dev.is_finite() && correlated.output.std_dev > 0.0);
    let ordinary = ed::eddington_ratio_propagate(&s, &[1.0e45, 1.0e8], &[1.0, 0.0], None).unwrap();
    assert!(ordinary.output.std_dev.is_finite() && ordinary.output.std_dev > 0.0);
}
