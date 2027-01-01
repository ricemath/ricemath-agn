//! Tests of the module `diagnostics`: reference values from `tools/oracle/diagnostics.py` (mpmath, 50 digits),
//! identities, limits, named sets and a Monte Carlo check with a fixed seed.

#[path = "support/numeric.rs"]
mod numeric;
use numeric::draw_as_f64;

use ricemath_agn::diagnostics::{self as dg, Demarcation, EmissionLineClass as C};
use ricemath_agn::settings::{
    DemarcationHyperbola, DemarcationLine, DensityDoublet, DoubletDensity, OiiiTemperature,
};
use ricemath_agn::{ConfigErrorKind, Error, Measured, Settings, UncertainError, WarningKind};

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

/// A measured number with 1 per cent standard deviation (the assumption of the oracle).
fn pc(m0: Measured<f64>) -> Measured<f64> {
    m(m0.value(), m0.value().abs() / 100.0)
}

fn nums(t: &str) -> Vec<f64> {
    t.split(';').map(|v| v.parse().unwrap()).collect()
}

fn curve(key: &str) -> Demarcation {
    if let Some(h) = DemarcationHyperbola::by_key(key) {
        Demarcation::Hyperbola(DemarcationHyperbola {
            a: pc(h.a),
            b: pc(h.b),
            c: pc(h.c),
            ..h
        })
    } else {
        let l = DemarcationLine::by_key(key).unwrap();
        Demarcation::Line(DemarcationLine {
            slope: pc(l.slope),
            intercept: pc(l.intercept),
            ..l
        })
    }
}

#[test]
fn reference_values_gradients_and_set_deviations() {
    let text = include_str!("data/diagnostics.tsv");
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
        let (got, got_grad, got_sd): (f64, Vec<f64>, f64) = match name {
            "demarcation_log_ratio" => {
                let c = curve(key);
                let p = dg::demarcation_log_ratio_propagate(&c, &[a[0]], &[0.0], None).unwrap();
                let plain = dg::demarcation_log_ratio(&c, a[0]).unwrap();
                assert_eq!(plain, p.output.value);
                (plain, p.gradient.to_vec(), p.output.std_dev)
            }
            "demarcation_excess_dex" => {
                let c = curve(key);
                let p = dg::demarcation_excess_dex_propagate(&c, &[a[0], a[1]], &[0.0; 2], None)
                    .unwrap();
                let plain = dg::demarcation_excess_dex(&c, a[0], a[1]).unwrap();
                (plain, p.gradient.to_vec(), p.output.std_dev)
            }
            "electron_density_cm3" => {
                let mut s = Settings::DEFAULT;
                let d = if key == "sanders16_sii" {
                    let b = s.density_sii;
                    s.density_sii = DoubletDensity {
                        a: pc(b.a),
                        b: pc(b.b),
                        c: pc(b.c),
                        ..b
                    };
                    DensityDoublet::Sii
                } else {
                    let b = s.density_oii;
                    s.density_oii = DoubletDensity {
                        a: pc(b.a),
                        b: pc(b.b),
                        c: pc(b.c),
                        ..b
                    };
                    DensityDoublet::Oii
                };
                let p = dg::electron_density_cm3_propagate(&s, d, &[a[0]], &[0.0], None).unwrap();
                let plain = dg::electron_density_cm3_with(&s, d, a[0]).unwrap();
                (plain, p.gradient.to_vec(), p.output.std_dev)
            }
            "electron_temperature_oiii_k" => {
                let mut s = Settings::DEFAULT;
                let b = s.temperature_oiii;
                s.temperature_oiii = OiiiTemperature {
                    a: pc(b.a),
                    b: pc(b.b),
                    c: pc(b.c),
                    d: pc(b.d),
                    e: pc(b.e),
                    ..b
                };
                let p =
                    dg::electron_temperature_oiii_k_propagate(&s, &[a[0]], &[0.0], None).unwrap();
                let plain = dg::electron_temperature_oiii_k_with(&s, a[0]).unwrap();
                (plain, p.gradient.to_vec(), p.output.std_dev)
            }
            other => panic!("unknown function {other}"),
        };
        assert!(
            rel(got, value) < 1e-12,
            "{name} {key} {a:?}: {got} vs {value}"
        );
        for (g, w) in got_grad.iter().zip(&grad) {
            assert!(rel(*g, *w) < 1e-9, "{name} {key} gradient {g} vs {w}");
        }
        assert!(rel(got_sd, sd) < 1e-9, "{name} {key} sd {got_sd} vs {sd}");
        n += 1;
    }
    assert_eq!(n, 66);
}

