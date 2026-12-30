//! Tests of the module `scaling`: reference values from `tools/oracle/scaling.py` (mpmath, 50 digits),
//! identities, limits, named sets and a Monte Carlo check with a fixed seed.
#![expect(
    clippy::cognitive_complexity,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]
#![expect(
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "numeric code: the form of the formula"
)]

use core::f64::consts::LN_10;
use ricemath_agn::scaling as sc;
use ricemath_agn::settings::{HostScaling, named_set_value};
use ricemath_agn::{Error, Measured, Settings, UncertainError};
use std::fs;

fn rel(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        a.abs()
    } else {
        ((a - b) / b).abs()
    }
}

fn m(value: f64, sd: f64) -> Measured<f64> {
    Measured::new(value, sd).unwrap()
}

fn nums(t: &str) -> Vec<f64> {
    t.split(';').map(|v| v.parse().unwrap()).collect()
}

fn set(key: &str) -> HostScaling {
    HostScaling::by_key(key).unwrap()
}

#[test]
fn reference_values_gradients_and_set_deviations() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/scaling.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (name, key) = (f[0], f[1]);
        let a = nums(f[2]);
        let (value, grad, sd) = (
            f[3].parse::<f64>().unwrap(),
            nums(f[4]),
            f[5].parse::<f64>().unwrap(),
        );
        let s = Settings::DEFAULT;
        let (got, got_grad, got_sd): (f64, Vec<f64>, f64) = match name {
            "host_log_mass_msun" => {
                let st = set(key);
                let v = sc::host_log_mass_msun(&st, a[0]).unwrap();
                let p = sc::host_log_mass_msun_propagate(&st, &[a[0]], &[0.0], None).unwrap();
                let u = sc::host_log_mass_msun_u(&st, Measured::exact(a[0])).unwrap();
                assert_eq!(u.std_dev, p.output.std_dev);
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "sphere_of_influence_radius_pc" => {
                let v = sc::sphere_of_influence_radius_pc(a[0], a[1]).unwrap();
                let p =
                    sc::sphere_of_influence_radius_pc_propagate(&s, &[a[0], a[1]], &[0.0; 2], None)
                        .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "sphere_of_influence_angle_arcsec" => {
                let v = sc::sphere_of_influence_angle_arcsec(a[0], a[1], a[2]).unwrap();
                let p = sc::sphere_of_influence_angle_arcsec_propagate(
                    &s,
                    &[a[0], a[1], a[2]],
                    &[0.0; 3],
                    None,
                )
                .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            other => panic!("unknown function {other}"),
        };
        assert!(
            rel(got, value) < 1e-13 || (got - value).abs() < 1e-13,
            "{name} {key}: {got} {value}"
        );
        for (g, w) in got_grad.iter().zip(&grad) {
            assert!(rel(*g, *w) < 1e-9, "gradient {name} {key}: {g} {w}");
        }
        assert!(rel(got_sd, sd) < 1e-9, "sd {name} {key}: {got_sd} {sd}");
        n += 1;
    }
    assert_eq!(n, 19 * 3 + 6);
}

#[test]
fn at_the_reference_the_form_gives_the_zero_point_and_the_mass_unit() {
    for key in HostScaling::KEYS {
        let st = set(key);
        let v = |c: &str| named_set_value(key, c).unwrap().value();
        let want = v("zero_point") + (v("coefficient") * v("mass_unit_msun")).log10();
        let got = sc::host_log_mass_msun(&st, v("reference")).unwrap();
        assert!((got - want).abs() < 1e-12, "{key}");
        let e = v("exponent");
        let up = sc::host_log_mass_msun(&st, 10.0 * v("reference")).unwrap();
        assert!(
            (up - got - e).abs() < 1e-12,
            "{key}: ten times x adds the exponent"
        );
        let x = 3.3 * v("reference");
        let p = sc::host_log_mass_msun_propagate(&st, &[x], &[0.0], None).unwrap();
        assert!(rel(p.gradient[0], e / (x * LN_10)) < 1e-14, "{key}");
    }
    assert_eq!(HostScaling::KEYS.len(), 19);
}

#[test]
fn the_default_functions_equal_the_form_with_their_set() {
    let d = Settings::DEFAULT;
    let cases: [(&str, HostScaling, f64); 5] = [
        ("sigma", d.scaling_velocity_dispersion, 180.0),
        ("bulge", d.scaling_bulge_mass, 3.0e10),
        ("lk", d.scaling_bulge_luminosity_k, 4.0e10),
        ("lv", d.scaling_bulge_luminosity_v, 5.0e10),
        ("mstar", d.scaling_stellar_mass, 6.0e10),
    ];
    let keys = [
        "kh13_msigma",
        "kh13_mbulge",
        "kh13_mlk",
        "mm13_ml_early",
        "rv15_mbh_mstar_agn",
    ];
    for ((name, st, x), key) in cases.iter().zip(keys) {
        assert_eq!(st.key, key, "{name}");
        let a = sc::host_log_mass_msun(st, *x).unwrap();
        let b = match *name {
            "sigma" => sc::log_mass_msun_from_velocity_dispersion(*x),
            "bulge" => sc::log_mass_msun_from_bulge_mass(*x),
            "lk" => sc::log_mass_msun_from_bulge_luminosity_k(*x),
            "lv" => sc::log_mass_msun_from_bulge_luminosity_v(*x),
            _ => sc::log_mass_msun_from_stellar_mass(*x),
        }
        .unwrap();
        assert_eq!(a, b, "{name}");
    }
}

#[test]
fn a_changed_field_changes_its_own_function_only() {
    let base = Settings::DEFAULT;
    let x = 150.0;
    let mut s = base;
    s.set_named("scaling_velocity_dispersion", "mm13_msigma_early")
        .unwrap();
    assert_ne!(
        sc::log_mass_msun_from_velocity_dispersion_with(&s, x).unwrap(),
        sc::log_mass_msun_from_velocity_dispersion_with(&base, x).unwrap()
    );
    let (a, b) = (1.0e10, 1.0e10);
    assert_eq!(
        sc::log_mass_msun_from_bulge_mass_with(&s, a).unwrap(),
        sc::log_mass_msun_from_bulge_mass_with(&base, a).unwrap()
    );
    assert_eq!(
        sc::log_mass_msun_from_stellar_mass_with(&s, b).unwrap(),
        sc::log_mass_msun_from_stellar_mass_with(&base, b).unwrap()
    );
    let mut t = base;
    t.set_named("scaling_stellar_mass", "gsh20_mstar_early")
        .unwrap();
    assert_ne!(
        sc::log_mass_msun_from_stellar_mass_with(&t, b).unwrap(),
        sc::log_mass_msun_from_stellar_mass_with(&base, b).unwrap()
    );
    assert_eq!(
        sc::log_mass_msun_from_velocity_dispersion_with(&t, x).unwrap(),
        sc::log_mass_msun_from_velocity_dispersion_with(&base, x).unwrap()
    );
    // A coefficient set by key changes only its own field.
    let mut u = base;
    u.set("scaling_bulge_mass.exponent", Measured::exact(1.0))
        .unwrap();
    assert_ne!(
        sc::log_mass_msun_from_bulge_mass_with(&u, 1.0e12).unwrap(),
        sc::log_mass_msun_from_bulge_mass_with(&base, 1.0e12).unwrap()
    );
    assert_eq!(
        sc::log_mass_msun_from_bulge_luminosity_k_with(&u, 1.0e12).unwrap(),
        sc::log_mass_msun_from_bulge_luminosity_k_with(&base, 1.0e12).unwrap()
    );
}

#[test]
fn the_sphere_of_influence_scales_as_defined() {
    let r = sc::sphere_of_influence_radius_pc(1.0e8, 200.0).unwrap();
    assert!(r > 10.0 && r < 11.0, "{r}");
    let r2 = sc::sphere_of_influence_radius_pc(3.0e8, 200.0).unwrap();
    assert!(rel(r2, 3.0 * r) < 1e-14);
    let r4 = sc::sphere_of_influence_radius_pc(1.0e8, 400.0).unwrap();
    assert!(rel(r4, r / 4.0) < 1e-14);
    let t = sc::sphere_of_influence_angle_arcsec(1.0e8, 200.0, 10.0).unwrap();
    let t2 = sc::sphere_of_influence_angle_arcsec(1.0e8, 200.0, 20.0).unwrap();
    assert!(rel(t2, t / 2.0) < 1e-14);
    // The angle is the radius over the distance, in arcsecond: 1 pc at 1 pc is 206264.8 arcsecond.
    let unit = sc::sphere_of_influence_angle_arcsec(1.0e8, 200.0, 1.0e-6).unwrap();
    assert!(rel(unit, r * 648_000.0 / core::f64::consts::PI) < 1e-12);
}

#[test]
fn the_log_form_of_kh13_agrees_with_its_linear_form() {
    let st = set("kh13_msigma");
    let at_ref = 10f64.powf(sc::host_log_mass_msun(&st, 200.0).unwrap());
    let linear = 0.309e9;
    assert!(rel(at_ref, linear) < 0.01, "{at_ref}");
}

#[test]
fn a_budget_total_is_never_below_the_scatter() {
    for key in HostScaling::KEYS {
        let st = set(key);
        let r = named_set_value(key, "reference").unwrap().value();
        for f in [0.3, 1.0, 20.0] {
            let b = sc::host_log_mass_msun_budget(&st, m(f * r, 0.05 * f * r)).unwrap();
            assert!(b.total >= b.scatter, "{key}");
            assert!(
                b.scatter > 0.0 && b.from_settings > 0.0 && b.from_inputs > 0.0,
                "{key}"
            );
            let t = (b.from_inputs.powi(2) + b.from_settings.powi(2) + b.scatter.powi(2)).sqrt();
            assert!(rel(b.total, t) < 1e-14, "{key}");
        }
    }
    let d = Settings::DEFAULT;
    let b = sc::log_mass_msun_from_stellar_mass_budget(&d, Measured::exact(1.0e10)).unwrap();
    assert_eq!(b.scatter, 0.24);
}

#[test]
fn invalid_inputs_give_errors() {
    let st = set("kh13_msigma");
    let d = Settings::DEFAULT;
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            matches!(
                sc::host_log_mass_msun(&st, bad),
                Err(Error::OutOfRange { .. })
            ),
            "{bad}"
        );
        assert!(sc::log_mass_msun_from_velocity_dispersion(bad).is_err());
        assert!(sc::log_mass_msun_from_bulge_mass(bad).is_err());
        assert!(sc::log_mass_msun_from_bulge_luminosity_k(bad).is_err());
        assert!(sc::log_mass_msun_from_bulge_luminosity_v(bad).is_err());
        assert!(sc::log_mass_msun_from_stellar_mass(bad).is_err());
        assert!(sc::sphere_of_influence_radius_pc(bad, 200.0).is_err());
        assert!(sc::sphere_of_influence_radius_pc(1.0e8, bad).is_err());
        assert!(sc::sphere_of_influence_angle_arcsec(bad, 200.0, 10.0).is_err());
        assert!(sc::sphere_of_influence_angle_arcsec(1.0e8, bad, 10.0).is_err());
        assert!(sc::sphere_of_influence_angle_arcsec(1.0e8, 200.0, bad).is_err());
    }
    assert!(matches!(
        sc::host_log_mass_msun_u(&st, Measured::exact(-3.0)),
        Err(UncertainError::Plain(Error::OutOfRange { .. }))
    ));
    assert!(sc::host_log_mass_msun_propagate(&st, &[200.0], &[-1.0], None).is_err());
    // A set with a coefficient outside its range.
    for bad in [
        HostScaling {
            coefficient: m(0.0, 0.0),
            ..st
        },
        HostScaling {
            mass_unit_msun: m(-1.0, 0.0),
            ..st
        },
        HostScaling {
            reference: m(0.0, 0.0),
            ..st
        },
        HostScaling {
            exponent: m(10.5, 0.0),
            ..st
        },
        HostScaling {
            zero_point: m(100.5, 0.0),
            ..st
        },
    ] {
        assert!(matches!(
            sc::host_log_mass_msun(&bad, 200.0),
            Err(Error::OutOfRange { argument: "set" })
        ));
        assert!(sc::host_log_mass_msun_budget(&bad, Measured::exact(200.0)).is_err());
    }
    let mut s = d;
    assert!(
        s.set(
            "scaling_velocity_dispersion.exponent",
            Measured::exact(10.5)
        )
        .is_err()
    );
    assert!(
        s.set(
            "scaling_velocity_dispersion.reference",
            Measured::exact(0.0)
        )
        .is_err()
    );
}

