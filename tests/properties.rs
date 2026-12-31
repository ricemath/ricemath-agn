//! Fixed-seed laws, 2000 cases per law. Tolerances are the value limits of
//! docs/validation-report.md: 1e-12, or 1e-13 for host scaling; exact identities use bits.
use ricemath_agn::{
    Measured, Settings, batch, bolometric as bo, diagnostics as di, eddington as ed, exact, lf,
    outflow as ou, radio as ra, scaling as sc, uncertain as un, virial as vi, xray as xr,
};
const CASES: u32 = 2000;
struct Random(u64);
impl Random {
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for case in 0..CASES {
        let input = limits.map(|(low, high)| random.number(low, high));
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| check(input)));
        assert!(result.is_ok(), "seed {seed}, case {case}, input {input:?}");
    }
}
fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got:e}, not {want:e}"
    );
}
#[test]
fn eddington_and_virial_scale() {
    law(
        13,
        [(1e6, 1e9), (1.1, 3.7), (1.3, 71.3), (713.0, 4713.0)],
        |[m, k, t, v]| {
            close(
                "eddington mass",
                ed::eddington_luminosity_erg_s(k * m).unwrap(),
                k * ed::eddington_luminosity_erg_s(m).unwrap(),
                1e-12,
            );
            close(
                "virial width",
                vi::virial_product_msun(t, k * v).unwrap(),
                k * k * vi::virial_product_msun(t, v).unwrap(),
                1e-12,
            );
        },
    );
}
#[test]
fn bolometric_and_scaling_are_homogeneous() {
    law(
        17,
        [(1e42, 1e46), (1.1, 3.7), (1e6, 1e9), (100.0, 400.0)],
        |[l, k, m, v]| {
            close(
                "constant correction",
                bo::bolometric_luminosity_constant_erg_s(
                    &Settings::DEFAULT.constant_correction,
                    k * l,
                )
                .unwrap(),
                k * bo::bolometric_luminosity_constant_erg_s(
                    &Settings::DEFAULT.constant_correction,
                    l,
                )
                .unwrap(),
                1e-12,
            );
            close(
                "sphere mass",
                sc::sphere_of_influence_radius_pc(k * m, v).unwrap(),
                k * sc::sphere_of_influence_radius_pc(m, v).unwrap(),
                1e-13,
            );
        },
    );
}
#[test]
fn xray_band_reversal_and_radio_scale() {
    law(
        19,
        [(1.3, 2.7), (0.7, 1.3), (1.1, 3.7), (0.01, 0.1)],
        |[g, z, k, f]| {
            let forward = xr::power_law_band_ratio(g, 0.5, 2.0, 2.0, 10.0).unwrap();
            let reverse = xr::power_law_band_ratio(g, 2.0, 10.0, 0.5, 2.0).unwrap();
            close("band reversal", forward * reverse, 1.0, 1e-12);
            close(
                "radio flux",
                ra::radio_luminosity_w_hz(k * f, 271.3, z, -0.713).unwrap(),
                k * ra::radio_luminosity_w_hz(f, 271.3, z, -0.713).unwrap(),
                1e-12,
            );
        },
    );
}
#[test]
fn diagnostics_excess_and_outflow_symmetry() {
    law(
        23,
        [(-1.7, -0.7), (0.3, 1.7), (-713.0, 713.0), (1.3, 713.0)],
        |[x, y, v, s]| {
            let c = di::Demarcation::Hyperbola(Settings::DEFAULT.nii_star_forming_limit);
            close(
                "excess",
                di::demarcation_excess_dex(&c, x, y).unwrap(),
                y - di::demarcation_log_ratio(&c, x).unwrap(),
                1e-12,
            );
            close(
                "outflow symmetry",
                ou::outflow_max_velocity_km_s(v, s).unwrap(),
                ou::outflow_max_velocity_km_s(-v, s).unwrap(),
                1e-12,
            );
        },
    );
}
#[test]
fn lf_slopes_are_symmetric() {
    law(
        29,
        [(43.0, 47.0), (0.1, 1.3), (1.7, 3.7), (1e-7, 1e-4)],
        |[l, a, b, p]| {
            close(
                "LF slopes",
                lf::double_power_law_per_dex(l, 45.713, p, a, b).unwrap(),
                lf::double_power_law_per_dex(l, 45.713, p, b, a).unwrap(),
                1e-12,
            );
        },
    );
}
#[test]
fn uncertain_round_trip_and_settings_text() {
    law(31, [(0.1, 100.0), (0.001, 0.1)], |[v, s]| {
        let log = un::log10_from_linear(Measured::new(v, s).unwrap()).unwrap();
        close("log round trip", un::linear_from_log10(log).0, v, 1e-12);
        let mut settings = Settings::DEFAULT;
        settings
            .set("radiative_efficiency", Measured::new(s, 0.0).unwrap())
            .unwrap();
        let text = format!("agn:\n  radiative_efficiency: {s}\n");
        assert_eq!(Settings::from_yaml(&text).unwrap(), settings);
    });
}
#[test]
fn exact_and_batch_identity() {
    law(37, [(1e6, 1e9), (1e44, 1e46)], |[m, l]| {
        let mut out = [0.0];
        batch::eddington_ratio_batch(&Settings::DEFAULT, &[l], &[m], &mut out).unwrap();
        assert_eq!(
            out[0].to_bits(),
            ed::eddington_ratio(l, m).unwrap().to_bits()
        );
    });
    for n in 1..=CASES {
        let n = i64::from(n);
        assert_eq!(
            exact::fraction(n * 13, n * 7).unwrap().to_bits(),
            exact::fraction(13, 7).unwrap().to_bits()
        );
    }
}