#[test]
fn the_excess_of_a_point_on_a_curve_is_zero_and_its_derivative_is_one() {
    for key in [
        "k01_maxsb_nii",
        "ka03_sf_nii",
        "schawinski07_nii",
        "ke06_seyfert_liner_oi",
    ] {
        let c = curve(key);
        let x = -0.7;
        let y = dg::demarcation_log_ratio(&c, x).unwrap();
        let e = dg::demarcation_excess_dex(&c, x, y).unwrap();
        assert!(e.abs() < 1e-15, "{key}");
        let p = dg::demarcation_excess_dex_propagate(&c, &[x, y], &[0.0; 2], None).unwrap();
        assert_eq!(p.gradient[1], 1.0);
    }
}

#[test]
fn the_pole_is_an_error_and_a_near_pole_warns() {
    let c = Demarcation::Hyperbola(DemarcationHyperbola::K01_MAXSB_NII);
    assert_eq!(
        dg::demarcation_log_ratio(&c, 0.47),
        Err(Error::OutOfRange { argument: "log_x" })
    );
    assert!(dg::demarcation_log_ratio(&c, 0.5).is_err());
    assert!(dg::demarcation_excess_dex(&c, 0.47, 0.0).is_err());
    assert!(dg::demarcation_log_ratio(&c, f64::NAN).is_err());
    assert!(dg::demarcation_excess_dex(&c, 0.0, f64::INFINITY).is_err());
    let w = dg::demarcation_excess_dex_u(&c, m(0.4, 0.05), m(0.0, 0.0))
        .unwrap()
        .warning
        .unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    let far = dg::demarcation_excess_dex_u(&c, m(0.0, 0.05), m(0.0, 0.0)).unwrap();
    assert!(far.warning.is_none());
    assert!(dg::demarcation_log_ratio_u(&c, m(0.0, 0.0)).is_ok());
    // a bad standard deviation
    assert!(matches!(
        dg::demarcation_log_ratio_propagate(&c, &[0.0], &[-1.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
}

#[test]
fn nii_class_follows_the_order_of_the_tests() {
    // At a low x the ka03 curve is above the k01 curve: a point between them is star-forming.
    let x = -2.0;
    let ka = dg::demarcation_log_ratio(
        &Demarcation::Hyperbola(DemarcationHyperbola::KA03_SF_NII),
        x,
    )
    .unwrap();
    let k01 = dg::demarcation_log_ratio(
        &Demarcation::Hyperbola(DemarcationHyperbola::K01_MAXSB_NII),
        x,
    )
    .unwrap();
    assert!(ka > k01);
    assert_eq!(
        dg::nii_class(x, f64::midpoint(ka, k01)).unwrap(),
        C::StarForming
    );
    // Composite: between the curves at a higher x.
    assert_eq!(dg::nii_class(-0.3, 0.0).unwrap(), C::Composite);
    // On the right of both poles: Seyfert above the line, Liner below.
    assert_eq!(dg::nii_class(0.6, 2.0).unwrap(), C::Seyfert);
    assert_eq!(dg::nii_class(0.6, -1.0).unwrap(), C::Liner);
    // Exactly on a curve: "above".
    let y = dg::demarcation_log_ratio(&Demarcation::Line(DemarcationLine::SCHAWINSKI07_NII), 0.6)
        .unwrap();
    assert_eq!(dg::nii_class(0.6, y).unwrap(), C::Seyfert);
    assert!(dg::nii_class(f64::NAN, 0.0).is_err());
    assert!(dg::nii_class(0.0, f64::INFINITY).is_err());
}

#[test]
fn sii_and_oi_classes_have_no_composite() {
    assert_eq!(dg::sii_class(-1.0, 0.0).unwrap(), C::StarForming);
    assert_eq!(dg::sii_class(0.5, 2.0).unwrap(), C::Seyfert);
    assert_eq!(dg::sii_class(0.5, 0.0).unwrap(), C::Liner);
    assert_eq!(dg::oi_class(-2.0, 0.0).unwrap(), C::StarForming);
    assert_eq!(dg::oi_class(0.0, 2.0).unwrap(), C::Seyfert);
    assert_eq!(dg::oi_class(0.0, 0.0).unwrap(), C::Liner);
    assert!(dg::sii_class(f64::NAN, 0.0).is_err());
    assert!(dg::oi_class(0.0, f64::NAN).is_err());
}

#[test]
fn combined_class_agrees_with_the_single_diagrams() {
    assert_eq!(
        dg::combined_class(-1.0, -1.0, -2.0, 0.0).unwrap(),
        C::StarForming
    );
    assert_eq!(
        dg::combined_class(-0.3, -0.5, -1.5, 0.0).unwrap(),
        C::Composite
    );
    assert_eq!(dg::combined_class(0.5, 0.0, 0.0, 1.5).unwrap(), C::Seyfert);
    assert_eq!(
        dg::combined_class(0.5, 0.5, 0.0, 1.5).unwrap(),
        C::Ambiguous
    );
    let mut seyfert = 0;
    let mut liner = 0;
    let steps = [-2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0];
    for &xn in &steps {
        for &xs in &steps {
            for &xo in &steps {
                for yi in -10..=25 {
                    let y = f64::from(yi) * 0.1;
                    let c = dg::combined_class(xn, xs, xo, y).unwrap();
                    if c == C::Seyfert {
                        seyfert += 1;
                        assert_eq!(dg::sii_class(xs, y).unwrap(), C::Seyfert);
                        assert_eq!(dg::oi_class(xo, y).unwrap(), C::Seyfert);
                    }
                    if c == C::Liner {
                        liner += 1;
                        assert_eq!(dg::sii_class(xs, y).unwrap(), C::Liner);
                        assert_eq!(dg::oi_class(xo, y).unwrap(), C::Liner);
                    }
                }
            }
        }
    }
    assert!(seyfert > 0 && liner > 0);
    assert!(dg::combined_class(0.0, f64::NAN, 0.0, 0.0).is_err());
}

#[test]
fn a_changed_coefficient_changes_only_the_functions_that_use_it() {
    let mut s = Settings::DEFAULT;
    s.sii_seyfert_liner = DemarcationLine {
        intercept: Measured::exact(5.0),
        ..s.sii_seyfert_liner
    };
    // The point is a Seyfert on the default [S II] line and a Liner on the changed one.
    assert_eq!(dg::sii_class(0.5, 2.0).unwrap(), C::Seyfert);
    assert_eq!(dg::sii_class_with(&s, 0.5, 2.0).unwrap(), C::Liner);
    // The [N II] and [O I] classes do not change.
    assert_eq!(dg::nii_class_with(&s, 0.6, 2.0), dg::nii_class(0.6, 2.0));
    assert_eq!(dg::oi_class_with(&s, 0.0, 2.0), dg::oi_class(0.0, 2.0));
    // The density and temperature do not change.
    assert_eq!(
        dg::electron_density_cm3_with(&s, DensityDoublet::Sii, 1.0),
        dg::electron_density_cm3(DensityDoublet::Sii, 1.0)
    );
    assert_eq!(
        dg::electron_temperature_oiii_k_with(&s, 100.0),
        dg::electron_temperature_oiii_k(100.0)
    );
    // A bad set gives an error.
    s.sii_seyfert_liner.slope = Measured::exact(f64::NAN);
    assert!(dg::sii_class_with(&s, 0.5, 2.0).is_err());
}

#[test]
fn the_density_inverts_the_ratio_form_and_falls_with_the_ratio() {
    for (d, set) in [
        (DensityDoublet::Sii, DoubletDensity::SANDERS16_SII),
        (DensityDoublet::Oii, DoubletDensity::SANDERS16_OII),
    ] {
        let (a, b, c) = (set.a.value(), set.b.value(), set.c.value());
        for n in [1.0, 30.0, 100.0, 1000.0, 1.0e4] {
            let ratio = a * (b + n) / (c + n);
            if ratio > set.ratio_min.value() && ratio < set.ratio_max.value() {
                let back = dg::electron_density_cm3(d, ratio).unwrap();
                assert!(rel(back, n) < 1e-9, "{n}: {back}");
            }
        }
        let mut last = f64::INFINITY;
        let (lo, hi) = (set.ratio_min.value(), set.ratio_max.value());
        for i in 1..50 {
            let r = lo + (hi - lo) * f64::from(i) / 50.0;
            let n = dg::electron_density_cm3(d, r).unwrap();
            assert!(n < last);
            last = n;
        }
        assert!(dg::electron_density_cm3(d, lo).is_err());
        assert!(dg::electron_density_cm3(d, hi).is_err());
        assert!(dg::electron_density_cm3(d, lo - 0.01).is_err());
        assert!(dg::electron_density_cm3(d, hi + 0.01).is_err());
        assert!(dg::electron_density_cm3(d, f64::NAN).is_err());
    }
}

#[test]
fn the_density_deviation_grows_near_ratio_min_and_warns() {
    let s = Settings::DEFAULT;
    let lo = s.density_sii.ratio_min.value();
    let hi = s.density_sii.ratio_max.value();
    let mut last = 0.0;
    for t in [0.9, 0.5, 0.2, 0.05, 0.01] {
        let r = lo + (hi - lo) * t;
        let u = dg::electron_density_cm3_u(&s, DensityDoublet::Sii, m(r, 1.0e-4)).unwrap();
        assert!(u.std_dev > last);
        last = u.std_dev;
    }
    let near = dg::electron_density_cm3_u(&s, DensityDoublet::Sii, m(lo + 1.0e-4, 1.0e-3)).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
    assert!(
        dg::electron_density_cm3_propagate(&s, DensityDoublet::Sii, &[1.0], &[-1.0], None).is_err()
    );
}

#[test]
fn the_temperature_limits_and_warnings() {
    assert!(dg::electron_temperature_oiii_k(100.0).unwrap() > 5000.0);
    let pole = 10f64.powf(0.848);
    assert_eq!(
        dg::electron_temperature_oiii_k(pole),
        Err(Error::OutOfRange { argument: "ratio" })
    );
    assert!(dg::electron_temperature_oiii_k(1.0).is_err());
    assert!(dg::electron_temperature_oiii_k(0.0).is_err());
    assert!(dg::electron_temperature_oiii_k(-3.0).is_err());
    assert!(dg::electron_temperature_oiii_k(f64::NAN).is_err());
    // The form rises again at a large ratio: an error there.
    assert!(dg::electron_temperature_oiii_k(1.0e6).is_err());
    // A larger ratio gives a lower temperature.
    let mut last = f64::INFINITY;
    for ratio in [8.0, 12.0, 20.0, 50.0, 100.0, 300.0, 1000.0] {
        let t = dg::electron_temperature_oiii_k(ratio).unwrap();
        assert!(t < last);
        last = t;
    }
    let s = Settings::DEFAULT;
    let hot = dg::electron_temperature_oiii_k_u(&s, m(10.0, 0.0)).unwrap();
    assert!(hot.value > 24000.0);
    assert_eq!(hot.warning.unwrap().kind, WarningKind::OutsideCalibration);
    let ok = dg::electron_temperature_oiii_k_u(&s, m(100.0, 1.0)).unwrap();
    assert!(ok.warning.is_none());
}

#[test]
fn the_settings_fields_accept_only_their_sets() {
    let mut s = Settings::DEFAULT;
    assert_eq!(s.nii_star_forming_limit.key, "ka03_sf_nii");
    assert_eq!(s.oi_seyfert_liner.key, "ke06_seyfert_liner_oi");
    s.set_named("sii_seyfert_liner", "ke06_seyfert_liner_sii")
        .unwrap();
    s.set_named("nii_maximum_starburst", "ka03_sf_nii").unwrap();
    assert_eq!(s.nii_maximum_starburst.key, "ka03_sf_nii");
    for (field, set) in [
        ("sii_maximum_starburst", "k01_maxsb_oi"),
        ("oi_maximum_starburst", "k01_maxsb_nii"),
        ("nii_seyfert_liner", "ke06_seyfert_liner_sii"),
        ("sii_seyfert_liner", "ke06_seyfert_liner_oi"),
        ("density_sii", "sanders16_oii"),
        ("density_oii", "sanders16_sii"),
        ("temperature_oiii", "sanders16_sii"),
        ("nii_star_forming_limit", "schawinski07_nii"),
    ] {
        let e = s.set_named(field, set).unwrap_err();
        assert_eq!(e.kind, ConfigErrorKind::UnknownSet, "{field} {set}");
    }
    s.set_named("density_oii", "sanders16_oii").unwrap();
    assert!(Settings::DEFAULT.validate().is_ok());
}

/// A small generator with a fixed seed (a 64-bit LCG) and a Box-Muller normal draw.
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (draw_as_f64(self.0 >> 11) + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (u1, u2) = (self.uniform(), self.uniform());
        (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
    }
}

#[test]
fn monte_carlo_agrees_with_the_propagated_deviations() {
    let mut rng = Rng(20_261_224);
    let s = Settings::DEFAULT;
    // density from a ratio of 1.0 +/- 0.02
    let (mean, sd) = (1.0, 0.02);
    let u = dg::electron_density_cm3_u(&s, DensityDoublet::Sii, m(mean, sd)).unwrap();
    let draws: Vec<f64> = (0..20_000)
        .map(|_| dg::electron_density_cm3(DensityDoublet::Sii, mean + sd * rng.normal()).unwrap())
        .collect();
    let mu = draws.iter().sum::<f64>() / f64::from(u32::try_from(draws.len()).unwrap());
    let var = draws.iter().map(|d| (d - mu) * (d - mu)).sum::<f64>()
        / f64::from(u32::try_from(draws.len()).unwrap());
    assert!(
        rel(var.sqrt(), u.std_dev) < 0.05,
        "{} {}",
        var.sqrt(),
        u.std_dev
    );
    // temperature from a ratio of 100 +/- 3
    let u = dg::electron_temperature_oiii_k_u(&s, m(100.0, 3.0)).unwrap();
    let draws: Vec<f64> = (0..20_000)
        .map(|_| dg::electron_temperature_oiii_k(100.0 + 3.0 * rng.normal()).unwrap())
        .collect();
    let mu = draws.iter().sum::<f64>() / f64::from(u32::try_from(draws.len()).unwrap());
    let var = draws.iter().map(|d| (d - mu) * (d - mu)).sum::<f64>()
        / f64::from(u32::try_from(draws.len()).unwrap());
    assert!(
        rel(var.sqrt(), u.std_dev) < 0.05,
        "{} {}",
        var.sqrt(),
        u.std_dev
    );
    // excess of a point from a hyperbola: x = -1 +/- 0.05, y = 0.5 +/- 0.05
    let c = Demarcation::Hyperbola(DemarcationHyperbola::KA03_SF_NII);
    let u = dg::demarcation_excess_dex_u(&c, m(-1.0, 0.05), m(0.5, 0.05)).unwrap();
    let draws: Vec<f64> = (0..20_000)
        .map(|_| {
            dg::demarcation_excess_dex(&c, -1.0 + 0.05 * rng.normal(), 0.5 + 0.05 * rng.normal())
                .unwrap()
        })
        .collect();
    let mu = draws.iter().sum::<f64>() / f64::from(u32::try_from(draws.len()).unwrap());
    let var = draws.iter().map(|d| (d - mu) * (d - mu)).sum::<f64>()
        / f64::from(u32::try_from(draws.len()).unwrap());
    assert!(
        rel(var.sqrt(), u.std_dev) < 0.05,
        "{} {}",
        var.sqrt(),
        u.std_dev
    );
}

#[test]
fn discrete_classes_document_why_they_have_no_uncertainty_form() {
    // Given discrete classifiers, when their number forms are listed, then the reason is their class result.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/number-forms/diagnostics.tsv");
    if !path.exists() {
        return;
    }
    let text = std::fs::read_to_string(path).unwrap();
    let mut count = 0;
    for line in text.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        if cells[0].contains("_class") {
            assert_eq!(cells[3], "-", "{}", cells[0]);
            assert_eq!(
                cells[8], "uncertain: the result is a discrete class",
                "{}",
                cells[0]
            );
            count += 1;
        }
    }
    assert_eq!(count, 8);
}
