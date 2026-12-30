//! Tests of the module `outflow`: reference values from `tools/oracle/outflow.py` (mpmath, 50 digits),
//! identities, limits, named sets and a Monte Carlo check with a fixed seed.
#![expect(
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    clippy::too_many_lines,
    reason = "numeric code: the form of the formula"
)]

use ricemath_agn::outflow::{
    self as of, GaussianComponent as G, GaussianComponentU as GU, LineVelocities,
};
use ricemath_agn::settings::{GasMassLine as L, LineGasMass};
use ricemath_agn::{ConfigErrorKind, Error, Measured, Settings, UncertainError, WarningKind};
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
    if t.is_empty() {
        Vec::new()
    } else {
        t.split(';').map(|v| v.parse().unwrap()).collect()
    }
}

type Row = (String, Vec<f64>, Vec<f64>, Vec<f64>);

fn rows(kind: &str) -> Vec<Row> {
    fs::read_to_string("tests/data/outflow.tsv")
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == kind)
        .map(|f| {
            (
                f[1].to_string(),
                nums(f[2]),
                nums(f[3]),
                nums(f.get(4).copied().unwrap_or("")),
            )
        })
        .collect()
}

fn set_settings(key: &str, set: &str) -> Settings {
    let mut s = Settings::DEFAULT;
    s.set_named(key, set).unwrap();
    s
}

fn arr<const N: usize>(v: &[f64]) -> [f64; N] {
    let mut a = [0.0; N];
    a.copy_from_slice(&v[..N]);
    a
}

fn check_grad<const N: usize>(
    f: impl Fn(&[f64; N], &[f64; N]) -> ricemath_agn::Propagated<f64, N>,
    args: &[f64],
    value: f64,
    grad: &[f64],
) {
    let a: [f64; N] = arr(args);
    let p = f(&a, &[0.0; N]);
    assert!(
        rel(p.output.value, value) < 1e-12,
        "{} vs {value}",
        p.output.value
    );
    for j in 0..N {
        assert!(
            rel(p.gradient[j], grad[j]) < 1e-9,
            "grad {j}: {} vs {}",
            p.gradient[j],
            grad[j]
        );
    }
}

#[test]
fn scalar_functions_agree_with_the_oracle() {
    for (name, args, values, grad) in rows("scalar") {
        let (base, key) = name
            .split_once(':')
            .map_or((name.as_str(), ""), |(a, b)| (a, b));
        let v = values[0];
        match base {
            "mass_balmer" => {
                let (line, field) = if key.ends_with("halpha") {
                    (L::Halpha, "gas_mass_halpha")
                } else {
                    (L::Hbeta, "gas_mass_hbeta")
                };
                let s = set_settings(field, key);
                assert!(
                    rel(
                        of::ionised_gas_mass_balmer_msun_with(&s, line, args[0], args[1]).unwrap(),
                        v
                    ) < 1e-12
                );
                check_grad::<2>(
                    |a, u| {
                        of::ionised_gas_mass_balmer_msun_propagate(&s, line, a, u, None).unwrap()
                    },
                    &args,
                    v,
                    &grad,
                );
            }
            "mass_oiii" => {
                let s = set_settings("gas_mass_oiii", key);
                assert!(
                    rel(
                        of::ionised_gas_mass_oiii_msun_with(&s, args[0], args[1], args[2]).unwrap(),
                        v
                    ) < 1e-12
                );
                check_grad::<3>(
                    |a, u| of::ionised_gas_mass_oiii_msun_propagate(&s, a, u, None).unwrap(),
                    &args,
                    v,
                    &grad,
                );
            }
            "max_velocity" => {
                assert!(rel(of::outflow_max_velocity_km_s(args[0], args[1]).unwrap(), v) < 1e-12);
                check_grad::<2>(
                    |a, u| {
                        of::outflow_max_velocity_km_s_propagate(&Settings::DEFAULT, a, u, None)
                            .unwrap()
                    },
                    &args,
                    v,
                    &grad,
                );
            }
            "rate" => {
                let mut s = Settings::DEFAULT;
                s.set_fraction("outflow_geometry_factor", key.parse().unwrap(), 1)
                    .unwrap();
                assert!(
                    rel(
                        of::mass_outflow_rate_msun_yr_with(&s, args[0], args[1], args[2]).unwrap(),
                        v
                    ) < 1e-12
                );
                check_grad::<3>(
                    |a, u| of::mass_outflow_rate_msun_yr_propagate(&s, a, u, None).unwrap(),
                    &args,
                    v,
                    &grad,
                );
            }
            "kinetic_power" => {
                assert!(
                    rel(
                        of::outflow_kinetic_power_erg_s(args[0], args[1], args[2]).unwrap(),
                        v
                    ) < 1e-12
                );
                check_grad::<3>(
                    |a, u| {
                        of::outflow_kinetic_power_erg_s_propagate(&Settings::DEFAULT, a, u, None)
                            .unwrap()
                    },
                    &args,
                    v,
                    &grad,
                );
            }
            "momentum_rate" => {
                assert!(rel(of::outflow_momentum_rate_dyn(args[0], args[1]).unwrap(), v) < 1e-12);
                check_grad::<2>(
                    |a, u| {
                        of::outflow_momentum_rate_dyn_propagate(&Settings::DEFAULT, a, u, None)
                            .unwrap()
                    },
                    &args,
                    v,
                    &grad,
                );
            }
            other => panic!("unknown row {other}"),
        }
    }
}

