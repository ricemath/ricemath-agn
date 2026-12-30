//! Tests of the modules `xray` and `radio`: reference values from `tools/oracle/xray_radio.py` (mpmath, 50 digits),
//! identities, limits, named sets and a Monte Carlo check with a fixed seed for each module.
#![expect(
    clippy::cognitive_complexity,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]
#![expect(
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    clippy::too_many_lines,
    reason = "numeric code: the form of the formula"
)]

use ricemath_agn::settings::LogLinearRelation;
use ricemath_agn::{ConfigErrorKind, Error, Measured, Settings, radio as r, xray as x};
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

fn settings_for(key: &str) -> Settings {
    let mut s = Settings::DEFAULT;
    match key {
        "asmus15_x_from_mir" => s.set_named("xray_mir", key).unwrap(),
        "cavagnolo10_14" | "cavagnolo10_200_400" => s.set_named("cavity_power_radio", key).unwrap(),
        _ => {}
    }
    s
}

#[test]
fn reference_values_gradients_and_set_deviations() {
    let text = fs::read_to_string(format!(
        "{}/tests/data/xray_radio.tsv",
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
        let s = settings_for(key);
        let (got, got_grad, got_sd): (f64, Vec<f64>, f64) = match name {
            "power_law_band_ratio" => {
                let v = x::power_law_band_ratio(a[0], a[1], a[2], a[3], a[4]).unwrap();
                let p = x::power_law_band_ratio_propagate(
                    &[a[0], a[1], a[2], a[3], a[4]],
                    &[0.0; 5],
                    None,
                )
                .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "xray_luminosity_erg_s" => {
                let v = x::xray_luminosity_erg_s_with(&s, a[0], a[1], a[2], a[3]).unwrap();
                let p = x::xray_luminosity_erg_s_propagate(
                    &s,
                    &[a[0], a[1], a[2], a[3]],
                    &[0.0; 4],
                    None,
                )
                .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "radio_luminosity_w_hz" => {
                let v = r::radio_luminosity_w_hz_with(&s, a[0], a[1], a[2], a[3]).unwrap();
                let p = r::radio_luminosity_w_hz_propagate(
                    &s,
                    &[a[0], a[1], a[2], a[3]],
                    &[0.0; 4],
                    None,
                )
                .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "radio_loudness" => {
                let v = r::radio_loudness_with(&s, a[0], a[1], a[2], a[3], a[4]).unwrap();
                let p = r::radio_loudness_propagate(
                    &s,
                    &[a[0], a[1], a[2], a[3], a[4]],
                    &[0.0; 5],
                    None,
                )
                .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "log_luminosity_2_10_kev_from_mir_erg_s" => {
                let v = x::log_luminosity_2_10_kev_from_mir_erg_s_with(&s, a[0]).unwrap();
                let p =
                    x::log_luminosity_2_10_kev_from_mir_erg_s_propagate(&s, &[a[0]], &[0.0], None)
                        .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "log_cavity_power_erg_s" => {
                let set = LogLinearRelation::by_key(key).unwrap();
                let v = r::log_cavity_power_erg_s(&set, a[0]).unwrap();
                let p = r::log_cavity_power_erg_s_propagate(&set, &[a[0]], &[0.0], None).unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "log_radio_core_luminosity_erg_s" => {
                let v = r::log_radio_core_luminosity_erg_s_with(&s, a[0], a[1]).unwrap();
                let p = r::log_radio_core_luminosity_erg_s_propagate(
                    &s,
                    &[a[0], a[1]],
                    &[0.0; 2],
                    None,
                )
                .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            "log_mass_msun_from_fundamental_plane" => {
                let v = r::log_mass_msun_from_fundamental_plane_with(&s, a[0], a[1]).unwrap();
                let p = r::log_mass_msun_from_fundamental_plane_propagate(
                    &s,
                    &[a[0], a[1]],
                    &[0.0; 2],
                    None,
                )
                .unwrap();
                (v, p.gradient.to_vec(), p.output.std_dev)
            }
            other => panic!("unknown function {other}"),
        };
        assert!(rel(got, value) < 1e-12, "{name} {key} {a:?}: {got} {value}");
        for (g, w) in got_grad.iter().zip(&grad) {
            assert!(
                (g - w).abs() <= 1e-9 * w.abs().max(1e-3),
                "{name} {key} {a:?}: grad {g} {w}"
            );
        }
        assert!(
            (got_sd - sd).abs() <= 1e-9 * sd.max(1e-3),
            "{name} {key}: sd {got_sd} {sd}"
        );
        n += 1;
    }
    assert!(n >= 40);
}

#[test]
fn band_ratio_identities_and_smooth_limit() {
    let f = x::power_law_band_ratio;
    assert!(rel(f(1.7, 2.0, 10.0, 2.0, 10.0).unwrap(), 1.0) < 1e-15);
    let ab = f(1.9, 0.5, 2.0, 2.0, 10.0).unwrap();
    let bc = f(1.9, 2.0, 10.0, 10.0, 50.0).unwrap();
    let ac = f(1.9, 0.5, 2.0, 10.0, 50.0).unwrap();
    assert!(rel(ab * bc, ac) < 1e-12);
    let c = f(2.0, 2.0, 10.0, 0.5, 2.0).unwrap();
    for g in [2.0 - 1e-9, 2.0 + 1e-9] {
        assert!(rel(f(g, 2.0, 10.0, 0.5, 2.0).unwrap(), c) < 1e-7);
    }
    assert!(f(2.0, 2.0, 10.0, 0.5, 2.0).is_ok());
}

#[test]
fn luminosity_identities() {
    // b: no redshift dependence at photon index 2
    let a = x::xray_luminosity_erg_s(1e-12, 100.0, 0.0, 2.0).unwrap();
    let b = x::xray_luminosity_erg_s(1e-12, 100.0, 1.5, 2.0).unwrap();
    assert!(rel(a, b) < 1e-14);
    // d: spectral index -1 gives no redshift dependence
    let c = r::radio_luminosity_w_hz(0.1, 100.0, 0.0, -1.0).unwrap();
    let d = r::radio_luminosity_w_hz(0.1, 100.0, 2.0, -1.0).unwrap();
    assert!(rel(c, d) < 1e-14);
    // alpha = 1 - G links b and d
    let (g, z, dist) = (1.8, 0.7, 250.0);
    let lx =
        x::xray_luminosity_erg_s(1.0, dist, z, g).unwrap() / (4.0 * core::f64::consts::PI * 1.0);
    let lr = r::radio_luminosity_w_hz(1e26, dist, z, 1.0 - g).unwrap()
        / (4.0 * core::f64::consts::PI * 1.0);
    // lx = D_cm^2 (1+z)^(G-2); lr = D_m^2 (1+z)^(G-2): ratio is (100 cm/m)^2
    assert!(rel(lx / lr, 1e4) < 1e-12);
    // e: alpha 0 gives the plain ratio
    assert!(rel(r::radio_loudness(0.02, 1.4, 1.0, 0.0, 0.001).unwrap(), 20.0) < 1e-14);
}

#[test]
fn settings_sensitivity() {
    let base = Settings::DEFAULT;
    let mut p = base;
    p.set("constants.parsec", m(2.0 * 3.085_677_581_491_367e16, 0.0))
        .unwrap();
    assert_ne!(
        x::xray_luminosity_erg_s_with(&base, 1e-12, 100.0, 0.5, 1.8).unwrap(),
        x::xray_luminosity_erg_s_with(&p, 1e-12, 100.0, 0.5, 1.8).unwrap()
    );
    assert_ne!(
        r::radio_luminosity_w_hz_with(&base, 0.1, 100.0, 0.5, -0.7).unwrap(),
        r::radio_luminosity_w_hz_with(&p, 0.1, 100.0, 0.5, -0.7).unwrap()
    );
    assert_eq!(
        r::radio_loudness_with(&base, 0.01, 1.4, 1.0, -0.5, 0.001).unwrap(),
        r::radio_loudness_with(&p, 0.01, 1.4, 1.0, -0.5, 0.001).unwrap()
    );
    let mut q = base;
    q.set("radio_loudness_frequency_ghz", m(10.0, 0.0)).unwrap();
    assert_ne!(
        r::radio_loudness_with(&base, 0.01, 1.4, 1.0, -0.5, 0.001).unwrap(),
        r::radio_loudness_with(&q, 0.01, 1.4, 1.0, -0.5, 0.001).unwrap()
    );
    assert_eq!(
        x::xray_luminosity_erg_s_with(&base, 1e-12, 100.0, 0.5, 1.8).unwrap(),
        x::xray_luminosity_erg_s_with(&q, 1e-12, 100.0, 0.5, 1.8).unwrap()
    );
    assert_eq!(
        r::radio_luminosity_w_hz_with(&base, 0.1, 100.0, 0.5, -0.7).unwrap(),
        r::radio_luminosity_w_hz_with(&q, 0.1, 100.0, 0.5, -0.7).unwrap()
    );
}

#[test]
fn sets_at_their_references_and_unknown_sets() {
    // y = log_reference_y + intercept at the reference values
    let v = x::log_luminosity_2_10_kev_from_mir_erg_s(43.0).unwrap();
    assert!(rel(v, 43.0 - 0.32) < 1e-14);
    let c = LogLinearRelation::by_key("cavagnolo10_14").unwrap();
    assert!(rel(r::log_cavity_power_erg_s(&c, 40.0).unwrap(), 42.0 + 1.91) < 1e-14);
    let c2 = LogLinearRelation::by_key("cavagnolo10_200_400").unwrap();
    assert!(rel(r::log_cavity_power_erg_s(&c2, 40.0).unwrap(), 42.0 + 1.54) < 1e-14);
    let mut s = Settings::DEFAULT;
    assert!(r::log_mass_msun_from_fundamental_plane_with(&s, 38.0, 40.0).is_ok());
    assert!(
        rel(
            r::log_mass_msun_from_fundamental_plane_with(&s, 38.0, 40.0).unwrap(),
            8.55
        ) < 1e-14
    );
    assert!(
        rel(
            r::log_radio_core_luminosity_erg_s_with(&s, 40.0, 8.0).unwrap(),
            7.33 + 0.0 + 0.6 * 40.0 + 0.78 * 8.0
        ) < 1e-12
    );
    for (field, key) in [
        ("xray_mir", "cavagnolo10_14"),
        ("cavity_power_radio", "asmus15_x_from_mir"),
        ("fundamental_plane_radio", "gultekin19_mass_predictor"),
        ("fundamental_plane_mass", "merloni03_fundamental_plane"),
        ("xray_mir", "merloni03_fundamental_plane"),
    ] {
        assert_eq!(
            s.set_named(field, key).unwrap_err().kind,
            ConfigErrorKind::UnknownSet,
            "{field} {key}"
        );
    }
    assert!(
        s.set_named("fundamental_plane_mass", "gultekin19_mass_predictor")
            .is_ok()
    );
    assert_eq!(c.scatter, 0.78);
    assert_eq!(Settings::DEFAULT.xray_mir.scatter, 0.0);
}

#[test]
fn invalid_inputs_give_errors() {
    let oor = |e: Error| matches!(e, Error::OutOfRange { .. });
    assert!(oor(
        x::power_law_band_ratio(f64::NAN, 2.0, 10.0, 0.5, 2.0).unwrap_err()
    ));
    assert!(oor(
        x::power_law_band_ratio(1.8, 10.0, 2.0, 0.5, 2.0).unwrap_err()
    ));
    assert!(oor(
        x::power_law_band_ratio(1.8, 0.0, 2.0, 0.5, 2.0).unwrap_err()
    ));
    assert!(oor(
        x::power_law_band_ratio(1.8, 2.0, 10.0, 2.0, 2.0).unwrap_err()
    ));
    assert!(oor(
        x::xray_luminosity_erg_s(0.0, 100.0, 0.0, 1.8).unwrap_err()
    ));
    assert!(oor(
        x::xray_luminosity_erg_s(1e-12, -1.0, 0.0, 1.8).unwrap_err()
    ));
    assert!(oor(
        x::xray_luminosity_erg_s(1e-12, 100.0, -0.1, 1.8).unwrap_err()
    ));
    assert!(oor(x::xray_luminosity_erg_s(
        1e-12,
        100.0,
        0.0,
        f64::INFINITY
    )
    .unwrap_err()));
    assert!(oor(
        x::log_luminosity_2_10_kev_from_mir_erg_s(f64::NAN).unwrap_err()
    ));
    assert!(oor(
        r::radio_luminosity_w_hz(0.0, 100.0, 0.0, -0.7).unwrap_err()
    ));
    assert!(oor(
        r::radio_luminosity_w_hz(1.0, 0.0, 0.0, -0.7).unwrap_err()
    ));
    assert!(oor(
        r::radio_luminosity_w_hz(1.0, 100.0, -1.0, -0.7).unwrap_err()
    ));
    assert!(oor(
        r::radio_luminosity_w_hz(1.0, 100.0, 0.0, f64::NAN).unwrap_err()
    ));
    assert!(oor(r::radio_loudness(0.0, 1.4, 1.0, 0.0, 1e-3).unwrap_err()));
    assert!(oor(r::radio_loudness(0.1, 0.0, 1.0, 0.0, 1e-3).unwrap_err()));
    assert!(oor(
        r::radio_loudness(0.1, 1.4, -1.0, 0.0, 1e-3).unwrap_err()
    ));
    assert!(oor(
        r::radio_loudness(0.1, 1.4, 1.0, f64::NAN, 1e-3).unwrap_err()
    ));
    assert!(oor(r::radio_loudness(0.1, 1.4, 1.0, 0.0, 0.0).unwrap_err()));
    let c = LogLinearRelation::by_key("cavagnolo10_14").unwrap();
    assert!(oor(
        r::log_cavity_power_erg_s(&c, f64::INFINITY).unwrap_err()
    ));
    let s = Settings::DEFAULT;
    assert!(oor(r::log_radio_core_luminosity_erg_s_with(
        &s,
        f64::NAN,
        8.0
    )
    .unwrap_err()));
    assert!(oor(r::log_radio_core_luminosity_erg_s_with(
        &s,
        40.0,
        f64::NAN
    )
    .unwrap_err()));
    assert!(oor(r::log_mass_msun_from_fundamental_plane_with(
        &s,
        f64::NAN,
        40.0
    )
    .unwrap_err()));
    assert!(oor(r::log_mass_msun_from_fundamental_plane_with(
        &s,
        38.0,
        f64::NAN
    )
    .unwrap_err()));
    assert!(r::log_cavity_power_erg_s_budget(&c, m(f64::INFINITY, 0.1)).is_err());
}

#[test]
fn budget_has_scatter_and_parts() {
    let c = LogLinearRelation::by_key("cavagnolo10_14").unwrap();
    let b = r::log_cavity_power_erg_s_budget(&c, m(40.0, 0.1)).unwrap();
    assert!(rel(b.scatter, 0.78) < 1e-14 && b.from_inputs > 0.0 && b.from_settings > 0.0);
    let t = (b.from_inputs.powi(2) + b.from_settings.powi(2) + b.scatter.powi(2)).sqrt();
    assert!(rel(b.total, t) < 1e-14);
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

fn sd_of(f: &mut dyn FnMut() -> f64) -> f64 {
    let n = 40_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let y = f();
        s += y;
        s2 += y * y;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

#[test]
fn monte_carlo_xray() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let (f, d, z, g) = (1e-12, 100.0, 0.3, 1.9);
    let s = Settings::DEFAULT;
    let p = x::xray_luminosity_erg_s_propagate(
        &s,
        &[f, d, z, g],
        &[0.05 * f, 0.02 * d, 0.0, 0.1],
        None,
    )
    .unwrap();
    let sd = sd_of(&mut || {
        x::xray_luminosity_erg_s_with(
            &s,
            f * (1.0 + 0.05 * rng.normal()),
            d * (1.0 + 0.02 * rng.normal()),
            z,
            g + 0.1 * rng.normal(),
        )
        .unwrap()
    });
    let y = x::xray_luminosity_erg_s_with(&s, f, d, z, g).unwrap();
    assert!(
        rel(sd / y, p.output.std_dev / y) < 0.03,
        "{sd} {}",
        p.output.std_dev
    );
}

#[test]
fn monte_carlo_radio() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let (l1, l2) = (40.0, 8.0);
    let s = Settings::DEFAULT;
    let p = r::log_radio_core_luminosity_erg_s_propagate(&s, &[l1, l2], &[0.2, 0.3], None).unwrap();
    // coefficients: intercept 7.33 +- 4.07, slopes 0.60 and 0.78 +- 0.11 (independent)
    let sd = sd_of(&mut || {
        let (a, b, c) = (
            7.33 + 4.07 * rng.normal(),
            0.60 + 0.11 * rng.normal(),
            0.78 + 0.11 * rng.normal(),
        );
        a + b * (l1 + 0.2 * rng.normal()) + c * (l2 + 0.3 * rng.normal())
    });
    assert!(
        rel(sd, p.output.std_dev) < 0.03,
        "{sd} {}",
        p.output.std_dev
    );
}
