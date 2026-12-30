//! Compares the data files of spec/ with the code, and runs each config case.
#![expect(
    clippy::many_single_char_names,
    reason = "numeric code: the form of the formula"
)]

use ricemath_agn::settings::named_set_value;
use ricemath_agn::{ConfigErrorKind, Settings};
use std::fs;

fn rows(path: &str) -> Vec<Vec<String>> {
    let text = fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

#[test]
fn constants_equal_their_lines() {
    let data = rows("spec/constants.tsv");
    assert_eq!(data.len(), 17);
    for r in &data {
        let m = named_set_value(&r[0], &r[1]).unwrap_or_else(|| panic!("missing {}", r[1]));
        assert_eq!(m.value(), r[2].parse::<f64>().unwrap(), "value of {}", r[1]);
        assert_eq!(m.std_dev(), r[3].parse::<f64>().unwrap(), "sd of {}", r[1]);
        let g = Settings::DEFAULT
            .get(&format!("constants.{}", r[1]))
            .unwrap();
        assert_eq!(g, m);
    }
    let c = Settings::DEFAULT.constants;
    assert_eq!(c.key, "codata2022_iau2015");
    assert!(Settings::DEFAULT.validate().is_ok());
}

#[test]
fn settings_lines_equal_the_info() {
    let data = rows("spec/settings.tsv");
    let info = Settings::info();
    assert_eq!(data.len(), info.len());
    for (r, i) in data.iter().zip(info) {
        assert_eq!(r[0], i.key);
        assert_eq!(r[9], i.text);
        if r[1] == "set" {
            let d = Settings::DEFAULT;
            let key = match r[0].as_str() {
                "thin_disc_rate" => d.thin_disc_rate.key,
                "thin_disc_dimensionless_rate" => d.thin_disc_dimensionless_rate.key,
                "virial_hbeta" => d.virial_hbeta.key,
                "virial_mgii" => d.virial_mgii.key,
                "virial_civ" => d.virial_civ.key,
                "virial_halpha" => d.virial_halpha.key,
                "radius_luminosity_hbeta" => d.radius_luminosity_hbeta.key,
                "scaling_velocity_dispersion" => d.scaling_velocity_dispersion.key,
                "scaling_bulge_mass" => d.scaling_bulge_mass.key,
                "scaling_bulge_luminosity_k" => d.scaling_bulge_luminosity_k.key,
                "scaling_bulge_luminosity_v" => d.scaling_bulge_luminosity_v.key,
                "scaling_stellar_mass" => d.scaling_stellar_mass.key,
                "power_law_correction" => d.power_law_correction.key,
                "xray_correction_from_bol" => d.xray_correction_from_bol.key,
                "xray_correction_from_x" => d.xray_correction_from_x.key,
                "continuum_corrections" => d.continuum_corrections.key,
                "constant_correction" => d.constant_correction.key,
                "lx_luv" => d.lx_luv.key,
                "alpha_ox_luv" => d.alpha_ox_luv.key,
                "xray_mir" => d.xray_mir.key,
                "cavity_power_radio" => d.cavity_power_radio.key,
                "fundamental_plane_radio" => d.fundamental_plane_radio.key,
                "fundamental_plane_mass" => d.fundamental_plane_mass.key,
                "nii_star_forming_limit" => d.nii_star_forming_limit.key,
                "nii_maximum_starburst" => d.nii_maximum_starburst.key,
                "nii_seyfert_liner" => d.nii_seyfert_liner.key,
                "sii_maximum_starburst" => d.sii_maximum_starburst.key,
                "sii_seyfert_liner" => d.sii_seyfert_liner.key,
                "oi_maximum_starburst" => d.oi_maximum_starburst.key,
                "oi_seyfert_liner" => d.oi_seyfert_liner.key,
                "density_sii" => d.density_sii.key,
                "density_oii" => d.density_oii.key,
                "temperature_oiii" => d.temperature_oiii.key,
                "bolometric_lf" => d.bolometric_lf.key,
                "xray_lf" => d.xray_lf.key,
                "irac_wedge" => d.irac_wedge.key,
                "gas_mass_hbeta" => d.gas_mass_hbeta.key,
                "gas_mass_halpha" => d.gas_mass_halpha.key,
                "gas_mass_oiii" => d.gas_mass_oiii.key,
                _ => d.constants.key,
            };
            assert_eq!(r[2], key);
        } else {
            let d = Settings::DEFAULT.get(&r[0]).unwrap();
            let (n, m) = r[2].split_once('/').unwrap_or((&r[2], "1"));
            assert_eq!(
                d.value(),
                n.parse::<f64>().unwrap() / m.parse::<f64>().unwrap(),
                "{}",
                r[0]
            );
            assert_eq!(d.std_dev(), r[3].parse::<f64>().unwrap(), "sd of {}", r[0]);
        }
    }
}

#[test]
fn shipped_lines_equal_the_sets() {
    use ricemath_agn::settings::named_set_value;
    let data = rows("spec/calibrations/shipped.tsv");
    assert_eq!(
        data.len(),
        10 + 9 * 8
            + 2 * 6
            + 30
            + 20
            + 3 * 5
            + 2 * 7
            + 19 * 8
            + 4 * 6
            + 3 * 5
            + 2 * 6
            + 8
            + 7 * 8
            + 13
            + 16
            + 6
            + 6 * 8 // shen24: 3 single-epoch and 3 radius-luminosity sets, 8 lines each
    );
    for r in &data {
        let (n, m) = r[2].split_once('/').unwrap_or((&r[2], "1"));
        let want = n.parse::<f64>().unwrap() / m.parse::<f64>().unwrap();
        let got = named_set_value(&r[0], &r[1]).unwrap();
        assert_eq!(got.value(), want, "{}", r[1]);
        assert_eq!(got.std_dev(), r[3].parse::<f64>().unwrap());
    }
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

fn kind_of(name: &str) -> ConfigErrorKind {
    match name {
        "UnknownKey" => ConfigErrorKind::UnknownKey,
        "UnknownSet" => ConfigErrorKind::UnknownSet,
        "BadNumber" => ConfigErrorKind::BadNumber,
        "OutOfRange" => ConfigErrorKind::OutOfRange,
        "NegativeStdDev" => ConfigErrorKind::NegativeStdDev,
        "BadSyntax" => ConfigErrorKind::BadSyntax,
        "TooDeep" => ConfigErrorKind::TooDeep,
        "DuplicateKey" => ConfigErrorKind::DuplicateKey,
        "DuplicateSection" => ConfigErrorKind::DuplicateSection,
        "NotSupported" => ConfigErrorKind::NotSupported,
        other => panic!("unknown kind {other}"),
    }
}

#[test]
fn each_config_case_gives_its_result() {
    let text = fs::read_to_string(format!(
        "{}/spec/config_cases.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut n = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (id, form, input, expect) = (f[0], f[1], unescape(f[2]), f[3]);
        let checks = f.get(4).copied().unwrap_or("");
        let mut s = Settings::DEFAULT;
        let result = if form == "yaml" {
            s.apply_yaml(&input)
        } else {
            s.apply_env_text(&input)
        };
        let words: Vec<&str> = expect.split(' ').collect();
        if words[0] == "ok" {
            assert_eq!(result, Ok(words[1].parse().unwrap()), "case {id}");
        } else {
            let e = result.expect_err(id);
            assert_eq!(e.kind, kind_of(words[1]), "case {id}");
            assert_eq!(e.line, words[2].parse::<u32>().unwrap(), "case {id}");
        }
        for check in checks.split(';').filter(|c| !c.is_empty()) {
            let (key, vals) = check.split_once('=').unwrap();
            let (v, sd) = vals.split_once(' ').unwrap();
            let m = s.get(key).unwrap();
            assert_eq!(
                (m.value(), m.std_dev()),
                (v.parse().unwrap(), sd.parse().unwrap()),
                "case {id} {key}"
            );
        }
        n += 1;
    }
    assert_eq!(n, 41);
}