fn vals(r: &LineVelocities) -> [f64; 5] {
    [r.v05_km_s, r.v10_km_s, r.v50_km_s, r.v90_km_s, r.v95_km_s]
}

fn std_of(r: &of::LineVelocitiesU, a: usize) -> f64 {
    [r.v05_km_s, r.v10_km_s, r.v50_km_s, r.v90_km_s, r.v95_km_s][a]
        .unwrap()
        .std_dev
}

#[test]
fn profile_agrees_with_the_oracle_and_its_derivatives() {
    let (_, args, values, grad) = rows("profile").remove(0);
    let n = args.len() / 2;
    let (vel, flux) = (&args[..n], &args[n..]);
    let r = of::profile_velocities(vel, flux).unwrap();
    for (got, want) in vals(&r).iter().zip(&values) {
        assert!(rel(*got, *want) < 1e-11, "{got} vs {want}");
    }
    // One standard deviation of 1 at one sample gives the absolute derivative of each percentile.
    for k in 0..n {
        let f: Vec<_> = flux
            .iter()
            .enumerate()
            .map(|(i, &x)| m(x, if i == k { 1.0 } else { 0.0 }))
            .collect();
        let u = of::profile_velocities_u(vel, &f).unwrap();
        assert_eq!(u.v50_km_s.unwrap().value, r.v50_km_s);
        for a in 0..5 {
            let want = grad[a * n + k].abs();
            assert!(
                (std_of(&u, a) - want).abs() <= 1e-9 * want.max(1e-3),
                "k{k} a{a}: {} vs {want}",
                std_of(&u, a)
            );
        }
    }
}

#[test]
fn gauss_sum_agrees_with_the_oracle_and_its_derivatives() {
    for (name, args, values, grad) in rows("gauss") {
        let c: Vec<G> = args
            .chunks(3)
            .map(|t| G {
                flux: t[0],
                velocity_km_s: t[1],
                sigma_km_s: t[2],
            })
            .collect();
        let r = of::gaussian_sum_velocities(&c).unwrap();
        for (got, want) in vals(&r).iter().zip(&values) {
            assert!(rel(*got, *want) < 1e-11, "{name}: {got} vs {want}");
        }
        if grad.is_empty() {
            continue;
        }
        for j in 0..args.len() {
            let cu: Vec<GU> = args
                .chunks(3)
                .enumerate()
                .map(|(i, t)| GU {
                    flux: m(t[0], if j == 3 * i { 1.0 } else { 0.0 }),
                    velocity_km_s: m(t[1], if j == 3 * i + 1 { 1.0 } else { 0.0 }),
                    sigma_km_s: m(t[2], if j == 3 * i + 2 { 1.0 } else { 0.0 }),
                })
                .collect();
            let u = of::gaussian_sum_velocities_u(&cu).unwrap();
            for a in 0..5 {
                let want = grad[a * args.len() + j].abs();
                assert!(
                    (std_of(&u, a) - want).abs() <= 1e-8 * want.max(1e-4),
                    "j{j} a{a}: {} vs {want}",
                    std_of(&u, a)
                );
            }
        }
    }
}

