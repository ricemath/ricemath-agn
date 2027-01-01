//! Tests of the module `bolometric`: reference values from `tools/oracle/bolometric.py` (mpmath, 50 digits),
//! identities, limits, named sets and a Monte Carlo check with a fixed seed.

#[path = "support/numeric.rs"]
mod numeric;
use numeric::draw_as_f64;

use ricemath_agn::bolometric as b;
use ricemath_agn::settings::{
    ConstantCorrection, LogLinearRelation, LogPowerCorrection, PowerLawCorrection, named_set_value,
};
use ricemath_agn::{ConfigErrorKind, Error, Measured, Settings, UncertainError};

fn rel(a: f64, x: f64) -> f64 {
    if x == 0.0 {
        a.abs()
    } else {
        ((a - x) / x).abs()
    }
}

fn m(value: f64, sd: f64) -> Measured<f64> {
    Measured::new(value, sd).unwrap()
}

fn nums(t: &str) -> Vec<f64> {
    t.split(';').map(|x| x.parse().unwrap()).collect()
}

fn settings_for(key: &str) -> Settings {
    let mut s = Settings::DEFAULT;
    if key.ends_with("_lx_general") {
        s.set_named("xray_correction_from_x", key).unwrap();
    } else if key.starts_with("duras20_kx_lbol") {
        s.set_named("xray_correction_from_bol", key).unwrap();
    } else if key.starts_with("lusso16") {
        s.set_named("lx_luv", key).unwrap();
    }
    s
}

#[test]
fn reference_values_gradients_and_set_deviations() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/bolometric.tsv"
    ))
    .unwrap();
    let mut n = 0;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (name, key) = (f[0], f[1]);
        let args = nums(f[2]);
        let (value, grad, sd) = (
            f[3].parse::<f64>().unwrap(),
            nums(f[4]),
            f[5].parse::<f64>().unwrap(),
        );
        let s = settings_for(key);
        let zero = vec![0.0; args.len()];
        let (got, got_grad, got_sd) = match name {
            "bolometric_luminosity_constant_erg_s" => {
                reference_bolometric_luminosity_constant_erg_s(key, &args)
            }
            "bolometric_luminosity_power_law_erg_s" => {
                reference_bolometric_luminosity_power_law_erg_s(key, &args)
            }
            "xray_bolometric_correction" => reference_xray_bolometric_correction(&args, &s),
            "bolometric_luminosity_xray_erg_s" => {
                reference_bolometric_luminosity_xray_erg_s(&args, &s)
            }
            "bolometric_luminosity_continuum_erg_s" => {
                reference_bolometric_luminosity_continuum_erg_s(key, &args, &s)
            }
            "log_luminosity_2_kev_erg_s_hz" => reference_log_luminosity_2_kev_erg_s_hz(&args, &s),
            "alpha_ox_expected" => reference_alpha_ox_expected(&args, &s),
            "alpha_ox" => reference_alpha_ox(&args, &s),
            other => panic!("unknown function {other}"),
        };
        assert_eq!(zero.len(), got_grad.len());
        assert!(
            rel(got, value) < 1e-12 || (value == 0.0 && got.abs() < 1e-15),
            "{name} {key} value {got} {value}"
        );
        for (g, w) in got_grad.iter().zip(&grad) {
            assert!(rel(*g, *w) < 1e-9, "{name} {key} gradient {g} {w}");
        }
        assert!(
            rel(got_sd, sd) < 1e-9 || (sd == 0.0 && got_sd < 1e-300),
            "{name} {key} sd {got_sd} {sd}"
        );
        n += 1;
    }
    assert_eq!(n, 35 + 6 + 3 + 9);
}

#[test]
fn doubling_and_reference_identities() {
    let h = ConstantCorrection::HECKMAN04_OIII;
    let a = b::bolometric_luminosity_constant_erg_s(&h, 3.0e41).unwrap();
    let c = b::bolometric_luminosity_constant_erg_s(&h, 6.0e41).unwrap();
    assert!(rel(c, 2.0 * a) < 1e-14);
    let p = PowerLawCorrection::NETZER19_XRAY;
    let at_ref = b::bolometric_luminosity_power_law_erg_s(&p, 1.0e42).unwrap();
    assert!(rel(at_ref, 7.0e42) < 1e-14);
    // K(L) = 2 a where log10(L / L_sun) = b
    let s = Settings::DEFAULT;
    let set = s.xray_correction_from_bol;
    let lsun_erg = s.constants.solar_luminosity.value() * 1.0e7;
    let l = lsun_erg * libm_pow10(set.b.value());
    let k = b::xray_bolometric_correction(l).unwrap();
    assert!(rel(k, 2.0 * set.a.value()) < 1e-9);
    // alpha_ox
    assert_eq!(b::alpha_ox(3.0e29, 3.0e29).unwrap(), 0.0);
    let up = b::alpha_ox(1.0e31, 1.0e26).unwrap();
    let down = b::alpha_ox(1.0e26, 1.0e31).unwrap();
    assert!(up < 0.0 && rel(up, -down) < 1e-14);
}

