//! Benchmark of the batch calls: a loop over the plain function, the batch call with the scalar kernel and,
//! where the build has one, the batch call with the SIMD kernel. No dependency. Run:
//! `cargo bench --offline --locked --features simd --bench batch`
//! Each line of the output is `| call | n | loop ns/el | scalar ns/el | simd ns/el |`.
#![expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]

use core::hint::black_box;
use std::time::Instant;

use ricemath_agn::Settings;
use ricemath_agn::batch::{self, batch_kernel, force_scalar_kernel};
use ricemath_agn::bolometric::{ContinuumBand, bolometric_luminosity_continuum_erg_s_with};
use ricemath_agn::diagnostics::{self, EmissionLineClass};
use ricemath_agn::eddington::eddington_ratio_with;
use ricemath_agn::lf;
use ricemath_agn::virial::{self, BroadLine};

const SIZES: [usize; 3] = [64, 1_000, 100_000];

/// A `usize` as `f64` (the sizes here are small).
fn to_f64(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

/// A column of `n` values from `lo` to `hi`.
fn column(n: usize, lo: f64, hi: f64) -> Vec<f64> {
    (0..n)
        .map(|i| lo + (hi - lo) * (to_f64(i) + 0.5) / to_f64(n))
        .collect()
}

/// Nanoseconds for one element: the best of several timed runs of `work`.
fn time(n: usize, mut work: impl FnMut()) -> f64 {
    let reps = (300_000 / n).max(3);
    let mut best = f64::MAX;
    for _ in 0..3 {
        let start = Instant::now();
        for _ in 0..reps {
            work();
        }
        let ns = start.elapsed().as_secs_f64() * 1.0e9 / to_f64(reps * n);
        best = best.min(ns);
    }
    best
}

/// Print one row. `plain` is the loop, `batch` the batch call.
fn row(name: &str, simd: bool, n: usize, mut plain: impl FnMut(), mut batch: impl FnMut()) {
    let t_loop = time(n, &mut plain);
    force_scalar_kernel(true);
    let t_scalar = time(n, &mut batch);
    force_scalar_kernel(false);
    let t_simd = if simd && batch_kernel() != "scalar" {
        format!("{:.2}", time(n, &mut batch))
    } else {
        "-".to_string()
    };
    println!("| {name} | {n} | {t_loop:.2} | {t_scalar:.2} | {t_simd} |");
}

/// Rows of the virial masses for `n` elements.
fn group_a(n: usize) {
    let s = Settings::DEFAULT;
    let width = column(n, 1000.0, 10000.0);
    let lum_p = column(n, 1.0e43, 1.0e46);
    let mut out = vec![0.0; n];
    let mut lo = vec![0.0; n];

    row(
        "virial_log_mass_msun_batch",
        false,
        n,
        || {
            for i in 0..n {
                lo[i] = virial::virial_log_mass_msun(&s.virial_hbeta, width[i], lum_p[i]).unwrap();
                black_box(&lo);
            }
        },
        || {
            batch::virial_log_mass_msun_batch(&s.virial_hbeta, &width, &lum_p, &mut out).unwrap();
            black_box(&out);
        },
    );
    row(
        "single_epoch_log_mass_msun_batch",
        false,
        n,
        || {
            for i in 0..n {
                lo[i] = virial::single_epoch_log_mass_msun_with(
                    &s,
                    BroadLine::HBeta,
                    width[i],
                    lum_p[i],
                )
                .unwrap();
                black_box(&lo);
            }
        },
        || {
            batch::single_epoch_log_mass_msun_batch(&s, BroadLine::HBeta, &width, &lum_p, &mut out)
                .unwrap();
            black_box(&out);
        },
    );
}

/// Rows of the Eddington ratio and the bolometric luminosity for `n` elements.
fn group_b(n: usize) {
    let s = Settings::DEFAULT;
    let lum = column(n, 1.0e43, 1.0e47);
    let mass = column(n, 1.0e6, 1.0e10);
    let mut out = vec![0.0; n];
    let mut lo = vec![0.0; n];

    row(
        "eddington_ratio_batch",
        true,
        n,
        || {
            for i in 0..n {
                lo[i] = eddington_ratio_with(&s, lum[i], mass[i]).unwrap();
                black_box(&lo);
            }
        },
        || {
            batch::eddington_ratio_batch(&s, &lum, &mass, &mut out).unwrap();
            black_box(&out);
        },
    );
    let band = ContinuumBand::Angstrom5100;
    row(
        "bolometric_luminosity_continuum_erg_s_batch",
        true,
        n,
        || {
            for i in 0..n {
                lo[i] = bolometric_luminosity_continuum_erg_s_with(&s, band, lum[i]).unwrap();
                black_box(&lo);
            }
        },
        || {
            batch::bolometric_luminosity_continuum_erg_s_batch(&s, band, &lum, &mut out).unwrap();
            black_box(&out);
        },
    );
}

/// Rows of the three diagrams for `n` elements.
fn group_c(n: usize) {
    let s = Settings::DEFAULT;
    let log_a = column(n, -1.0, 0.5);
    let log_b = column(n, -0.5, 1.0);
    let mut class = vec![None::<EmissionLineClass>; n];
    let mut lc = vec![None::<EmissionLineClass>; n];

    row(
        "nii_class_batch",
        true,
        n,
        || {
            for i in 0..n {
                lc[i] = Some(diagnostics::nii_class_with(&s, log_a[i], log_b[i]).unwrap());
                black_box(&lc);
            }
        },
        || {
            batch::nii_class_batch(&s, &log_a, &log_b, &mut class).unwrap();
            black_box(&class);
        },
    );
    row(
        "sii_class_batch",
        true,
        n,
        || {
            for i in 0..n {
                lc[i] = Some(diagnostics::sii_class_with(&s, log_a[i], log_b[i]).unwrap());
                black_box(&lc);
            }
        },
        || {
            batch::sii_class_batch(&s, &log_a, &log_b, &mut class).unwrap();
            black_box(&class);
        },
    );
    row(
        "oi_class_batch",
        true,
        n,
        || {
            for i in 0..n {
                lc[i] = Some(diagnostics::oi_class_with(&s, log_a[i], log_b[i]).unwrap());
                black_box(&lc);
            }
        },
        || {
            batch::oi_class_batch(&s, &log_a, &log_b, &mut class).unwrap();
            black_box(&class);
        },
    );
}

/// Rows of the luminosity functions for `n` elements.
fn group_d(n: usize) {
    let s = Settings::DEFAULT;
    let log_l = column(n, 44.0, 47.0);
    let z = column(n, 0.1, 4.0);
    let mag = column(n, -29.0, -20.0);
    let mut out = vec![0.0; n];
    let mut lo = vec![0.0; n];

    row(
        "double_power_law_per_dex_batch",
        false,
        n,
        || {
            for i in 0..n {
                lo[i] = lf::double_power_law_per_dex(log_l[i], 45.5, 1.0e-6, 0.5, 2.0).unwrap();
                black_box(&lo);
            }
        },
        || {
            batch::double_power_law_per_dex_batch(&log_l, 45.5, 1.0e-6, 0.5, 2.0, &mut out)
                .unwrap();
            black_box(&out);
        },
    );
    row(
        "double_power_law_per_mag_batch",
        false,
        n,
        || {
            for i in 0..n {
                lo[i] = lf::double_power_law_per_mag(mag[i], -25.0, 1.0e-6, 1.5, 3.5).unwrap();
                black_box(&lo);
            }
        },
        || {
            batch::double_power_law_per_mag_batch(&mag, -25.0, 1.0e-6, 1.5, 3.5, &mut out).unwrap();
            black_box(&out);
        },
    );
    row(
        "bolometric_lf_per_dex_mpc3_batch",
        false,
        n,
        || {
            for i in 0..n {
                lo[i] = lf::bolometric_lf_per_dex_mpc3_with(&s, log_l[i], z[i]).unwrap();
                black_box(&lo);
            }
        },
        || {
            batch::bolometric_lf_per_dex_mpc3_batch(&s, &log_l, &z, &mut out).unwrap();
            black_box(&out);
        },
    );
}

fn main() {
    println!("kernel: {}", batch_kernel());
    println!(
        "| Batch call | Elements | Loop ns/element | Scalar batch ns/element | SIMD batch ns/element |"
    );
    println!("|---|---|---|---|---|");
    for n in SIZES {
        group_a(n);
        group_b(n);
        group_c(n);
        group_d(n);
    }
}