#[test]
fn the_fields_accept_their_own_sets_only() {
    let mut s = Settings::DEFAULT;
    assert!(
        s.set_named("scaling_velocity_dispersion", "gsh20_msigma_early")
            .is_ok()
    );
    assert!(
        s.set_named("scaling_velocity_dispersion", "kh13_mbulge")
            .is_err()
    );
    assert!(s.set_named("scaling_bulge_mass", "mm13_mbulge_dyn").is_ok());
    assert!(
        s.set_named("scaling_bulge_mass", "rv15_mbh_mstar_agn")
            .is_err()
    );
    assert!(
        s.set_named("scaling_stellar_mass", "rv15_mbh_mstar_ellipticals")
            .is_ok()
    );
    assert!(
        s.set_named("scaling_bulge_luminosity_v", "gultekin09_ml_v")
            .is_ok()
    );
    assert!(
        s.set_named("scaling_bulge_luminosity_k", "mm13_ml_early")
            .is_err()
    );
    assert!(s.validate().is_ok());
    assert!(named_set_value("kh13_msigma", "mass_unit_msun").is_some());
    assert!(named_set_value("kh13_msigma", "nothing").is_none());
}

struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        ((self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (2.0 * core::f64::consts::PI * v).cos()
    }
}

#[test]
fn monte_carlo_scaling() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (x, ux) = (180.0, 9.0);
    let st = set("mm13_msigma_all");
    let p = sc::host_log_mass_msun_propagate(&st, &[x], &[ux], None).unwrap();
    let c = |n: &str| named_set_value("mm13_msigma_all", n).unwrap();
    let n = 40_000;
    let (mut s1, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let draw = HostScaling {
            zero_point: Measured::exact(
                c("zero_point").value() + c("zero_point").std_dev() * rng.normal(),
            ),
            exponent: Measured::exact(
                c("exponent").value() + c("exponent").std_dev() * rng.normal(),
            ),
            ..st
        };
        let y = sc::host_log_mass_msun(&draw, x + ux * rng.normal()).unwrap();
        s1 += y;
        s2 += y * y;
    }
    let mean = s1 / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        rel(sd, p.output.std_dev) < 0.03,
        "{sd} {}",
        p.output.std_dev
    );
}