fn libm_pow10(x: f64) -> f64 {
    10f64.powf(x)
}

#[test]
fn constants_change_only_what_they_should() {
    let base = Settings::DEFAULT;
    let mut h = base;
    h.set("constants.planck_constant", Measured::exact(7.0e-34))
        .unwrap();
    assert_ne!(
        b::alpha_ox_with(&h, 1.0e31, 1.0e26).unwrap(),
        b::alpha_ox(1.0e31, 1.0e26).unwrap()
    );
    assert_eq!(
        b::xray_bolometric_correction_with(&h, 1.0e45).unwrap(),
        b::xray_bolometric_correction(1.0e45).unwrap()
    );
    assert_eq!(
        b::bolometric_luminosity_xray_erg_s_with(&h, 1.0e44).unwrap(),
        b::bolometric_luminosity_xray_erg_s(1.0e44).unwrap()
    );
    let mut l = base;
    l.set("constants.solar_luminosity", Measured::exact(3.0e26))
        .unwrap();
    assert_ne!(
        b::xray_bolometric_correction_with(&l, 1.0e45).unwrap(),
        b::xray_bolometric_correction(1.0e45).unwrap()
    );
    assert_ne!(
        b::bolometric_luminosity_xray_erg_s_with(&l, 1.0e44).unwrap(),
        b::bolometric_luminosity_xray_erg_s(1.0e44).unwrap()
    );
    assert_eq!(
        b::alpha_ox_with(&l, 1.0e31, 1.0e26).unwrap(),
        b::alpha_ox(1.0e31, 1.0e26).unwrap()
    );
}

#[test]
fn set_named_accepts_only_the_sets_of_each_field() {
    let mut s = Settings::DEFAULT;
    assert!(
        s.set_named("xray_correction_from_bol", "duras20_kx_lbol_type2")
            .is_ok()
    );
    let e = s
        .set_named("xray_correction_from_bol", "duras20_kx_lx_general")
        .unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::UnknownSet);
    assert_eq!(
        s.set_named("xray_correction_from_x", "duras20_kx_lbol_general")
            .unwrap_err()
            .kind,
        ConfigErrorKind::UnknownSet
    );
    assert_eq!(
        s.set_named("power_law_correction", "heckman04_oiii")
            .unwrap_err()
            .kind,
        ConfigErrorKind::UnknownSet
    );
    assert_eq!(s.power_law_correction.key, "netzer19_5100");
    assert_eq!(
        named_set_value("netzer19_1400", "exponent")
            .unwrap()
            .value(),
        -0.1
    );
}

