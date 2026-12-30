//! The calls of the modules scaling, diagnostics, outflow and lf through the C exports give the bits of the
//! Rust calls on the reference files of `tests/data/`; each function has an invalid input that gives a
//! status; a changed setting changes a `_with` result as in Rust.
#![expect(
    clippy::unwrap_used,
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    clippy::float_cmp_const,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]
#![expect(
    unsafe_code,
    clippy::borrow_as_ptr,
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "numeric code: the form of the formula"
)]

use core::ffi::c_void;
use core::ptr;
use std::fs;

use ricemath_agn::diagnostics::{self as dg, Demarcation, EmissionLineClass};
use ricemath_agn::outflow::{self as of, GaussianComponent};
use ricemath_agn::settings::{DemarcationHyperbola, DemarcationLine, DensityDoublet, GasMassLine};
use ricemath_agn::{Error, HostScaling, Settings, lf, scaling};
use ricemath_agn_capi::calls_more::*;
use ricemath_agn_capi::settings::*;
use ricemath_agn_capi::status::*;
use ricemath_agn_capi::types::{rm_agn_detail, rm_agn_uncertain};

const SENTINEL: f64 = 12345.678;

fn run(f: impl FnOnce(*mut f64, *mut rm_agn_detail) -> i32) -> (i32, f64) {
    let mut out = SENTINEL;
    let mut d = rm_agn_detail::new(-1);
    let status = f(&mut out, &mut d);
    if status != RM_AGN_OK {
        assert_eq!(out, SENTINEL, "an error leaves the output unchanged");
        assert_eq!(d.kind, status, "the detail has the code");
    }
    (status, out)
}

fn run_int(f: impl FnOnce(*mut i32, *mut rm_agn_detail) -> i32) -> (i32, i32) {
    let mut out = -77;
    let mut d = rm_agn_detail::new(-1);
    let status = f(&mut out, &mut d);
    if status != RM_AGN_OK {
        assert_eq!(out, -77, "an error leaves the output unchanged");
        assert_eq!(d.kind, status);
    }
    (status, out)
}

fn sp(s: &Settings) -> *const c_void {
    ptr::from_ref(s).cast()
}

macro_rules! c {
    ($f:ident($($a:expr),*)) => { run(|o, d| unsafe { $f($($a,)* o, d) }) };
}
macro_rules! cw {
    ($f:ident($s:expr; $($a:expr),*)) => { run(|o, d| unsafe { $f(sp($s), $($a,)* o, d) }) };
}
macro_rules! ck {
    ($f:ident($k:expr; $($a:expr),*)) => {
        run(|o, d| unsafe { $f($k.as_ptr().cast(), $k.len(), $($a,)* o, d) })
    };
}
macro_rules! ci {
    ($f:ident($($a:expr),*)) => { run_int(|o, d| unsafe { $f($($a,)* o, d) }) };
}
macro_rules! cwi {
    ($f:ident($s:expr; $($a:expr),*)) => { run_int(|o, d| unsafe { $f(sp($s), $($a,)* o, d) }) };
}

fn same(rust: Result<f64, Error>, c: (i32, f64), what: &str) {
    match rust {
        Ok(value) => {
            assert_eq!(c.0, RM_AGN_OK, "{what}: status");
            assert_eq!(
                c.1.to_bits(),
                value.to_bits(),
                "{what}: bits {} {value}",
                c.1
            );
        }
        Err(_) => assert_ne!(c.0, RM_AGN_OK, "{what}: Rust gives an error"),
    }
}

fn class_code(c: EmissionLineClass) -> i32 {
    match c {
        EmissionLineClass::StarForming => RM_AGN_CLASS_STAR_FORMING,
        EmissionLineClass::Composite => RM_AGN_CLASS_COMPOSITE,
        EmissionLineClass::Seyfert => RM_AGN_CLASS_SEYFERT,
        EmissionLineClass::Liner => RM_AGN_CLASS_LINER,
        _ => RM_AGN_CLASS_AMBIGUOUS,
    }
}

fn same_class(rust: Result<EmissionLineClass, Error>, c: (i32, i32), what: &str) {
    match rust {
        Ok(v) => assert_eq!((c.0, c.1), (RM_AGN_OK, class_code(v)), "{what}"),
        Err(_) => assert_ne!(c.0, RM_AGN_OK, "{what}"),
    }
}

fn nums(t: &str) -> Vec<f64> {
    t.split(';').map(|v| v.parse().unwrap()).collect()
}

