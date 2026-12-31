//! Prints the largest relative difference between the library value and the reference value of
//! each function that has rows in `tests/data`. Used by `tools/validation_report.py`.
//! Run from the crate folder: `cargo run --example validation_diff`.
use ricemath_agn::{Error, Measured, Settings, bolometric, eddington as ed, radio, virial, xray};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;

type Fail = Box<dyn core::error::Error>;

/// Element `i` or an error.
fn at<T: Copy>(v: &[T], i: usize) -> Result<T, Fail> {
    v.get(i).copied().ok_or_else(|| "a row has too few fields".into())
}

fn eddington_settings(text: &str) -> Result<Settings, Fail> {
    let v = numbers(text)?;
    let mut s = Settings::DEFAULT;
    s.electron_mean_molecular_weight = Measured::new(at(&v, 0)?, 0.1)?;
    s.radiative_efficiency = Measured::new(at(&v, 1)?, 0.02)?;
    s.eddington_rate_efficiency = Measured::new(at(&v, 2)?, 0.03)?;
    Ok(s)
}

fn eddington_value(name: &str, s: &Settings, v: &[f64]) -> Result<Option<f64>, Fail> {
    let x = |i: usize| at(v, i);
    let r: Result<f64, Error> = match name {
        "eddington_luminosity_erg_s" => ed::eddington_luminosity_erg_s_with(s, x[0]),
        "eddington_luminosity_opacity_erg_s" => {
            ed::eddington_luminosity_opacity_erg_s_with(s, x[0], x[1])
        }
        "electron_scattering_opacity_cm2_g" => ed::electron_scattering_opacity_cm2_g_with(s, x[0]),
        "eddington_ratio" => ed::eddington_ratio_with(s, x[0], x[1]),
        "accretion_rate_msun_yr" => ed::accretion_rate_msun_yr_with(s, x[0]),
        "eddington_accretion_rate_msun_yr" => ed::eddington_accretion_rate_msun_yr_with(s, x[0]),
        "salpeter_time_yr" => ed::salpeter_time_yr_with(s, x[0]),
        "mass_after_growth_msun" => ed::mass_after_growth_msun_with(s, x(0)?, x(1)?, x(2)?),
        _ => return Ok(None),
    };
    Ok(Some(r?))
}

fn default_value(name: &str, a: &[f64]) -> Option<Result<f64, Error>> {
    Some(match name {
        "alpha_ox" => bolometric::alpha_ox(a[0], a[1]),
        "virial_product_msun" => virial::virial_product_msun(a[0], a[1]),
        "power_law_band_ratio" => xray::power_law_band_ratio(a[0], a[1], a[2], a[3], a[4]),
        "radio_luminosity_w_hz" => radio::radio_luminosity_w_hz(a[0], a[1], a[2], a[3]),
        "xray_luminosity_erg_s" => xray::xray_luminosity_erg_s(a[0], a[1], a[2], a[3]),
        _ => return None,
    })
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(';').map(|t| t.parse().unwrap()).collect()
}

fn note(worst: &mut BTreeMap<String, f64>, name: &str, got: f64, want: f64) {
    let diff = if want == 0.0 {
        got.abs()
    } else {
        ((got - want) / want).abs()
    };
    let entry = worst.entry(name.to_string()).or_insert(0.0);
    if diff > *entry {
        *entry = diff;
    }
}

fn read(path: &str) -> String {
    fs::read_to_string(format!(
        "{}/tests/data/{path}.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn main() {
    let mut worst = BTreeMap::new();
    for line in read("eddington").lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let s = eddington_settings(f[2]);
        let want: f64 = f[4].parse().unwrap();
        if let Some(got) = eddington_value(f[1], &s, &numbers(f[3])) {
            note(&mut worst, f[1], got.unwrap(), want);
        }
    }
    for file in ["bolometric", "virial", "xray_radio"] {
        for line in read(file).lines().skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            if f[1] != "-" {
                continue;
            }
            let want: f64 = f[3].parse().unwrap();
            if let Some(got) = default_value(f[0], &numbers(f[2])) {
                note(&mut worst, f[0], got.unwrap(), want);
            }
        }
    }
    for (name, diff) in &worst {
        println!("{name}\t{diff:.1e}");
    }
}