#[test]
fn invalid_inputs_give_errors() {
    let h = ConstantCorrection::HECKMAN04_OIII;
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            b::bolometric_luminosity_constant_erg_s(&h, bad),
            Err(Error::OutOfRange {
                argument: "luminosity_erg_s"
            })
        ));
        assert!(
            b::bolometric_luminosity_power_law_erg_s(&PowerLawCorrection::NETZER19_5100, bad)
                .is_err()
        );
        assert!(b::xray_bolometric_correction(bad).is_err());
        assert!(b::bolometric_luminosity_xray_erg_s(bad).is_err());
        assert!(b::alpha_ox(bad, 1.0e26).is_err());
        assert!(b::alpha_ox(1.0e31, bad).is_err());
    }
    // at or below L_sun the logarithm is not above 0
    assert!(b::xray_bolometric_correction(3.828e33).is_err());
    assert!(b::bolometric_luminosity_xray_erg_s(1.0e30).is_err());
    assert!(matches!(
        b::xray_bolometric_correction_u(&Settings::DEFAULT, m(1.0e30, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(b::alpha_ox_u(&Settings::DEFAULT, m(1.0e31, 0.0), Measured::exact(1.0e26)).is_ok());
    let mut bad_set: LogPowerCorrection = Settings::DEFAULT.xray_correction_from_bol;
    bad_set.b = Measured::exact(0.0);
    let mut s = Settings::DEFAULT;
    s.xray_correction_from_bol = bad_set;
    assert!(b::xray_bolometric_correction_with(&s, 1.0e45).is_err());
}

#[test]
fn budget_scatter_is_ln10_times_result_times_scatter() {
    let h = ConstantCorrection::HECKMAN04_OIII;
    let bud = b::bolometric_luminosity_constant_erg_s_budget(&h, Measured::exact(1.0e41)).unwrap();
    assert!(rel(bud.scatter, core::f64::consts::LN_10 * bud.value * 0.38) < 1e-14);
    let s = Settings::DEFAULT;
    let k = b::xray_bolometric_correction_budget(&s, Measured::exact(1.0e45)).unwrap();
    assert!(
        rel(
            k.scatter,
            core::f64::consts::LN_10 * k.value * s.xray_correction_from_bol.scatter
        ) < 1e-14
    );
    let x = b::bolometric_luminosity_xray_erg_s_budget(&s, Measured::exact(1.0e44)).unwrap();
    assert!(
        rel(
            x.scatter,
            core::f64::consts::LN_10 * x.value * s.xray_correction_from_x.scatter
        ) < 1e-14
    );
    assert!(x.from_settings > 0.0 && x.from_inputs == 0.0);
}

/// A small fixed-seed generator (xorshift64*) and a Box-Muller normal deviate.
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (draw_as_f64(self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) + 0.5)
            / draw_as_f64(1_u64 << 53)
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (2.0 * core::f64::consts::PI * v).cos()
    }
}

#[test]
fn monte_carlo_agrees_with_the_propagated_deviation() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    // alpha_ox with two inputs of 3 % and 5 %
    let (l1, l2) = (1.0e31, 1.0e26);
    let s = Settings::DEFAULT;
    let r = b::alpha_ox_u(&s, m(l1, 0.03 * l1), m(l2, 0.05 * l2)).unwrap();
    let n = 40_000;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let a = b::alpha_ox_with(
            &s,
            l1 * (1.0 + 0.03 * rng.normal()),
            l2 * (1.0 + 0.05 * rng.normal()),
        )
        .unwrap();
        sum += a;
        sum2 += a * a;
    }
    let mean = sum / f64::from(n);
    let sd = (sum2 / f64::from(n) - mean * mean).sqrt();
    assert!(rel(sd, r.std_dev) < 0.03, "{sd} {}", r.std_dev);
    // the power law with a 4 % luminosity
    let set = PowerLawCorrection::NETZER19_5100;
    let l = 1.0e44;
    let r = b::bolometric_luminosity_power_law_erg_s_u(&set, m(l, 0.04 * l)).unwrap();
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let v = b::bolometric_luminosity_power_law_erg_s(&set, l * (1.0 + 0.04 * rng.normal()))
            .unwrap();
        sum += v;
        sum2 += v * v;
    }
    let mean = sum / f64::from(n);
    let sd = (sum2 / f64::from(n) - mean * mean).sqrt();
    assert!(rel(sd, r.std_dev) < 0.03, "{sd} {}", r.std_dev);
}

#[test]
fn continuum_and_log_linear_identities() {
    use b::ContinuumBand::{Angstrom1350, Angstrom3000, Angstrom5100};
    for (band, f) in [
        (Angstrom5100, 9.26),
        (Angstrom3000, 5.15),
        (Angstrom1350, 3.81),
    ] {
        let a = b::bolometric_luminosity_continuum_erg_s(band, 3.0e44).unwrap();
        let c = b::bolometric_luminosity_continuum_erg_s(band, 6.0e44).unwrap();
        assert!(rel(c, 2.0 * a) < 1e-14);
        assert!(rel(a, f * 3.0e44) < 1e-14);
    }
    // defaults of the new fields
    let s = Settings::DEFAULT;
    assert_eq!(s.constant_correction.key, "duras20_ko_lbol");
    assert_eq!(s.lx_luv.key, "lusso16_odr_g19");
    assert_eq!(s.alpha_ox_luv.key, "just07_alphaox_luv");
    // f minus h is the X-ray excess: an object on the relations has an excess near 0 only when consistent
    let x = 30.5;
    let y = b::log_luminosity_2_kev_erg_s_hz(x).unwrap();
    let ax = b::alpha_ox(10f64.powf(x), 10f64.powf(y)).unwrap();
    assert!(ax < 0.0);
    let excess = ax - b::alpha_ox_expected(x).unwrap();
    assert!(excess.abs() < 0.2);
    // exact references of zero: the value is intercept + slope x
    assert!(rel(y, 6.246 + 0.667 * x) < 1e-14);
    assert_eq!(LogLinearRelation::JUST07_ALPHAOX_LUV.scatter, 0.0);
    assert_eq!(
        named_set_value("just07_alphaox_luv", "scatter")
            .unwrap()
            .value(),
        0.0
    );
}

