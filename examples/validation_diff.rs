//! Prints the largest relative difference between the library value and the reference value of
//! each function that has rows in `tests/data`. Used by `tools/validation_report.py`.
//! Run from the crate folder: `cargo run --example validation_diff`.

use ricemath_agn::{Measured, Settings, bolometric, eddington as ed, radio, virial, xray};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;

type Fail = Box<dyn core::error::Error>;

/// Element `i` or an error.
fn at<T: Copy>(v: &[T], i: usize) -> Result<T, Fail> {
    v.get(i)
        .copied()
        .ok_or_else(|| "a row has too few fields".into())
}

fn numbers(text: &str) -> Result<Vec<f64>, Fail> {
    text.split(';')
        .map(|t| t.parse::<f64>().map_err(Into::into))
        .collect()
}

fn eddington_settings(text: &str) -> Result<Settings, Fail> {
    let v = numbers(text)?;
    let mut s = Settings::DEFAULT;
    s.electron_mean_molecular_weight =
        Measured::new(at(&v, 0)?, 0.1).map_err(|e| format!("{e:?}"))?;
    s.radiative_efficiency = Measured::new(at(&v, 1)?, 0.02).map_err(|e| format!("{e:?}"))?;
    s.eddington_rate_efficiency = Measured::new(at(&v, 2)?, 0.03).map_err(|e| format!("{e:?}"))?;
    Ok(s)
}

fn eddington_value(name: &str, s: &Settings, v: &[f64]) -> Result<Option<f64>, Fail> {
    let x = |i: usize| at(v, i);
    let r = match name {
        "eddington_luminosity_erg_s" => ed::eddington_luminosity_erg_s_with(s, x(0)?),
        "eddington_luminosity_opacity_erg_s" => {
            ed::eddington_luminosity_opacity_erg_s_with(s, x(0)?, x(1)?)
        }
        "electron_scattering_opacity_cm2_g" => ed::electron_scattering_opacity_cm2_g_with(s, x(0)?),
        "eddington_ratio" => ed::eddington_ratio_with(s, x(0)?, x(1)?),
        "accretion_rate_msun_yr" => ed::accretion_rate_msun_yr_with(s, x(0)?),
        "eddington_accretion_rate_msun_yr" => ed::eddington_accretion_rate_msun_yr_with(s, x(0)?),
        "salpeter_time_yr" => ed::salpeter_time_yr_with(s, x(0)?),
        "mass_after_growth_msun" => ed::mass_after_growth_msun_with(s, x(0)?, x(1)?, x(2)?),
        _ => return Ok(None),
    };
    Ok(Some(r.map_err(|e| format!("{e:?}"))?))
}

fn default_value(name: &str, v: &[f64]) -> Result<Option<f64>, Fail> {
    let a = |i: usize| at(v, i);
    let r = match name {
        "alpha_ox" => bolometric::alpha_ox(a(0)?, a(1)?),
        "virial_product_msun" => virial::virial_product_msun(a(0)?, a(1)?),
        "power_law_band_ratio" => xray::power_law_band_ratio(a(0)?, a(1)?, a(2)?, a(3)?, a(4)?),
        "radio_luminosity_w_hz" => radio::radio_luminosity_w_hz(a(0)?, a(1)?, a(2)?, a(3)?),
        "xray_luminosity_erg_s" => xray::xray_luminosity_erg_s(a(0)?, a(1)?, a(2)?, a(3)?),
        _ => return Ok(None),
    };
    Ok(Some(r.map_err(|e| format!("{e:?}"))?))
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

fn rows(file: &str) -> Result<Vec<Vec<String>>, Fail> {
    let path = format!("{}/tests/data/{file}.tsv", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(path)?;
    Ok(text
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

fn field(row: &[String], i: usize) -> Result<&str, Fail> {
    row.get(i)
        .map(String::as_str)
        .ok_or_else(|| "a row has too few fields".into())
}

fn main() -> Result<(), Fail> {
    let mut worst = BTreeMap::new();
    for row in rows("eddington")? {
        let s = eddington_settings(field(&row, 2)?)?;
        let name = field(&row, 1)?;
        if let Some(got) = eddington_value(name, &s, &numbers(field(&row, 3)?)?)? {
            note(&mut worst, name, got, field(&row, 4)?.parse()?);
        }
    }
    for file in ["bolometric", "virial", "xray_radio"] {
        for row in rows(file)? {
            let name = field(&row, 0)?;
            if field(&row, 1)? != "-" {
                continue;
            }
            if let Some(got) = default_value(name, &numbers(field(&row, 2)?)?)? {
                note(&mut worst, name, got, field(&row, 3)?.parse()?);
            }
        }
    }
    let mut out = std::io::stdout().lock();
    for (name, diff) in &worst {
        writeln!(out, "{name}\t{diff:.1e}")?;
    }
    Ok(())
}