#[test]
fn probit_rows_give_the_widths_of_one_gaussian() {
    let z90 = rows("probit")[3].2[0];
    let r = of::gaussian_sum_velocities(&[G {
        flux: 3.0,
        velocity_km_s: 120.0,
        sigma_km_s: 40.0,
    }])
    .unwrap();
    assert!((r.v50_km_s - 120.0).abs() < 1e-9);
    assert!(r.asymmetry.abs() < 1e-12);
    assert!(rel(r.w80_km_s, 2.0 * z90 * 40.0) < 1e-12);
    let fwhm = 2.0 * (2.0 * 2.0_f64.ln()).sqrt() * 40.0;
    assert!(rel(r.w80_km_s / fwhm, z90 / (2.0 * 2.0_f64.ln()).sqrt()) < 1e-12);
    // Two equal components give the result of one.
    let c = G {
        flux: 1.0,
        velocity_km_s: -30.0,
        sigma_km_s: 25.0,
    };
    let one = of::gaussian_sum_velocities(&[c]).unwrap();
    let two = of::gaussian_sum_velocities(&[c, c]).unwrap();
    for (a, b) in vals(&one).iter().zip(vals(&two)) {
        assert!((a - b).abs() < 1e-9);
    }
}

fn sampled(n: usize, comps: &[G]) -> (Vec<f64>, Vec<f64>) {
    let (lo, hi) = (-1000.0, 1000.0);
    let v: Vec<f64> = (0..n)
        .map(|i| lo + (hi - lo) * i as f64 / (n - 1) as f64)
        .collect();
    let f = v
        .iter()
        .map(|&x| {
            comps
                .iter()
                .map(|c| {
                    c.flux / (c.sigma_km_s * (2.0 * core::f64::consts::PI).sqrt())
                        * (-0.5 * ((x - c.velocity_km_s) / c.sigma_km_s).powi(2)).exp()
                })
                .sum()
        })
        .collect();
    (v, f)
}

#[test]
fn samples_converge_to_the_gaussian_sum() {
    let c = [
        G {
            flux: 2.0,
            velocity_km_s: -150.0,
            sigma_km_s: 120.0,
        },
        G {
            flux: 1.0,
            velocity_km_s: 200.0,
            sigma_km_s: 90.0,
        },
    ];
    let exact = vals(&of::gaussian_sum_velocities(&c).unwrap());
    let err = |n: usize| {
        let (v, f) = sampled(n, &c);
        let r = vals(&of::profile_velocities(&v, &f).unwrap());
        r.iter()
            .zip(&exact)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max)
    };
    let (e1, e2) = (err(101), err(801));
    assert!(e2 < e1, "{e2} {e1}");
    assert!(e2 < 1e-2, "{e2}");
}

#[test]
fn mirror_shift_and_triangle() {
    let v = [-900.0, -500.0, -200.0, 0.0, 100.0, 300.0, 800.0];
    let f = [0.1, 0.8, 2.0, 3.0, 1.0, 0.5, 0.0];
    let r = of::profile_velocities(&v, &f).unwrap();
    let vm: Vec<f64> = v.iter().rev().map(|x| -x).collect();
    let fm: Vec<f64> = f.iter().rev().copied().collect();
    let q = of::profile_velocities(&vm, &fm).unwrap();
    assert!((q.v50_km_s + r.v50_km_s).abs() < 1e-9);
    assert!((q.offset_km_s + r.offset_km_s).abs() < 1e-9);
    assert!((q.asymmetry + r.asymmetry).abs() < 1e-12);
    assert!((q.w80_km_s - r.w80_km_s).abs() < 1e-9 && (q.w90_km_s - r.w90_km_s).abs() < 1e-9);
    let vs: Vec<f64> = v.iter().map(|x| x + 250.0).collect();
    let s = of::profile_velocities(&vs, &f).unwrap();
    assert!((s.w80_km_s - r.w80_km_s).abs() < 1e-9 && (s.w90_km_s - r.w90_km_s).abs() < 1e-9);
    assert!((s.v50_km_s - r.v50_km_s - 250.0).abs() < 1e-9);
    // A triangle: F(v) = v^2 / 2 up to the peak at 1 (total 1).
    let t = of::profile_velocities(&[0.0, 1.0, 2.0], &[0.0, 1.0, 0.0]).unwrap();
    assert!((t.v05_km_s - 0.1_f64.sqrt()).abs() < 1e-12);
    assert!((t.v10_km_s - 0.2_f64.sqrt()).abs() < 1e-12);
    assert!((t.v50_km_s - 1.0).abs() < 1e-12);
    assert!((t.v90_km_s - (2.0 - 0.2_f64.sqrt())).abs() < 1e-12);
    assert!((t.v95_km_s - (2.0 - 0.1_f64.sqrt())).abs() < 1e-12);
    assert!(t.asymmetry.abs() < 1e-12);
}