#[test]
fn constants_do_not_change_continuum_or_log_linear_forms() {
    let base = Settings::DEFAULT;
    let mut h = base;
    h.set("constants.planck_constant", Measured::exact(7.0e-34))
        .unwrap();
    h.set("constants.solar_luminosity", Measured::exact(3.0e26))
        .unwrap();
    assert_eq!(
        b::bolometric_luminosity_continuum_erg_s_with(&h, b::ContinuumBand::Angstrom5100, 1.0e44)
            .unwrap(),
        b::bolometric_luminosity_continuum_erg_s(b::ContinuumBand::Angstrom5100, 1.0e44).unwrap()
    );
    assert_eq!(
        b::log_luminosity_2_kev_erg_s_hz_with(&h, 30.0).unwrap(),
        b::log_luminosity_2_kev_erg_s_hz(30.0).unwrap()
    );
    assert_eq!(
        b::alpha_ox_expected_with(&h, 30.0).unwrap(),
        b::alpha_ox_expected(30.0).unwrap()
    );
}

#[test]
fn set_named_refuses_sets_of_the_wrong_kind_for_the_new_fields() {
    let mut s = Settings::DEFAULT;
    assert_eq!(
        s.set_named("lx_luv", "just07_alphaox_luv")
            .unwrap_err()
            .kind,
        ConfigErrorKind::UnknownSet
    );
    assert_eq!(
        s.set_named("alpha_ox_luv", "lusso16_odr_g19")
            .unwrap_err()
            .kind,
        ConfigErrorKind::UnknownSet
    );
    assert_eq!(
        s.set_named("continuum_corrections", "heckman04_oiii")
            .unwrap_err()
            .kind,
        ConfigErrorKind::UnknownSet
    );
    assert!(s.set_named("constant_correction", "heckman04_oiii").is_ok());
    assert_eq!(
        s.set_named("constant_correction", "netzer19_5100")
            .unwrap_err()
            .kind,
        ConfigErrorKind::UnknownSet
    );
    assert!(s.set_named("lx_luv", "lusso16_odr_g16").is_ok());
}

#[test]
fn invalid_inputs_of_the_new_functions_give_errors() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            b::bolometric_luminosity_continuum_erg_s(b::ContinuumBand::Angstrom3000, bad),
            Err(Error::OutOfRange {
                argument: "luminosity_erg_s"
            })
        ));
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(b::log_luminosity_2_kev_erg_s_hz(bad).is_err());
        assert!(b::alpha_ox_expected(bad).is_err());
    }
    assert!(b::log_luminosity_2_kev_erg_s_hz(-3.0).is_ok());
    assert!(
        b::log_luminosity_2_kev_erg_s_hz_u(&Settings::DEFAULT, Measured::new(30.0, 0.1).unwrap())
            .is_ok()
    );
    let bad_sd = b::alpha_ox_expected_propagate(&Settings::DEFAULT, &[30.0], &[-1.0], None);
    assert!(matches!(bad_sd, Err(UncertainError::BadStdDev { .. })));
}

#[test]
fn log_linear_budget_and_monte_carlo() {
    let s = Settings::DEFAULT;
    let bud = b::log_luminosity_2_kev_erg_s_hz_budget(&s, m(30.0, 0.1)).unwrap();
    assert_eq!(bud.scatter, 0.24);
    let p = b::log_luminosity_2_kev_erg_s_hz_propagate(&s, &[30.0], &[0.1], None).unwrap();
    // independent coefficients: sd^2 = (m sx)^2 + sq^2 + (x sm)^2
    let want = ((0.667 * 0.1f64).powi(2) + 0.378f64.powi(2) + (30.0 * 0.013f64).powi(2)).sqrt();
    assert!(rel(p.output.std_dev, want) < 1e-12);
    // Monte Carlo with a fixed seed (xorshift, Box-Muller)
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (draw_as_f64(state >> 11) + 0.5) / draw_as_f64(1_u64 << 53)
    };
    let n = 40_000;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let (u1, u2) = (next(), next());
        let r = (-2.0 * u1.ln()).sqrt();
        let (z0, z1) = (
            r * (2.0 * core::f64::consts::PI * u2).cos(),
            r * (2.0 * core::f64::consts::PI * u2).sin(),
        );
        let (u3, u4) = (next(), next());
        let r2 = (-2.0 * u3.ln()).sqrt();
        let z2 = r2 * (2.0 * core::f64::consts::PI * u4).cos();
        let y = (6.246 + 0.378 * z0) + (0.667 + 0.013 * z1) * (30.0 + 0.1 * z2);
        sum += y;
        sum2 += y * y;
    }
    let mean = sum / f64::from(n);
    let sd = (sum2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        rel(sd, p.output.std_dev) < 0.03,
        "{sd} {}",
        p.output.std_dev
    );
}