fn read(name: &str) -> String {
    fs::read_to_string(format!(
        "{}/../tests/data/{name}.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn rows(name: &str) -> Vec<Vec<String>> {
    read(name)
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn curve(key: &str) -> Demarcation {
    DemarcationHyperbola::by_key(key).map_or_else(
        || Demarcation::Line(DemarcationLine::by_key(key).unwrap()),
        Demarcation::Hyperbola,
    )
}

fn bits_eq(a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
}

fn lv_array(v: &of::LineVelocities) -> [f64; 9] {
    [
        v.v05_km_s,
        v.v10_km_s,
        v.v50_km_s,
        v.v90_km_s,
        v.v95_km_s,
        v.w80_km_s,
        v.w90_km_s,
        v.offset_km_s,
        v.asymmetry,
    ]
}

fn c_lv(c: &rm_agn_line_velocities) -> [f64; 9] {
    [
        c.v05_km_s,
        c.v10_km_s,
        c.v50_km_s,
        c.v90_km_s,
        c.v95_km_s,
        c.w80_km_s,
        c.w90_km_s,
        c.offset_km_s,
        c.asymmetry,
    ]
}

fn zero_lv() -> rm_agn_line_velocities {
    rm_agn_line_velocities {
        v05_km_s: 0.0,
        v10_km_s: 0.0,
        v50_km_s: 0.0,
        v90_km_s: 0.0,
        v95_km_s: 0.0,
        w80_km_s: 0.0,
        w90_km_s: 0.0,
        offset_km_s: 0.0,
        asymmetry: 0.0,
    }
}

#[test]
fn replay_scaling_and_diagnostics_gives_the_bits_of_the_rust_calls() {
    let d = &Settings::DEFAULT;
    let mut n = 0;
    for f in rows("scaling") {
        let a = nums(&f[2]);
        match f[0].as_str() {
            "host_log_mass_msun" => {
                let set = HostScaling::by_key(&f[1]).unwrap();
                same(
                    scaling::host_log_mass_msun(&set, a[0]),
                    ck!(rm_agn_host_log_mass_msun(f[1]; a[0])),
                    &f[1],
                );
            }
            "sphere_of_influence_radius_pc" => {
                same(
                    scaling::sphere_of_influence_radius_pc(a[0], a[1]),
                    c!(rm_agn_sphere_of_influence_radius_pc(a[0], a[1])),
                    "radius",
                );
                same(
                    scaling::sphere_of_influence_radius_pc_with(d, a[0], a[1]),
                    cw!(rm_agn_sphere_of_influence_radius_pc_with(d; a[0], a[1])),
                    "radius_with",
                );
            }
            _ => {
                same(
                    scaling::sphere_of_influence_angle_arcsec(a[0], a[1], a[2]),
                    c!(rm_agn_sphere_of_influence_angle_arcsec(a[0], a[1], a[2])),
                    "angle",
                );
                same(
                    scaling::sphere_of_influence_angle_arcsec_with(d, a[0], a[1], a[2]),
                    cw!(rm_agn_sphere_of_influence_angle_arcsec_with(d; a[0], a[1], a[2])),
                    "angle_with",
                );
            }
        }
        n += 1;
    }
    assert!(n >= 30, "{n}");
    // The five fixed relations.
    for (x, c, r) in [
        (
            150.0,
            c!(rm_agn_log_mass_msun_from_velocity_dispersion(150.0)),
            scaling::log_mass_msun_from_velocity_dispersion(150.0),
        ),
        (
            1e10,
            c!(rm_agn_log_mass_msun_from_bulge_mass(1e10)),
            scaling::log_mass_msun_from_bulge_mass(1e10),
        ),
        (
            1e10,
            c!(rm_agn_log_mass_msun_from_bulge_luminosity_k(1e10)),
            scaling::log_mass_msun_from_bulge_luminosity_k(1e10),
        ),
        (
            1e10,
            c!(rm_agn_log_mass_msun_from_bulge_luminosity_v(1e10)),
            scaling::log_mass_msun_from_bulge_luminosity_v(1e10),
        ),
        (
            1e10,
            c!(rm_agn_log_mass_msun_from_stellar_mass(1e10)),
            scaling::log_mass_msun_from_stellar_mass(1e10),
        ),
    ] {
        same(r, c, &format!("fixed relation {x}"));
    }

    let mut m = 0;
    for f in rows("diagnostics") {
        let a = nums(&f[2]);
        match f[0].as_str() {
            "demarcation_log_ratio" => same(
                dg::demarcation_log_ratio(&curve(&f[1]), a[0]),
                ck!(rm_agn_demarcation_log_ratio(f[1]; a[0])),
                &f[1],
            ),
            "demarcation_excess_dex" => same(
                dg::demarcation_excess_dex(&curve(&f[1]), a[0], a[1]),
                ck!(rm_agn_demarcation_excess_dex(f[1]; a[0], a[1])),
                &f[1],
            ),
            "electron_density_cm3" => {
                let (dd, code) = if f[1] == "sanders16_sii" {
                    (DensityDoublet::Sii, RM_AGN_DOUBLET_SII)
                } else {
                    (DensityDoublet::Oii, RM_AGN_DOUBLET_OII)
                };
                same(
                    dg::electron_density_cm3(dd, a[0]),
                    c!(rm_agn_electron_density_cm3(code, a[0])),
                    "density",
                );
                same(
                    dg::electron_density_cm3_with(d, dd, a[0]),
                    cw!(rm_agn_electron_density_cm3_with(d; code, a[0])),
                    "density_with",
                );
            }
            _ => {
                same(
                    dg::electron_temperature_oiii_k(a[0]),
                    c!(rm_agn_electron_temperature_oiii_k(a[0])),
                    "temperature",
                );
                same(
                    dg::electron_temperature_oiii_k_with(d, a[0]),
                    cw!(rm_agn_electron_temperature_oiii_k_with(d; a[0])),
                    "temperature_with",
                );
            }
        }
        m += 1;
    }
    assert!(m >= 30, "{m}");

    // The classes on a grid of points.
    let mut k = 0;
    for i in -6..=6 {
        for j in -6..=6 {
            let (x, y) = (f64::from(i) * 0.2 - 0.3, f64::from(j) * 0.25);
            same_class(dg::nii_class(x, y), ci!(rm_agn_nii_class(x, y)), "nii");
            same_class(
                dg::nii_class_with(d, x, y),
                cwi!(rm_agn_nii_class_with(d; x, y)),
                "nii_with",
            );
            same_class(dg::sii_class(x, y), ci!(rm_agn_sii_class(x, y)), "sii");
            same_class(
                dg::sii_class_with(d, x, y),
                cwi!(rm_agn_sii_class_with(d; x, y)),
                "sii_with",
            );
            same_class(dg::oi_class(x, y), ci!(rm_agn_oi_class(x, y)), "oi");
            same_class(
                dg::oi_class_with(d, x, y),
                cwi!(rm_agn_oi_class_with(d; x, y)),
                "oi_with",
            );
            let z = x - 0.1;
            same_class(
                dg::combined_class(x, z, x - 0.3, y),
                ci!(rm_agn_combined_class(x, z, x - 0.3, y)),
                "combined",
            );
            same_class(
                dg::combined_class_with(d, x, z, x - 0.3, y),
                cwi!(rm_agn_combined_class_with(d; x, z, x - 0.3, y)),
                "combined_with",
            );
            k += 1;
        }
    }
    assert!(k > 100);
}

#[test]
fn replay_outflow_and_lf_gives_the_bits_of_the_rust_calls() {
    let d = &Settings::DEFAULT;
    let mut n = 0;
    for f in rows("outflow") {
        let a = nums(&f[2]);
        let (base, key) = f[1]
            .split_once(':')
            .map_or((f[1].as_str(), ""), |(x, y)| (x, y));
        match (f[0].as_str(), base) {
            ("scalar", "mass_balmer") => {
                let (line, code, field) = if key.ends_with("halpha") {
                    (
                        GasMassLine::Halpha,
                        RM_AGN_GAS_LINE_HALPHA,
                        "gas_mass_halpha",
                    )
                } else {
                    (GasMassLine::Hbeta, RM_AGN_GAS_LINE_HBETA, "gas_mass_hbeta")
                };
                let mut s = Settings::DEFAULT;
                s.set_named(field, key).unwrap();
                same(
                    of::ionised_gas_mass_balmer_msun(line, a[0], a[1]),
                    c!(rm_agn_ionised_gas_mass_balmer_msun(code, a[0], a[1])),
                    "balmer",
                );
                same(
                    of::ionised_gas_mass_balmer_msun_with(&s, line, a[0], a[1]),
                    cw!(rm_agn_ionised_gas_mass_balmer_msun_with(&s; code, a[0], a[1])),
                    key,
                );
            }
            ("scalar", "mass_oiii") => {
                let mut s = Settings::DEFAULT;
                s.set_named("gas_mass_oiii", key).unwrap();
                same(
                    of::ionised_gas_mass_oiii_msun(a[0], a[1], a[2]),
                    c!(rm_agn_ionised_gas_mass_oiii_msun(a[0], a[1], a[2])),
                    "oiii",
                );
                same(
                    of::ionised_gas_mass_oiii_msun_with(&s, a[0], a[1], a[2]),
                    cw!(rm_agn_ionised_gas_mass_oiii_msun_with(&s; a[0], a[1], a[2])),
                    key,
                );
            }
            ("scalar", "max_velocity") => {
                same(
                    of::outflow_max_velocity_km_s(a[0], a[1]),
                    c!(rm_agn_outflow_max_velocity_km_s(a[0], a[1])),
                    "max",
                );
                same(
                    of::outflow_max_velocity_km_s_with(d, a[0], a[1]),
                    cw!(rm_agn_outflow_max_velocity_km_s_with(d; a[0], a[1])),
                    "max_with",
                );
            }
            ("scalar", "rate") => {
                let mut s = Settings::DEFAULT;
                s.set_fraction("outflow_geometry_factor", key.parse().unwrap(), 1)
                    .unwrap();
                same(
                    of::mass_outflow_rate_msun_yr(a[0], a[1], a[2]),
                    c!(rm_agn_mass_outflow_rate_msun_yr(a[0], a[1], a[2])),
                    "rate",
                );
                same(
                    of::mass_outflow_rate_msun_yr_with(&s, a[0], a[1], a[2]),
                    cw!(rm_agn_mass_outflow_rate_msun_yr_with(&s; a[0], a[1], a[2])),
                    "rate_with",
                );
            }
            ("scalar", "kinetic_power") => {
                same(
                    of::outflow_kinetic_power_erg_s(a[0], a[1], a[2]),
                    c!(rm_agn_outflow_kinetic_power_erg_s(a[0], a[1], a[2])),
                    "power",
                );
                same(
                    of::outflow_kinetic_power_erg_s_with(d, a[0], a[1], a[2]),
                    cw!(rm_agn_outflow_kinetic_power_erg_s_with(d; a[0], a[1], a[2])),
                    "power_with",
                );
            }
            ("scalar", "momentum_rate") => {
                same(
                    of::outflow_momentum_rate_dyn(a[0], a[1]),
                    c!(rm_agn_outflow_momentum_rate_dyn(a[0], a[1])),
                    "momentum",
                );
                same(
                    of::outflow_momentum_rate_dyn_with(d, a[0], a[1]),
                    cw!(rm_agn_outflow_momentum_rate_dyn_with(d; a[0], a[1])),
                    "momentum_with",
                );
            }
            ("profile", _) => {
                let (v, fl) = a.split_at(a.len() / 2);
                let want = of::profile_velocities(v, fl).unwrap();
                let mut o = zero_lv();
                let mut det = rm_agn_detail::new(-1);
                let st = unsafe {
                    rm_agn_profile_velocities(
                        v.as_ptr(),
                        v.len(),
                        fl.as_ptr(),
                        fl.len(),
                        &mut o,
                        &mut det,
                    )
                };
                assert_eq!(st, RM_AGN_OK);
                bits_eq(&c_lv(&o), &lv_array(&want));
            }
            ("gauss", _) => {
                let comps: Vec<rm_agn_gaussian_component> = a
                    .chunks(3)
                    .map(|t| rm_agn_gaussian_component {
                        flux: t[0],
                        velocity_km_s: t[1],
                        sigma_km_s: t[2],
                    })
                    .collect();
                let r: Vec<GaussianComponent> = a
                    .chunks(3)
                    .map(|t| GaussianComponent {
                        flux: t[0],
                        velocity_km_s: t[1],
                        sigma_km_s: t[2],
                    })
                    .collect();
                let want = of::gaussian_sum_velocities(&r).unwrap();
                let mut o = zero_lv();
                let mut det = rm_agn_detail::new(-1);
                let st = unsafe {
                    rm_agn_gaussian_sum_velocities(comps.as_ptr(), comps.len(), &mut o, &mut det)
                };
                assert_eq!(st, RM_AGN_OK);
                bits_eq(&c_lv(&o), &lv_array(&want));
            }
            _ => continue, // probit rows are not a public call of the C library
        }
        n += 1;
    }
    assert!(n >= 15, "{n}");

    let mut m = 0;
    for f in rows("lf") {
        let a = nums(&f[1]);
        match f[0].as_str() {
            "double_power_law_per_dex" => same(
                lf::double_power_law_per_dex(a[0], a[1], a[2], a[3], a[4]),
                c!(rm_agn_double_power_law_per_dex(
                    a[0], a[1], a[2], a[3], a[4]
                )),
                "dex",
            ),
            "double_power_law_per_mag" => same(
                lf::double_power_law_per_mag(a[0], a[1], a[2], a[3], a[4]),
                c!(rm_agn_double_power_law_per_mag(
                    a[0], a[1], a[2], a[3], a[4]
                )),
                "mag",
            ),
            "bolometric_lf_per_dex_mpc3" => {
                same(
                    lf::bolometric_lf_per_dex_mpc3(a[0], a[1]),
                    c!(rm_agn_bolometric_lf_per_dex_mpc3(a[0], a[1])),
                    "bol",
                );
                same(
                    lf::bolometric_lf_per_dex_mpc3_with(d, a[0], a[1]),
                    cw!(rm_agn_bolometric_lf_per_dex_mpc3_with(d; a[0], a[1])),
                    "bol_with",
                );
            }
            _ => {
                same(
                    lf::xray_lf_per_dex_mpc3(a[0], a[1]),
                    c!(rm_agn_xray_lf_per_dex_mpc3(a[0], a[1])),
                    "x",
                );
                same(
                    lf::xray_lf_per_dex_mpc3_with(d, a[0], a[1]),
                    cw!(rm_agn_xray_lf_per_dex_mpc3_with(d; a[0], a[1])),
                    "x_with",
                );
            }
        }
        m += 1;
    }
    assert!(m >= 20, "{m}");

    // The calls with no reference file: the same bits as Rust.
    let want = lf::double_power_law_mag_parameters(1e-6, 0.5, 2.5).unwrap();
    let mut p = rm_agn_mag_parameters {
        phi_star_per_mag: 0.0,
        alpha: 0.0,
        beta: 0.0,
    };
    let mut det = rm_agn_detail::new(-1);
    assert_eq!(
        unsafe { rm_agn_double_power_law_mag_parameters(1e-6, 0.5, 2.5, &mut p, &mut det) },
        RM_AGN_OK
    );
    bits_eq(
        &[p.phi_star_per_mag, p.alpha, p.beta],
        &[want.phi_star_per_mag, want.alpha, want.beta],
    );
    let vol = [1e6, 2e6, 5e5];
    let want = lf::one_over_va_density(&vol, 0.5).unwrap();
    let mut u = unsafe { core::mem::zeroed::<rm_agn_uncertain>() };
    assert_eq!(
        unsafe { rm_agn_one_over_va_density(vol.as_ptr(), 3, 0.5, &mut u, &mut det) },
        RM_AGN_OK
    );
    bits_eq(&[u.value, u.std_dev], &[want.value, want.std_dev]);
    let nodes = [0.0, 1.0];
    let vols = [1e6, 2e6];
    let rust = lf::binned_density(2, &nodes, &vols);
    let status =
        unsafe { rm_agn_binned_density(2, nodes.as_ptr(), 2, vols.as_ptr(), 2, &mut u, &mut det) };
    match rust {
        Ok(w) => {
            assert_eq!(status, RM_AGN_OK);
            bits_eq(&[u.value, u.std_dev], &[w.value, w.std_dev]);
        }
        Err(_) => assert_ne!(status, RM_AGN_OK),
    }
    for (rust, got) in [
        (
            lf::irac_agn_selected(1.0, 1.5, 3.0, 6.0),
            ci!(rm_agn_irac_agn_selected(1.0, 1.5, 3.0, 6.0)),
        ),
        (
            lf::irac_agn_selected(1.0, 1.0, 1.0, 1.0),
            ci!(rm_agn_irac_agn_selected(1.0, 1.0, 1.0, 1.0)),
        ),
    ] {
        assert_eq!((got.0, got.1), (RM_AGN_OK, i32::from(rust.unwrap())));
    }
    let w = lf::irac_agn_selected_with(d, 1.0, 1.5, 3.0, 6.0).unwrap();
    assert_eq!(
        cwi!(rm_agn_irac_agn_selected_with(d; 1.0, 1.5, 3.0, 6.0)),
        (RM_AGN_OK, i32::from(w))
    );
}

#[test]
fn each_function_gives_a_status_for_an_invalid_input() {
    let nan = f64::NAN;
    let s = &Settings::DEFAULT;
    let bad: Vec<(&str, i32)> = vec![
        ("host", ck!(rm_agn_host_log_mass_msun("kh13_msigma"; nan)).0),
        ("host key", ck!(rm_agn_host_log_mass_msun("nope"; 100.0)).0),
        (
            "fixed v",
            c!(rm_agn_log_mass_msun_from_velocity_dispersion(nan)).0,
        ),
        ("fixed m", c!(rm_agn_log_mass_msun_from_bulge_mass(nan)).0),
        (
            "fixed k",
            c!(rm_agn_log_mass_msun_from_bulge_luminosity_k(nan)).0,
        ),
        (
            "fixed lv",
            c!(rm_agn_log_mass_msun_from_bulge_luminosity_v(nan)).0,
        ),
        ("fixed s", c!(rm_agn_log_mass_msun_from_stellar_mass(nan)).0),
        (
            "radius",
            c!(rm_agn_sphere_of_influence_radius_pc(nan, 200.0)).0,
        ),
        (
            "radius_with",
            cw!(rm_agn_sphere_of_influence_radius_pc_with(s; 1e8, nan)).0,
        ),
        (
            "angle",
            c!(rm_agn_sphere_of_influence_angle_arcsec(nan, 200.0, 10.0)).0,
        ),
        (
            "angle_with",
            cw!(rm_agn_sphere_of_influence_angle_arcsec_with(s; 1e8, 200.0, nan)).0,
        ),
        (
            "log_ratio",
            ck!(rm_agn_demarcation_log_ratio("ka03_sf_nii"; nan)).0,
        ),
        (
            "log_ratio key",
            ck!(rm_agn_demarcation_log_ratio("nope"; -1.0)).0,
        ),
        (
            "excess",
            ck!(rm_agn_demarcation_excess_dex("ka03_sf_nii"; -1.0, nan)).0,
        ),
        (
            "excess key",
            ck!(rm_agn_demarcation_excess_dex("nope"; -1.0, 0.0)).0,
        ),
        ("nii", ci!(rm_agn_nii_class(nan, 0.0)).0),
        ("nii_with", cwi!(rm_agn_nii_class_with(s; 0.0, nan)).0),
        ("sii", ci!(rm_agn_sii_class(nan, 0.0)).0),
        ("sii_with", cwi!(rm_agn_sii_class_with(s; 0.0, nan)).0),
        ("oi", ci!(rm_agn_oi_class(nan, 0.0)).0),
        ("oi_with", cwi!(rm_agn_oi_class_with(s; 0.0, nan)).0),
        ("combined", ci!(rm_agn_combined_class(nan, 0.0, 0.0, 0.0)).0),
        (
            "combined_with",
            cwi!(rm_agn_combined_class_with(s; 0.0, 0.0, 0.0, nan)).0,
        ),
        (
            "density",
            c!(rm_agn_electron_density_cm3(RM_AGN_DOUBLET_SII, nan)).0,
        ),
        ("density enum", c!(rm_agn_electron_density_cm3(9, 1.0)).0),
        (
            "density_with",
            cw!(rm_agn_electron_density_cm3_with(s; RM_AGN_DOUBLET_OII, nan)).0,
        ),
        (
            "density_with enum",
            cw!(rm_agn_electron_density_cm3_with(s; -1, 1.0)).0,
        ),
        ("temperature", c!(rm_agn_electron_temperature_oiii_k(nan)).0),
        (
            "temperature_with",
            cw!(rm_agn_electron_temperature_oiii_k_with(s; nan)).0,
        ),
        ("max", c!(rm_agn_outflow_max_velocity_km_s(nan, 100.0)).0),
        (
            "max_with",
            cw!(rm_agn_outflow_max_velocity_km_s_with(s; 1.0, nan)).0,
        ),
        (
            "balmer",
            c!(rm_agn_ionised_gas_mass_balmer_msun(
                RM_AGN_GAS_LINE_HBETA,
                nan,
                100.0
            ))
            .0,
        ),
        (
            "balmer enum",
            c!(rm_agn_ionised_gas_mass_balmer_msun(7, 1e43, 100.0)).0,
        ),
        (
            "balmer_with",
            cw!(rm_agn_ionised_gas_mass_balmer_msun_with(s; 0, 1e43, nan)).0,
        ),
        (
            "oiii",
            c!(rm_agn_ionised_gas_mass_oiii_msun(nan, 100.0, 0.0)).0,
        ),
        (
            "oiii_with",
            cw!(rm_agn_ionised_gas_mass_oiii_msun_with(s; 1e43, 100.0, nan)).0,
        ),
        (
            "rate",
            c!(rm_agn_mass_outflow_rate_msun_yr(nan, 100.0, 1.0)).0,
        ),
        (
            "rate_with",
            cw!(rm_agn_mass_outflow_rate_msun_yr_with(s; 1e9, 100.0, nan)).0,
        ),
        (
            "power",
            c!(rm_agn_outflow_kinetic_power_erg_s(nan, 100.0, 10.0)).0,
        ),
        (
            "power_with",
            cw!(rm_agn_outflow_kinetic_power_erg_s_with(s; 1.0, 100.0, nan)).0,
        ),
        (
            "momentum",
            c!(rm_agn_outflow_momentum_rate_dyn(nan, 100.0)).0,
        ),
        (
            "momentum_with",
            cw!(rm_agn_outflow_momentum_rate_dyn_with(s; 1.0, nan)).0,
        ),
        (
            "dex",
            c!(rm_agn_double_power_law_per_dex(nan, 44.0, 1e-6, 0.5, 2.5)).0,
        ),
        (
            "mag",
            c!(rm_agn_double_power_law_per_mag(
                -24.0, -26.0, 1e-6, nan, -3.0
            ))
            .0,
        ),
        ("bol", c!(rm_agn_bolometric_lf_per_dex_mpc3(nan, 1.0)).0),
        (
            "bol_with",
            cw!(rm_agn_bolometric_lf_per_dex_mpc3_with(s; 45.0, nan)).0,
        ),
        ("xlf", c!(rm_agn_xray_lf_per_dex_mpc3(nan, 1.0)).0),
        (
            "xlf_with",
            cw!(rm_agn_xray_lf_per_dex_mpc3_with(s; 43.0, nan)).0,
        ),
        ("irac", ci!(rm_agn_irac_agn_selected(nan, 1.0, 1.0, 1.0)).0),
        (
            "irac_with",
            cwi!(rm_agn_irac_agn_selected_with(s; 1.0, 1.0, 1.0, nan)).0,
        ),
    ];
    for (name, status) in &bad {
        assert_ne!(*status, RM_AGN_OK, "{name}");
    }
    assert_eq!(
        ck!(rm_agn_host_log_mass_msun("nope"; 100.0)).0,
        RM_AGN_CONFIG_UNKNOWN_SET
    );
    assert_eq!(
        ck!(rm_agn_demarcation_log_ratio("nope"; -1.0)).0,
        RM_AGN_CONFIG_UNKNOWN_SET
    );
    assert_eq!(
        c!(rm_agn_electron_density_cm3(9, 1.0)).0,
        RM_AGN_OUT_OF_RANGE
    );

    // Slices, structs and a null settings block.
    let mut det = rm_agn_detail::new(-1);
    let mut o = zero_lv();
    let v = [-1.0, 0.0, 1.0];
    let f2 = [1.0, 2.0];
    unsafe {
        assert_ne!(
            rm_agn_profile_velocities(v.as_ptr(), 3, f2.as_ptr(), 2, &mut o, &mut det),
            RM_AGN_OK
        );
        assert_eq!(
            rm_agn_profile_velocities(ptr::null(), 3, f2.as_ptr(), 3, &mut o, &mut det),
            RM_AGN_NULL_POINTER
        );
        assert_eq!(
            rm_agn_profile_velocities(v.as_ptr(), 3, v.as_ptr(), 3, ptr::null_mut(), &mut det),
            RM_AGN_NULL_POINTER
        );
        assert_ne!(
            rm_agn_gaussian_sum_velocities(ptr::null(), 0, &mut o, &mut det),
            RM_AGN_OK
        );
        let g = rm_agn_gaussian_component {
            flux: -1.0,
            velocity_km_s: 0.0,
            sigma_km_s: 10.0,
        };
        assert_ne!(
            rm_agn_gaussian_sum_velocities(&g, 1, &mut o, &mut det),
            RM_AGN_OK
        );
        let many = vec![
            rm_agn_gaussian_component {
                flux: 1.0,
                velocity_km_s: 0.0,
                sigma_km_s: 10.0
            };
            65
        ];
        assert_eq!(
            rm_agn_gaussian_sum_velocities(many.as_ptr(), many.len(), &mut o, &mut det),
            RM_AGN_OUT_OF_RANGE
        );
        let mut u = core::mem::zeroed::<rm_agn_uncertain>();
        assert_ne!(
            rm_agn_one_over_va_density(ptr::null(), 0, 0.5, &mut u, &mut det),
            RM_AGN_OK
        );
        assert_ne!(
            rm_agn_one_over_va_density(v.as_ptr(), 3, nan_value(), &mut u, &mut det),
            RM_AGN_OK
        );
        assert_ne!(
            rm_agn_binned_density(1, v.as_ptr(), 3, f2.as_ptr(), 2, &mut u, &mut det),
            RM_AGN_OK
        );
        let mut p = rm_agn_mag_parameters {
            phi_star_per_mag: 0.0,
            alpha: 0.0,
            beta: 0.0,
        };
        assert_ne!(
            rm_agn_double_power_law_mag_parameters(nan_value(), 0.5, 2.5, &mut p, &mut det),
            RM_AGN_OK
        );
    }
    assert_eq!(
        run(|o, d| unsafe { rm_agn_outflow_max_velocity_km_s_with(ptr::null(), 1.0, 2.0, o, d) }).0,
        RM_AGN_NULL_POINTER
    );
    assert_eq!(
        run_int(|o, d| unsafe { rm_agn_nii_class_with(ptr::null(), 1.0, 2.0, o, d) }).0,
        RM_AGN_NULL_POINTER
    );
}

fn nan_value() -> f64 {
    f64::NAN
}

#[test]
fn a_changed_setting_changes_a_with_result_as_in_rust() {
    // Geometry factor of the mass outflow rate, set through the C settings calls.
    let mut c_block = Box::new(Settings::DEFAULT);
    let at = ptr::from_mut(&mut *c_block).cast::<c_void>();
    let c_rate = |at: *mut c_void| {
        run(|o, d| unsafe { rm_agn_mass_outflow_rate_msun_yr_with(at, 2.5e9, 900.0, 2.2, o, d) })
    };
    let (_, default_value) = c_rate(at);
    let key = "outflow_geometry_factor";
    unsafe {
        assert_eq!(
            rm_agn_settings_set_fraction(at, key.as_ptr().cast(), key.len(), 1, 1, ptr::null_mut()),
            RM_AGN_OK
        );
    }
    let mut r = Settings::DEFAULT;
    r.set_fraction(key, 1, 1).unwrap();
    let (status, changed) = c_rate(at);
    assert_eq!(status, RM_AGN_OK);
    assert_ne!(changed, default_value, "the setting changes the result");
    let want = of::mass_outflow_rate_msun_yr_with(&r, 2.5e9, 900.0, 2.2).unwrap();
    assert_eq!(changed.to_bits(), want.to_bits());

    // A named set changes the gas mass as in Rust.
    let mut c_block = Box::new(Settings::DEFAULT);
    let at = ptr::from_mut(&mut *c_block).cast::<c_void>();
    let (field, set) = ("gas_mass_hbeta", "fiore17_mass_hbeta");
    unsafe {
        assert_eq!(
            rm_agn_settings_set_named(
                at,
                field.as_ptr().cast(),
                field.len(),
                set.as_ptr().cast(),
                set.len(),
                ptr::null_mut()
            ),
            RM_AGN_OK
        );
    }
    let mut r = Settings::DEFAULT;
    r.set_named(field, set).unwrap();
    let got = run(|o, d| unsafe {
        rm_agn_ionised_gas_mass_balmer_msun_with(at, RM_AGN_GAS_LINE_HBETA, 3.2e43, 350.0, o, d)
    });
    let default = c!(rm_agn_ionised_gas_mass_balmer_msun(
        RM_AGN_GAS_LINE_HBETA,
        3.2e43,
        350.0
    ));
    assert_ne!(got.1, default.1);
    same(
        of::ionised_gas_mass_balmer_msun_with(&r, GasMassLine::Hbeta, 3.2e43, 350.0),
        got,
        "named set",
    );
}

#[test]
fn every_public_function_of_the_modules_has_an_export_or_a_reason() {
    // Forms that this crate version does not export, with the reason. A form not in this list must have an
    // export in the header.
    let left_out_suffixes = [
        (
            "_u",
            "the call with measured inputs goes in a later task of the C library",
        ),
        (
            "_propagate",
            "the call with covariance goes in a later task of the C library",
        ),
        (
            "_budget",
            "the call with the uncertainty budget goes in a later task of the C library",
        ),
    ];
    let header = fs::read_to_string(format!(
        "{}/include/ricemath_agn.h",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut exported = 0;
    for module in ["scaling", "diagnostics", "outflow", "lf"] {
        let src = fs::read_to_string(format!("{}/../src/{module}.rs", env!("CARGO_MANIFEST_DIR")))
            .unwrap();
        for line in src.lines() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name = rest.split(['(', '<']).next().unwrap();
            if left_out_suffixes.iter().any(|(s, _)| name.ends_with(s)) {
                continue;
            }
            assert!(
                header.contains(&format!(" rm_agn_{name}(")),
                "{module}::{name} has no export and no reason"
            );
            exported += 1;
        }
    }
    assert!(exported >= 40, "{exported}");
}