#[test]
fn invalid_profiles_and_components_are_errors() {
    let bad = |v: &[f64], f: &[f64]| of::profile_velocities(v, f).is_err();
    assert!(bad(&[0.0], &[1.0]));
    assert!(bad(&[0.0, 1.0], &[1.0]));
    assert!(bad(&[0.0, 0.0], &[1.0, 1.0]));
    assert!(bad(&[1.0, 0.0], &[1.0, 1.0]));
    assert!(bad(&[0.0, 1.0], &[1.0, -1.0]));
    assert!(bad(&[0.0, 1.0], &[0.0, 0.0]));
    assert!(bad(&[0.0, f64::NAN], &[1.0, 1.0]));
    let g = |f: f64, v: f64, s: f64| {
        of::gaussian_sum_velocities(&[G {
            flux: f,
            velocity_km_s: v,
            sigma_km_s: s,
        }])
        .is_err()
    };
    assert!(of::gaussian_sum_velocities(&[]).is_err());
    assert!(
        g(0.0, 0.0, 1.0) && g(1.0, 0.0, 0.0) && g(1.0, f64::INFINITY, 1.0) && g(-1.0, 0.0, 1.0)
    );
    // A zero flux at a percentile gives Unavailable in the _u form.
    let f = [m(0.0, 1.0), m(1.0, 1.0), m(0.0, 1.0)];
    let u = of::profile_velocities_u(&[0.0, 1.0, 2.0], &f).unwrap();
    assert!(u.v50_km_s.is_ok());
    // Two equal wings with a gap: the 50 per cent velocity lies where the flux is 0 (no finite derivative).
    let f = [
        m(1.0, 0.1),
        m(0.0, 0.1),
        m(0.0, 0.1),
        m(0.0, 0.1),
        m(1.0, 0.1),
    ];
    let u = of::profile_velocities_u(&[0.0, 1.0, 2.0, 3.0, 4.0], &f).unwrap();
    assert!(u.v05_km_s.is_ok());
    assert!(u.v50_km_s.is_err());
    assert!(u.asymmetry.is_err());
    assert!(matches!(
        of::profile_velocities_u(&[0.0, 1.0], &[m(1.0, 0.0)]),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn limits_of_each_argument() {
    let out = |e: Result<f64, Error>, a: &str| {
        assert_eq!(
            e,
            Err(Error::OutOfRange {
                argument: Box::leak(a.to_string().into_boxed_str())
            })
        );
    };
    out(
        of::outflow_max_velocity_km_s(f64::NAN, 1.0),
        "velocity_shift_km_s",
    );
    out(of::outflow_max_velocity_km_s(1.0, -1.0), "sigma_km_s");
    out(
        of::ionised_gas_mass_balmer_msun(L::Hbeta, 0.0, 1.0),
        "luminosity_erg_s",
    );
    out(
        of::ionised_gas_mass_balmer_msun(L::Hbeta, 1.0, 0.0),
        "density_cm3",
    );
    out(
        of::ionised_gas_mass_balmer_msun(L::Oiii5007, 1.0, 1.0),
        "line",
    );
    out(
        of::ionised_gas_mass_oiii_msun(0.0, 1.0, 0.0),
        "luminosity_erg_s",
    );
    out(
        of::ionised_gas_mass_oiii_msun(1.0, -1.0, 0.0),
        "density_cm3",
    );
    out(
        of::ionised_gas_mass_oiii_msun(1.0, 1.0, f64::INFINITY),
        "log_oxygen_to_solar",
    );
    out(of::mass_outflow_rate_msun_yr(-1.0, 1.0, 1.0), "mass_msun");
    out(
        of::mass_outflow_rate_msun_yr(1.0, -1.0, 1.0),
        "velocity_km_s",
    );
    out(of::mass_outflow_rate_msun_yr(1.0, 1.0, 0.0), "radius_kpc");
    out(
        of::outflow_kinetic_power_erg_s(-1.0, 1.0, 1.0),
        "mass_rate_msun_yr",
    );
    out(
        of::outflow_kinetic_power_erg_s(1.0, -1.0, 1.0),
        "velocity_km_s",
    );
    out(
        of::outflow_kinetic_power_erg_s(1.0, 1.0, -1.0),
        "sigma_km_s",
    );
    out(
        of::outflow_momentum_rate_dyn(-1.0, 1.0),
        "mass_rate_msun_yr",
    );
    out(of::outflow_momentum_rate_dyn(1.0, -1.0), "velocity_km_s");
}

#[test]
fn relations_between_the_functions() {
    let mut s1 = Settings::DEFAULT;
    s1.set_fraction("outflow_geometry_factor", 1, 1).unwrap();
    let r3 = of::mass_outflow_rate_msun_yr(1.0e9, 800.0, 3.0).unwrap();
    let r1 = of::mass_outflow_rate_msun_yr_with(&s1, 1.0e9, 800.0, 3.0).unwrap();
    assert!(rel(r3, 3.0 * r1) < 1e-14);
    // 1 Msun at 1 km/s and 1 kpc with factor 1: the inverse of the flow time in Julian years.
    let c = Settings::DEFAULT.constants;
    let flow_years = c.parsec.value() / c.julian_year.value(); // 1e3 pc / 1e3 m/s in seconds, over the year
    let r = of::mass_outflow_rate_msun_yr_with(&s1, 1.0, 1.0, 1.0).unwrap();
    assert!(rel(r, 1.0 / flow_years) < 1e-14);
    // Kinetic power at sigma 0 is the momentum rate times v / 2 (v in cm/s).
    let (md, v) = (250.0, 900.0);
    let p = of::outflow_kinetic_power_erg_s(md, v, 0.0).unwrap();
    let pm = of::outflow_momentum_rate_dyn(md, v).unwrap();
    assert!(rel(p, pm * v * 1.0e5 / 2.0) < 1e-12);
    // The condensation factor changes d and e and no others.
    let mut sc = Settings::DEFAULT;
    sc.set_fraction("density_condensation_factor", 1, 2)
        .unwrap();
    let d0 = of::ionised_gas_mass_balmer_msun(L::Halpha, 1.0e43, 100.0).unwrap();
    let d1 = of::ionised_gas_mass_balmer_msun_with(&sc, L::Halpha, 1.0e43, 100.0).unwrap();
    assert!(rel(d1, d0 / 2.0) < 1e-14);
    let e0 = of::ionised_gas_mass_oiii_msun(1.0e44, 500.0, 0.0).unwrap();
    assert!(
        rel(
            of::ionised_gas_mass_oiii_msun_with(&sc, 1.0e44, 500.0, 0.0).unwrap(),
            e0 / 2.0
        ) < 1e-14
    );
    assert_eq!(
        of::mass_outflow_rate_msun_yr_with(&sc, 1.0e9, 800.0, 3.0).unwrap(),
        r3
    );
    assert_eq!(
        of::outflow_kinetic_power_erg_s_with(&sc, md, v, 10.0).unwrap(),
        of::outflow_kinetic_power_erg_s(md, v, 10.0).unwrap()
    );
    assert_eq!(
        of::outflow_max_velocity_km_s_with(&sc, 1.0, 2.0).unwrap(),
        5.0
    );
    // Solar oxygen: one dex above lowers the mass by 10.
    assert!(
        rel(
            of::ionised_gas_mass_oiii_msun(1.0e44, 500.0, 1.0).unwrap(),
            e0 / 10.0
        ) < 1e-14
    );
}

#[test]
fn settings_and_sets() {
    let mut s = Settings::DEFAULT;
    assert_eq!(
        s.set_named("gas_mass_halpha", "carniani15_mass_hbeta")
            .unwrap_err()
            .kind,
        ConfigErrorKind::UnknownSet
    );
    assert_eq!(
        s.set_named("gas_mass_oiii", "nesvadba17_mass_halpha")
            .unwrap_err()
            .kind,
        ConfigErrorKind::UnknownSet
    );
    assert!(s.set_named("gas_mass_hbeta", "fiore17_mass_hbeta").is_ok());
    assert_eq!(s.gas_mass_hbeta, LineGasMass::FIORE17_MASS_HBETA);
    assert!(
        s.set("density_condensation_factor", Measured::exact(1.5))
            .is_err()
    );
    assert!(
        s.set("density_condensation_factor", Measured::exact(0.0))
            .is_err()
    );
    assert!(
        s.set("outflow_geometry_factor", Measured::exact(0.0))
            .is_err()
    );
    assert!(
        s.set("outflow_velocity_sigma_factor", Measured::exact(-1.0))
            .is_err()
    );
    assert!(
        s.set("outflow_velocity_sigma_factor", Measured::exact(0.0))
            .is_ok()
    );
    assert_eq!(LineGasMass::NESVADBA17_MASS_HALPHA.scatter, 0.0);
    // The Balmer mass with a bad set line is refused by the line argument only.
    assert!(
        of::ionised_gas_mass_balmer_msun_with(&Settings::DEFAULT, L::Hbeta, 1.0e44, 500.0).is_ok()
    );
}

#[test]
fn seam_warning_of_the_maximum_velocity() {
    let s = Settings::DEFAULT;
    let near = of::outflow_max_velocity_km_s_u(&s, m(50.0, 40.0), m(10.0, 1.0)).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
    let far = of::outflow_max_velocity_km_s_u(&s, m(500.0, 40.0), m(10.0, 1.0)).unwrap();
    assert!(far.warning.is_none());
    assert_eq!(far.value, 520.0);
    assert!((far.std_dev - (40.0_f64.powi(2) + 4.0).sqrt()).abs() < 1e-12);
    let bad = of::outflow_max_velocity_km_s_propagate(&s, &[1.0, 1.0], &[0.0, -1.0], None);
    assert!(matches!(bad, Err(UncertainError::BadStdDev { .. })));
}

#[test]
fn monte_carlo_agrees_with_the_first_order_result() {
    // A fixed-seed generator (xorshift) and Box-Muller: no dependency.
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut normal = move || {
        let (u1, u2) = (next().max(1e-300), next());
        (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
    };
    let (mass, vel, rad) = (m(2.0e9, 2.0e8), m(900.0, 60.0), m(2.2, 0.2));
    let u = of::mass_outflow_rate_msun_yr_u(&Settings::DEFAULT, mass, vel, rad).unwrap();
    let n = 20_000;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let x = of::mass_outflow_rate_msun_yr(
            mass.value() + mass.std_dev() * normal(),
            vel.value() + vel.std_dev() * normal(),
            rad.value() + rad.std_dev() * normal(),
        )
        .unwrap();
        sum += x;
        sq += x * x;
    }
    let mean = sum / f64::from(n);
    let sd = (sq / f64::from(n) - mean * mean).sqrt();
    assert!(
        (sd - u.std_dev).abs() / u.std_dev < 0.06,
        "{sd} vs {}",
        u.std_dev
    );
    assert!((mean - u.value).abs() / u.value < 0.02);
}

#[test]
fn profile_u_value_has_the_bits_of_the_plain_call() {
    let v = [0.0, 1.0, 2.0, 3.0];
    let f = [0.5, 2.0, 1.5, 0.1];
    let fm: Vec<_> = f.iter().map(|&x| m(x, 0.05)).collect();
    let r = of::profile_velocities(&v, &f).unwrap();
    let u = of::profile_velocities_u(&v, &fm).unwrap();
    assert_eq!(u.w80_km_s.unwrap().value, r.w80_km_s);
    assert_eq!(u.asymmetry.unwrap().value, r.asymmetry);
    assert!(u.w90_km_s.unwrap().std_dev > 0.0);
}