fn reference_bolometric_luminosity_constant_erg_s(key: &str, args: &[f64]) -> (f64, Vec<f64>, f64) {
    let set = ConstantCorrection::by_key(key).unwrap();
    let v = b::bolometric_luminosity_constant_erg_s(&set, args[0]).unwrap();
    let p =
        b::bolometric_luminosity_constant_erg_s_propagate(&set, &[args[0]], &[0.0], None).unwrap();
    (v, p.gradient.to_vec(), p.output.std_dev)
}

fn reference_bolometric_luminosity_power_law_erg_s(
    key: &str,
    args: &[f64],
) -> (f64, Vec<f64>, f64) {
    let set = PowerLawCorrection::by_key(key).unwrap();
    let v = b::bolometric_luminosity_power_law_erg_s(&set, args[0]).unwrap();
    let p =
        b::bolometric_luminosity_power_law_erg_s_propagate(&set, &[args[0]], &[0.0], None).unwrap();
    (v, p.gradient.to_vec(), p.output.std_dev)
}

fn reference_xray_bolometric_correction(args: &[f64], s: &Settings) -> (f64, Vec<f64>, f64) {
    let v = b::xray_bolometric_correction_with(s, args[0]).unwrap();
    let p = b::xray_bolometric_correction_propagate(s, &[args[0]], &[0.0], None).unwrap();
    (v, p.gradient.to_vec(), p.output.std_dev)
}

fn reference_bolometric_luminosity_xray_erg_s(args: &[f64], s: &Settings) -> (f64, Vec<f64>, f64) {
    let v = b::bolometric_luminosity_xray_erg_s_with(s, args[0]).unwrap();
    let p = b::bolometric_luminosity_xray_erg_s_propagate(s, &[args[0]], &[0.0], None).unwrap();
    (v, p.gradient.to_vec(), p.output.std_dev)
}

fn reference_bolometric_luminosity_continuum_erg_s(
    key: &str,
    args: &[f64],
    s: &Settings,
) -> (f64, Vec<f64>, f64) {
    let band = match key.rsplit('_').next().unwrap() {
        "5100" => b::ContinuumBand::Angstrom5100,
        "3000" => b::ContinuumBand::Angstrom3000,
        _ => b::ContinuumBand::Angstrom1350,
    };
    let v = b::bolometric_luminosity_continuum_erg_s_with(s, band, args[0]).unwrap();
    let p = b::bolometric_luminosity_continuum_erg_s_propagate(s, band, &[args[0]], &[0.0], None)
        .unwrap();
    (v, p.gradient.to_vec(), p.output.std_dev)
}

fn reference_log_luminosity_2_kev_erg_s_hz(args: &[f64], s: &Settings) -> (f64, Vec<f64>, f64) {
    let v = b::log_luminosity_2_kev_erg_s_hz_with(s, args[0]).unwrap();
    let p = b::log_luminosity_2_kev_erg_s_hz_propagate(s, &[args[0]], &[0.0], None).unwrap();
    (v, p.gradient.to_vec(), p.output.std_dev)
}

fn reference_alpha_ox_expected(args: &[f64], s: &Settings) -> (f64, Vec<f64>, f64) {
    let v = b::alpha_ox_expected_with(s, args[0]).unwrap();
    let p = b::alpha_ox_expected_propagate(s, &[args[0]], &[0.0], None).unwrap();
    (v, p.gradient.to_vec(), p.output.std_dev)
}

fn reference_alpha_ox(args: &[f64], s: &Settings) -> (f64, Vec<f64>, f64) {
    let v = b::alpha_ox_with(s, args[0], args[1]).unwrap();
    let p = b::alpha_ox_propagate(s, &[args[0], args[1]], &[0.0, 0.0], None).unwrap();
    (v, p.gradient.to_vec(), p.output.std_dev)
}
