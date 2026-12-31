//! Tests of the module `lf`: reference values from `tools/oracle/lf.py` (mpmath, 50 digits), identities, limits,
//! named sets, the seams of the X-ray function and a Monte Carlo check with a fixed seed.

#[path = "support/numeric.rs"]
mod numeric;
use numeric::draw_as_f64;

use ricemath_agn::lf::{self, MagParameters};
use ricemath_agn::settings::{BolometricLf, IracWedge, LddeLf};
use ricemath_agn::{Error, Measured, Settings, UncertainError, WarningKind};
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

#[test]
fn reference_values_gradients_and_set_deviations() {
    let text =
        fs::read_to_string(format!("{}/tests/data/lf.tsv", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let s = Settings::DEFAULT;
    let mut n = 0;
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let a = nums(f[1]);
        let (value, grad, sd) = (
            f[2].parse::<f64>().unwrap(),
            nums(f[3]),
            f[4].parse::<f64>().unwrap(),
        );
        let (got, got_grad, got_sd): (f64, Vec<f64>, f64) = match f[0] {
            "double_power_law_per_dex" => {
                let v = [a[0], a[1], a[2], a[3], a[4]];
                let p = lf::double_power_law_per_dex_propagate(&v, &[0.0; 5], None).unwrap();
                let plain = lf::double_power_law_per_dex(a[0], a[1], a[2], a[3], a[4]).unwrap();
                assert_eq!(plain, p.output.value);
                (plain, p.gradient.to_vec(), p.output.std_dev)
            }
            "double_power_law_per_mag" => {
                let v = [a[0], a[1], a[2], a[3], a[4]];
                let p = lf::double_power_law_per_mag_propagate(&v, &[0.0; 5], None).unwrap();
                let plain = lf::double_power_law_per_mag(a[0], a[1], a[2], a[3], a[4]).unwrap();
                assert_eq!(plain, p.output.value);
                (plain, p.gradient.to_vec(), p.output.std_dev)
            }
            "bolometric_lf_per_dex_mpc3" => {
                let p =
                    lf::bolometric_lf_per_dex_mpc3_propagate(&s, &[a[0], a[1]], &[0.0; 2], None)
                        .unwrap();
                let plain = lf::bolometric_lf_per_dex_mpc3(a[0], a[1]).unwrap();
                assert_eq!(plain, p.output.value);
                (plain, p.gradient.to_vec(), p.output.std_dev)
            }
            "xray_lf_per_dex_mpc3" => {
                let p =
                    lf::xray_lf_per_dex_mpc3_propagate(&s, &[a[0], a[1]], &[0.0; 2], None).unwrap();
                let plain = lf::xray_lf_per_dex_mpc3(a[0], a[1]).unwrap();
                assert_eq!(plain, p.output.value);
                (plain, p.gradient.to_vec(), p.output.std_dev)
            }
            other => panic!("unknown function {other}"),
        };
        assert!(rel(got, value) < 1e-12, "{line}: value {got} {value}");
        for (g, w) in got_grad.iter().zip(&grad) {
            assert!(
                (g - w).abs()
                    <= 1e-9
                        * w.abs()
                            .max(grad.iter().fold(0.0_f64, |x, y| x.max(y.abs())) * 1e-3),
                "{line}: gradient {g} {w}"
            );
        }
        assert!(
            rel(got_sd, sd) < 1e-8 || (got_sd == 0.0 && sd == 0.0),
            "{line}: sd {got_sd} {sd}"
        );
        n += 1;
    }
    assert_eq!(n, 23);
}

#[test]
fn break_and_swap_identities() {
    let (ls, phi) = (44.0, 3.0e-6);
    assert!(
        rel(
            lf::double_power_law_per_dex(ls, ls, phi, 0.4, 2.2).unwrap(),
            phi / 2.0
        ) < 1e-15
    );
    assert!(
        rel(
            lf::double_power_law_per_mag(-25.0, -25.0, phi, -1.4, -3.2).unwrap(),
            phi / 2.0
        ) < 1e-15
    );
    // the swap of the slopes
    let a = lf::double_power_law_per_dex(45.3, ls, phi, 0.4, 2.2).unwrap();
    let b = lf::double_power_law_per_dex(45.3, ls, phi, 2.2, 0.4).unwrap();
    assert!(rel(a, b) < 1e-14);
    // the magnitude parameters: b at magnitude_star - 2.5 (L - L*) equals 0.4 a
    let MagParameters {
        phi_star_per_mag,
        alpha,
        beta,
    } = lf::double_power_law_mag_parameters(phi, 0.4, 2.2).unwrap();
    assert_eq!((alpha, beta), (-1.4, -3.2));
    for dl in [-1.3, -0.2, 0.7, 2.0] {
        let per_dex = lf::double_power_law_per_dex(ls + dl, ls, phi, 0.4, 2.2).unwrap();
        let per_mag =
            lf::double_power_law_per_mag(-25.0 - 2.5 * dl, -25.0, phi_star_per_mag, alpha, beta)
                .unwrap();
        assert!(rel(per_mag, 0.4 * per_dex) < 1e-13, "{dl}");
    }
    let u = lf::double_power_law_mag_parameters_u(m(phi, 0.1 * phi), m(0.4, 0.05), m(2.2, 0.1))
        .unwrap();
    assert!(rel(u.phi_star_per_mag.unwrap().std_dev, 0.04 * phi) < 1e-14);
    assert_eq!(u.alpha.unwrap().std_dev, 0.05);
    assert_eq!(u.beta.unwrap().value, -3.2);
}

#[test]
fn extreme_arguments_give_zero_or_an_error() {
    assert_eq!(
        lf::double_power_law_per_dex(2000.0, 0.0, 1.0, 0.5, 2.5).unwrap(),
        0.0
    );
    assert_eq!(
        lf::double_power_law_per_mag(2000.0, 0.0, 1.0, 0.5, 2.5).unwrap(),
        0.0
    );
    assert!(matches!(
        lf::double_power_law_per_dex(-2000.0, 0.0, 1.0, 0.5, 2.5),
        Err(Error::NotFinite { .. })
    ));
}

#[test]
fn bolometric_at_the_reference_redshift_uses_the_zero_coefficients() {
    let c = BolometricLf::HOPKINS2007_FULL_FIT_PARAMETERS;
    for logl in [44.0, 46.0, 47.5] {
        let v = lf::bolometric_lf_per_dex_mpc3(logl, 2.0).unwrap();
        let lrel = logl - c.luminosity_unit_erg_s.value().log10();
        let w = lf::double_power_law_per_dex(
            lrel,
            c.log_luminosity_star_0.value(),
            10f64.powf(c.log_phi_star.value()),
            c.gamma_1_0.value(),
            c.gamma_2_0.value(),
        )
        .unwrap();
        assert!(rel(v, w) < 1e-13, "{logl}");
    }
}

#[test]
fn xray_at_redshift_zero_and_across_the_seams() {
    let c = LddeLf::UEDA2014_PARAMETERS;
    for logl in [41.0, 43.0, 44.3, 45.5] {
        let v = lf::xray_lf_per_dex_mpc3(logl, 0.0).unwrap();
        let w = lf::double_power_law_per_dex(
            logl,
            c.log_luminosity_star.value(),
            c.density.value(),
            c.gamma_1.value(),
            c.gamma_2.value(),
        )
        .unwrap();
        assert!(rel(v, w) < 1e-13, "{logl}");
    }
    // continuity at both cut-off redshifts, from both sides
    for logl in [43.0, 44.3, 45.5] {
        let zc1 = if logl <= 44.61 {
            1.86 * 10f64.powf(0.29 * (logl - 44.61))
        } else {
            1.86
        };
        let zc2 = if logl <= 44.0 {
            3.0 * 10f64.powf(-0.1 * (logl - 44.0))
        } else {
            3.0
        };
        for zc in [zc1, zc2] {
            let lo = lf::xray_lf_per_dex_mpc3(logl, zc - 1e-12).unwrap();
            let hi = lf::xray_lf_per_dex_mpc3(logl, zc + 1e-12).unwrap();
            assert!(rel(lo, hi) < 1e-10, "{logl} {zc}");
        }
    }
    // continuity at the luminosities a1 and a2
    for (la, z) in [(44.61, 1.0), (44.61, 2.5), (44.0, 3.5), (44.0, 1.0)] {
        let lo = lf::xray_lf_per_dex_mpc3(la - 1e-12, z).unwrap();
        let hi = lf::xray_lf_per_dex_mpc3(la + 1e-12, z).unwrap();
        assert!(rel(lo, hi) < 1e-9, "{la} {z}");
    }
}

#[test]
fn a_seam_within_two_deviations_warns_and_takes_the_larger_deviation() {
    let s = Settings::DEFAULT;
    let zc1 = 1.86 * 10f64.powf(0.29 * (43.0 - 44.61));
    let near = lf::xray_lf_per_dex_mpc3_u(&s, m(43.0, 0.0), m(zc1 + 0.01, 0.05)).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
    let far = lf::xray_lf_per_dex_mpc3_u(&s, m(43.0, 0.0), m(0.2, 0.01)).unwrap();
    assert!(far.warning.is_none());
    // the deviation is at least that of each side
    let lo =
        lf::xray_lf_per_dex_mpc3_propagate(&s, &[43.0, zc1 - 0.01], &[0.0, 0.05], None).unwrap();
    let hi =
        lf::xray_lf_per_dex_mpc3_propagate(&s, &[43.0, zc1 + 0.01], &[0.0, 0.05], None).unwrap();
    let both = near.std_dev;
    assert!(both >= lo.output.std_dev.min(hi.output.std_dev) * 0.99);
    // luminosity seam
    let r = lf::xray_lf_per_dex_mpc3_u(&s, m(44.0, 0.05), m(1.0, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
}

#[test]
fn a_bad_cutoff_order_is_the_error_for_a_bad_setting() {
    let mut s = Settings::DEFAULT;
    s.set_named("xray_lf", "ueda2014_parameters").unwrap();
    s.xray_lf.redshift_2 = Measured::exact(0.5);
    s.xray_lf.log_luminosity_a2 = Measured::exact(40.0);
    assert_eq!(
        lf::xray_lf_per_dex_mpc3_with(&s, 43.0, 1.0),
        Err(Error::OutOfRange {
            argument: "settings"
        })
    );
    assert!(lf::xray_lf_per_dex_mpc3_u(&s, m(43.0, 0.0), m(1.0, 0.0)).is_err());
}

#[test]
fn one_coefficient_changes_only_the_functions_that_use_it() {
    let mut s = Settings::DEFAULT;
    let before = (
        lf::bolometric_lf_per_dex_mpc3_with(&s, 45.0, 1.0).unwrap(),
        lf::xray_lf_per_dex_mpc3_with(&s, 44.0, 1.0).unwrap(),
        lf::irac_agn_selected_with(&s, 1.0, 1.5, 2.5, 4.5).unwrap(),
    );
    s.xray_lf.gamma_1 = Measured::exact(0.5);
    let after = (
        lf::bolometric_lf_per_dex_mpc3_with(&s, 45.0, 1.0).unwrap(),
        lf::xray_lf_per_dex_mpc3_with(&s, 44.0, 1.0).unwrap(),
        lf::irac_agn_selected_with(&s, 1.0, 1.5, 2.5, 4.5).unwrap(),
    );
    assert_eq!(before.0, after.0);
    assert_ne!(before.1, after.1);
    assert_eq!(before.2, after.2);
    s.bolometric_lf.k_l1 = Measured::exact(0.7);
    assert_ne!(
        lf::bolometric_lf_per_dex_mpc3_with(&s, 45.0, 1.0).unwrap(),
        before.0
    );
    assert_eq!(
        lf::xray_lf_per_dex_mpc3_with(&s, 44.0, 1.0).unwrap(),
        after.1
    );
}

#[test]
fn one_over_va_matches_equal_volumes() {
    for n in [1_usize, 4, 25] {
        let v = vec![250.0; n];
        let r = lf::one_over_va_density(&v, 0.4).unwrap();
        let want = f64::from(u32::try_from(n).unwrap()) / (250.0 * 0.4);
        assert!(rel(r.value, want) < 1e-14);
        assert!(
            rel(
                r.std_dev,
                want / (f64::from(u32::try_from(n).unwrap())).sqrt()
            ) < 1e-14
        );
        assert!(r.warning.is_none());
    }
    let r = lf::one_over_va_density(&[100.0, 200.0, 400.0], 2.0).unwrap();
    assert!(rel(r.value, (0.01 + 0.005 + 0.0025) / 2.0) < 1e-14);
    assert!(rel(r.std_dev, (1e-4_f64 + 2.5e-5 + 6.25e-6).sqrt() / 2.0) < 1e-14);
}

#[test]
fn binned_density_matches_constant_and_linear_volumes() {
    let n = 16_u64;
    let r = lf::binned_density(n, &[43.0, 43.5], &[100.0, 100.0]).unwrap();
    let e = lf::one_over_va_density(&[100.0; 16], 0.5).unwrap();
    assert!(rel(r.value, e.value) < 1e-14);
    assert!(rel(r.std_dev, e.std_dev) < 1e-14);
    // V linear between the nodes: the trapezoid is exact (V = 10 (L - 42) on 43..45 gives I = 10 * 4/2... = 20)
    let nodes = [43.0, 43.7, 44.0, 45.0];
    let vols: Vec<f64> = nodes.iter().map(|l| 10.0 * (l - 42.0)).collect();
    let r = lf::binned_density(9, &nodes, &vols).unwrap();
    let exact = 5.0 * ((45.0_f64 - 42.0).powi(2) - (43.0_f64 - 42.0).powi(2));
    assert!(rel(r.value, 9.0 / exact) < 1e-14);
    assert!(rel(r.std_dev, 3.0 / exact) < 1e-14);
    // a bin where the object is never detected at one edge
    assert!(lf::binned_density(2, &[1.0, 2.0], &[0.0, 8.0]).is_ok());
}

#[test]
fn irac_wedge_cases_and_scale_invariance() {
    // inside the wedge: x = log10(2.5) = 0.398, y = log10(3) = 0.477
    assert!(lf::irac_agn_selected(1.0, 1.5, 2.5, 4.5).unwrap());
    // x below its limit
    assert!(!lf::irac_agn_selected(1.0, 1.5, 1.1, 4.5).unwrap());
    // y below its limit (f8.0/f4.5 = 1.2)
    assert!(!lf::irac_agn_selected(1.0, 1.5, 2.5, 1.8).unwrap());
    // above the upper line
    assert!(!lf::irac_agn_selected(1.0, 1.5, 1.3, 15.0).unwrap());
    // the flux order fails: f4.5 <= f3.6
    assert!(!lf::irac_agn_selected(2.0, 1.5, 3.0, 9.0).unwrap());
    for k in [1e-3, 0.37, 1.0, 250.0, 1e6] {
        for f in [
            [1.0, 1.5, 2.5, 4.5],
            [1.0, 1.5, 1.1, 4.5],
            [1.0, 1.5, 1.3, 15.0],
            [1.0, 2.0, 3.1, 4.5],
        ] {
            let base = lf::irac_agn_selected(f[0], f[1], f[2], f[3]).unwrap();
            let sc = lf::irac_agn_selected(k * f[0], k * f[1], k * f[2], k * f[3]).unwrap();
            assert_eq!(base, sc, "{k} {f:?}");
        }
    }
    // the limits with their equality: x = 0.08 exactly cannot be built from fluxes, so a changed set is used
    let mut s = Settings::DEFAULT;
    s.irac_wedge.x_min = Measured::exact(0.4);
    let x = (2.5_f64).log10();
    s.irac_wedge.x_min = Measured::exact(x);
    assert!(lf::irac_agn_selected_with(&s, 1.0, 1.5, 2.5, 4.5).unwrap());
    s.irac_wedge = IracWedge {
        y_min: Measured::exact(2.0),
        ..s.irac_wedge
    };
    assert!(!lf::irac_agn_selected_with(&s, 1.0, 1.5, 2.5, 4.5).unwrap());
}

#[test]
fn each_limited_argument_gives_an_error() {
    let bad = |a: &'static str| Error::OutOfRange { argument: a };
    assert_eq!(
        lf::double_power_law_per_dex(f64::NAN, 0.0, 1.0, 1.0, 2.0).unwrap_err(),
        bad("log_luminosity")
    );
    assert_eq!(
        lf::double_power_law_per_dex(0.0, f64::INFINITY, 1.0, 1.0, 2.0).unwrap_err(),
        bad("log_luminosity_star")
    );
    assert_eq!(
        lf::double_power_law_per_dex(0.0, 0.0, 0.0, 1.0, 2.0).unwrap_err(),
        bad("phi_star")
    );
    assert_eq!(
        lf::double_power_law_per_dex(0.0, 0.0, 1.0, f64::NAN, 2.0).unwrap_err(),
        bad("gamma_1")
    );
    assert_eq!(
        lf::double_power_law_per_dex(0.0, 0.0, 1.0, 1.0, f64::NAN).unwrap_err(),
        bad("gamma_2")
    );
    assert_eq!(
        lf::double_power_law_per_mag(f64::NAN, 0.0, 1.0, -1.0, -2.0).unwrap_err(),
        bad("absolute_magnitude")
    );
    assert_eq!(
        lf::double_power_law_per_mag(0.0, 0.0, -1.0, -1.0, -2.0).unwrap_err(),
        bad("phi_star_per_mag")
    );
    assert!(lf::double_power_law_mag_parameters(0.0, 1.0, 2.0).is_err());
    assert!(lf::double_power_law_mag_parameters(1.0, f64::NAN, 2.0).is_err());
    assert_eq!(
        lf::bolometric_lf_per_dex_mpc3(45.0, -0.1).unwrap_err(),
        bad("redshift")
    );
    assert_eq!(
        lf::bolometric_lf_per_dex_mpc3(f64::NAN, 1.0).unwrap_err(),
        bad("log_luminosity_bol_erg_s")
    );
    assert_eq!(
        lf::xray_lf_per_dex_mpc3(43.0, -1.0).unwrap_err(),
        bad("redshift")
    );
    assert_eq!(
        lf::xray_lf_per_dex_mpc3(f64::INFINITY, 1.0).unwrap_err(),
        bad("log_luminosity_2_10_kev_erg_s")
    );
}

#[test]
fn invalid_density_and_selection_inputs_give_errors() {
    let bad = |a: &'static str| Error::OutOfRange { argument: a };
    assert_eq!(
        lf::one_over_va_density(&[], 1.0).unwrap_err(),
        Error::OutOfRange {
            argument: "accessible_volumes_mpc3"
        }
    );
    assert_eq!(
        lf::one_over_va_density(&[1.0, 0.0], 1.0).unwrap_err(),
        Error::OutOfRange {
            argument: "accessible_volumes_mpc3"
        }
    );
    assert_eq!(
        lf::one_over_va_density(&[1.0], 0.0).unwrap_err(),
        bad("bin_width")
    );
    assert_eq!(
        lf::binned_density(0, &[0.0, 1.0], &[1.0, 1.0]).unwrap_err(),
        bad("count")
    );
    assert_eq!(
        lf::binned_density(1, &[0.0], &[1.0]).unwrap_err(),
        bad("nodes")
    );
    assert_eq!(
        lf::binned_density(1, &[0.0, 1.0], &[1.0]).unwrap_err(),
        bad("nodes")
    );
    assert_eq!(
        lf::binned_density(1, &[1.0, 1.0], &[1.0, 1.0]).unwrap_err(),
        bad("nodes")
    );
    assert_eq!(
        lf::binned_density(1, &[0.0, 1.0], &[-1.0, 1.0]).unwrap_err(),
        bad("accessible_volumes_mpc3")
    );
    assert_eq!(
        lf::binned_density(1, &[0.0, 1.0], &[0.0, 0.0]).unwrap_err(),
        bad("accessible_volumes_mpc3")
    );
    for (i, name) in [
        "flux_density_ch1",
        "flux_density_ch2",
        "flux_density_ch3",
        "flux_density_ch4",
    ]
    .into_iter()
    .enumerate()
    {
        let mut f = [1.0, 1.5, 2.5, 4.5];
        f[i] = 0.0;
        assert_eq!(
            lf::irac_agn_selected(f[0], f[1], f[2], f[3]).unwrap_err(),
            bad(name)
        );
        f[i] = f64::NAN;
        assert_eq!(
            lf::irac_agn_selected(f[0], f[1], f[2], f[3]).unwrap_err(),
            bad(name)
        );
    }
    let e = lf::double_power_law_per_dex_u(
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(1.0, -0.0),
        m(1.0, 0.0),
        m(2.0, 0.0),
    );
    assert!(e.is_ok());
    assert!(matches!(
        lf::double_power_law_per_dex_u(
            Measured::exact(1.0),
            Measured::exact(1.0),
            Measured::exact(0.0),
            Measured::exact(1.0),
            Measured::exact(2.0)
        ),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn the_new_sets_are_selectable_by_key_only() {
    let mut s = Settings::DEFAULT;
    s.set_named("bolometric_lf", "hopkins2007_full_fit_parameters")
        .unwrap();
    s.set_named("xray_lf", "ueda2014_parameters").unwrap();
    s.set_named("irac_wedge", "donley2012_irac_wedge").unwrap();
    assert!(s.set_named("bolometric_lf", "ueda2014_parameters").is_err());
    assert!(
        s.set_named("xray_lf", "hopkins2007_ple_parameters")
            .is_err()
    );
    assert!(s.validate().is_ok());
    assert_eq!(
        BolometricLf::HOPKINS2007_FULL_FIT_PARAMETERS
            .reference_redshift
            .std_dev(),
        0.0
    );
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

fn sd_of(draws: &[f64]) -> f64 {
    let mu = draws.iter().sum::<f64>() / f64::from(u32::try_from(draws.len()).unwrap());
    (draws.iter().map(|d| (d - mu) * (d - mu)).sum::<f64>()
        / f64::from(u32::try_from(draws.len()).unwrap()))
    .sqrt()
}

#[test]
fn monte_carlo_agrees_with_the_propagated_deviations() {
    let mut rng = Rng(20_261_225);
    let s = Settings::DEFAULT;
    // the double power law: small deviations of the luminosity and the slope
    let u = lf::double_power_law_per_dex_u(
        m(45.0, 0.02),
        m(44.0, 0.0),
        m(1e-6, 0.0),
        m(0.5, 0.01),
        m(2.5, 0.0),
    )
    .unwrap();
    let draws: Vec<f64> = (0..20_000)
        .map(|_| {
            lf::double_power_law_per_dex(
                45.0 + 0.02 * rng.normal(),
                44.0,
                1e-6,
                0.5 + 0.01 * rng.normal(),
                2.5,
            )
            .unwrap()
        })
        .collect();
    assert!(rel(sd_of(&draws), u.std_dev) < 0.05);
    // the bolometric function: luminosity and redshift
    let u = lf::bolometric_lf_per_dex_mpc3_u(
        &Settings {
            bolometric_lf: exact_bol(),
            ..s
        },
        m(46.0, 0.05),
        m(1.5, 0.05),
    )
    .unwrap();
    let draws: Vec<f64> = (0..20_000)
        .map(|_| {
            lf::bolometric_lf_per_dex_mpc3(46.0 + 0.05 * rng.normal(), 1.5 + 0.05 * rng.normal())
                .unwrap()
        })
        .collect();
    assert!(
        rel(sd_of(&draws), u.std_dev) < 0.05,
        "{} {}",
        sd_of(&draws),
        u.std_dev
    );
}

#[test]
fn monte_carlo_xray_agrees_with_the_propagated_deviations() {
    let mut rng = Rng(20_261_225);
    let s = Settings::DEFAULT;
    // Advance through the draws of the preceding two cases to retain the original sample.
    for _ in 0..80_000 {
        rng.normal();
    }
    // the X-ray function with the coefficients drawn from a tenth of their deviations (the function is
    // strongly non-linear in them), at a point away from the seams
    let c = LddeLf::UEDA2014_PARAMETERS;
    let k = 0.1;
    let tenth = |x: Measured<f64>| m(x.value(), k * x.std_dev());
    let scaled = LddeLf {
        density: tenth(c.density),
        log_luminosity_star: tenth(c.log_luminosity_star),
        gamma_1: tenth(c.gamma_1),
        gamma_2: tenth(c.gamma_2),
        p1: tenth(c.p1),
        beta_1: tenth(c.beta_1),
        redshift_1: tenth(c.redshift_1),
        log_luminosity_a1: tenth(c.log_luminosity_a1),
        alpha_1: tenth(c.alpha_1),
        ..c
    };
    let u = lf::xray_lf_per_dex_mpc3_u(
        &Settings {
            xray_lf: scaled,
            ..s
        },
        m(45.5, 0.0),
        m(1.0, 0.0),
    )
    .unwrap();
    let draws: Vec<f64> = (0..20_000)
        .map(|_| {
            let mut d = s;
            let mut g =
                |x: Measured<f64>| Measured::exact(x.value() + k * x.std_dev() * rng.normal());
            d.xray_lf = LddeLf {
                density: g(c.density),
                log_luminosity_star: g(c.log_luminosity_star),
                gamma_1: g(c.gamma_1),
                gamma_2: g(c.gamma_2),
                p1: g(c.p1),
                beta_1: g(c.beta_1),
                redshift_1: g(c.redshift_1),
                log_luminosity_a1: g(c.log_luminosity_a1),
                alpha_1: g(c.alpha_1),
                ..c
            };
            lf::xray_lf_per_dex_mpc3_with(&d, 45.5, 1.0).unwrap()
        })
        .collect();
    assert!(
        rel(sd_of(&draws), u.std_dev) < 0.05,
        "{} {}",
        sd_of(&draws),
        u.std_dev
    );
}

fn exact_bol() -> BolometricLf {
    let c = BolometricLf::HOPKINS2007_FULL_FIT_PARAMETERS;
    let e = |x: Measured<f64>| Measured::exact(x.value());
    BolometricLf {
        log_phi_star: e(c.log_phi_star),
        log_luminosity_star_0: e(c.log_luminosity_star_0),
        k_l1: e(c.k_l1),
        k_l2: e(c.k_l2),
        k_l3: e(c.k_l3),
        gamma_1_0: e(c.gamma_1_0),
        k_gamma_1: e(c.k_gamma_1),
        gamma_2_0: e(c.gamma_2_0),
        k_gamma_2_1: e(c.k_gamma_2_1),
        k_gamma_2_2: e(c.k_gamma_2_2),
        ..c
    }
}
