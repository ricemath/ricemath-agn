//! Tests of the module `batch`: each element of a batch result has the bits (`to_bits`) or the error of the
//! plain function. The inputs are the argument columns of the fixture rows in `tests/data/`; the expected
//! values come from the plain functions, so this file has no reference value of its own.

use ricemath_agn::batch::{self, BatchError};
use ricemath_agn::bolometric::{self, ContinuumBand};
use ricemath_agn::diagnostics::{self, EmissionLineClass};
use ricemath_agn::settings::VirialCalibration;
use ricemath_agn::virial::{self, BroadLine};
use ricemath_agn::{Error, Measured, Settings, eddington, lf};
use std::fs;

/// The lengths of the task: empty, one element, and one below, at and above the chunk of 64 elements.
const LENGTHS: [usize; 6] = [0, 1, 63, 64, 65, 200];

/// One result element as bits, so that two NaN results and the two zeros compare as bits.
trait Bits: Copy {
    fn bits(self) -> u64;
}

impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}

impl Bits for Option<EmissionLineClass> {
    fn bits(self) -> u64 {
        match self {
            None => 0,
            Some(EmissionLineClass::StarForming) => 1,
            Some(EmissionLineClass::Composite) => 2,
            Some(EmissionLineClass::Seyfert) => 3,
            Some(EmissionLineClass::Liner) => 4,
            Some(EmissionLineClass::Ambiguous) => 5,
            Some(_) => 6,
        }
    }
}

/// A batch call on the columns of a test, and the plain function on the arguments of one element.
type Call<'a, T> = dyn Fn(&[&[f64]], &mut [T]) -> Result<(), BatchError> + 'a;
type Plain<'a, T> = dyn Fn(&[f64]) -> Result<T, Error> + 'a;

/// `(key, arguments)` of the fixture rows of `function`: the columns `key_column` and `args_column`.
fn rows(
    file: &str,
    function: &str,
    key_column: usize,
    args_column: usize,
) -> Vec<(String, Vec<f64>)> {
    let path = format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(path).unwrap();
    let mut found = Vec::new();
    for line in text.lines().skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.iter().take(2).any(|name| *name == function) {
            let args = fields[args_column].split(';').map(|t| t.parse().unwrap());
            found.push((fields[key_column].to_string(), args.collect()));
        }
    }
    assert!(!found.is_empty(), "no fixture rows of {function}");
    found
}

/// The argument `arg` of each row. `None`: the rows as they are. `Some(n)`: the rows repeated to `n`
/// elements, with an odd period, so that an element of one chunk never equals the same place of the next.
fn column(rows: &[(String, Vec<f64>)], arg: usize, n: Option<usize>) -> Vec<f64> {
    let base: Vec<f64> = rows.iter().map(|row| row.1[arg]).collect();
    let period = base.len() - (1 - base.len() % 2);
    match n {
        None => base,
        Some(n) => base.iter().take(period).copied().cycle().take(n).collect(),
    }
}

/// The distinct keys of the rows, in the order of the file.
fn keys(rows: &[(String, Vec<f64>)]) -> Vec<String> {
    let mut all: Vec<String> = rows.iter().map(|row| row.0.clone()).collect();
    all.sort();
    all.dedup();
    all
}

/// Runs the batch call and compares each element and the returned error with the plain function.
fn compare<T: Bits>(
    columns: &[Vec<f64>],
    fill: (T, T),
    call: &Call<'_, T>,
    plain: &Plain<'_, T>,
) -> Result<(), BatchError> {
    let (invalid, sentinel) = fill;
    let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let mut out = vec![sentinel; columns[0].len()];
    let result = call(&refs, &mut out);
    let mut first = None;
    for (index, got) in out.iter().enumerate() {
        let args: Vec<f64> = columns.iter().map(|c| c[index]).collect();
        match plain(&args) {
            Ok(value) => assert_eq!(got.bits(), value.bits(), "element {index} of {args:?}"),
            Err(error) => {
                assert_eq!(got.bits(), invalid.bits(), "element {index} of {args:?}");
                first = first.or(Some(BatchError::Element { index, error }));
            }
        }
    }
    assert_eq!(result, first.map_or(Ok(()), Err));
    result
}

/// All checks of one batch call on `columns` (one column for each input slice, in the order of `names`):
/// the unchanged columns; a NaN, an infinity and a negative number in one element of each column; and
/// each column one element too short and one too long.
fn exercise<T: Bits>(
    names: &[&'static str],
    columns: &[Vec<f64>],
    fill: (T, T),
    call: &Call<'_, T>,
    plain: &Plain<'_, T>,
) {
    let n = columns[0].len();
    assert_eq!(names.len(), columns.len());
    assert_eq!(compare(columns, fill, call, plain), Ok(()));
    for (j, name) in names.iter().enumerate() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
            if n == 0 {
                break;
            }
            let mut poked = columns.to_vec();
            poked[j][n / 2] = bad;
            let result = compare(&poked, fill, call, plain);
            if !bad.is_finite() {
                assert!(
                    matches!(result, Err(BatchError::Element { index, .. }) if index == n / 2),
                    "{name} = {bad} at {}: {result:?}",
                    n / 2
                );
            }
        }
        for found in [n.saturating_sub(1), n + 1] {
            let mut wrong = columns.to_vec();
            wrong[j].resize(found, 1.0);
            let refs: Vec<&[f64]> = wrong.iter().map(Vec::as_slice).collect();
            let mut out = vec![fill.1; n];
            let want = BatchError::Length {
                argument: name,
                expected: n,
                found,
            };
            if found != n {
                assert_eq!(call(&refs, &mut out), Err(want));
                assert!(out.iter().all(|x| x.bits() == fill.1.bits()), "{name}");
            }
        }
    }
}

const F64_FILL: (f64, f64) = (f64::NAN, f64::MIN_POSITIVE);
const CLASS_FILL: (Option<EmissionLineClass>, Option<EmissionLineClass>) =
    (None, Some(EmissionLineClass::Ambiguous));

/// The set `custom` of the fixture file: the set of `tests/virial.rs` with a deviation on each coefficient.
fn virial_set(key: &str) -> VirialCalibration {
    let m = |value, sd| Measured::new(value, sd).unwrap();
    if key == "custom" {
        VirialCalibration {
            zero_point: m(1.5, 0.1),
            coefficient: m(3.0, 0.2),
            log_virial_factor: m(0.3, 0.05),
            luminosity_exponent: m(0.6, 0.03),
            width_exponent: m(1.7, 0.04),
            reference_luminosity_erg_s: m(1.0e44, 1.0e43),
            reference_width_km_s: m(1000.0, 100.0),
            ..VirialCalibration::VP06_HBETA_FWHM_L5100
        }
    } else {
        VirialCalibration::by_key(key).unwrap()
    }
}

fn check_virial(n: Option<usize>) {
    let names = ["line_width_km_s", "luminosity_erg_s"];
    let all = rows("virial.tsv", "virial_log_mass_msun", 1, 2);
    for key in keys(&all) {
        let set = virial_set(&key);
        let of_set: Vec<_> = all.iter().filter(|row| row.0 == key).cloned().collect();
        exercise(
            &names,
            &[column(&of_set, 0, n), column(&of_set, 1, n)],
            F64_FILL,
            &|c, out| batch::virial_log_mass_msun_batch(&set, c[0], c[1], out),
            &|a| virial::virial_log_mass_msun(&set, a[0], a[1]),
        );
    }
    // `single_epoch_log_mass_msun` has no rows of its own: it is `virial_log_mass_msun` with the set of
    // the line, so the argument columns of those rows are used.
    let mut changed = Settings::DEFAULT;
    changed.set_named("virial_mgii", "shen11_mgii").unwrap();
    let columns = [column(&all, 0, n), column(&all, 1, n)];
    for settings in [Settings::DEFAULT, changed] {
        for line in [
            BroadLine::HAlpha,
            BroadLine::HBeta,
            BroadLine::MgII,
            BroadLine::CIV,
        ] {
            exercise(
                &names,
                &columns,
                F64_FILL,
                &|c, out| batch::single_epoch_log_mass_msun_batch(&settings, line, c[0], c[1], out),
                &|a| virial::single_epoch_log_mass_msun_with(&settings, line, a[0], a[1]),
            );
        }
    }
}

fn check_eddington(n: Option<usize>) {
    let all = rows("eddington.tsv", "eddington_ratio", 2, 3);
    let columns = [column(&all, 0, n), column(&all, 1, n)];
    for key in keys(&all) {
        // The settings column of the fixture file: three values, as in `tests/eddington.rs`.
        let v: Vec<f64> = key.split(';').map(|t| t.parse().unwrap()).collect();
        let mut settings = Settings::DEFAULT;
        settings.electron_mean_molecular_weight = Measured::new(v[0], 0.1).unwrap();
        settings.radiative_efficiency = Measured::new(v[1], 0.02).unwrap();
        settings.eddington_rate_efficiency = Measured::new(v[2], 0.03).unwrap();
        exercise(
            &["luminosity_bol_erg_s", "mass_msun"],
            &columns,
            F64_FILL,
            &|c, out| batch::eddington_ratio_batch(&settings, c[0], c[1], out),
            &|a| eddington::eddington_ratio_with(&settings, a[0], a[1]),
        );
    }
}

fn check_continuum(n: Option<usize>) {
    let name = "bolometric_luminosity_continuum_erg_s";
    let all = rows("bolometric.tsv", name, 1, 2);
    let settings = Settings::DEFAULT;
    for key in keys(&all) {
        let band = match key.rsplit('_').next() {
            Some("5100") => ContinuumBand::Angstrom5100,
            Some("3000") => ContinuumBand::Angstrom3000,
            Some("1350") => ContinuumBand::Angstrom1350,
            other => panic!("unknown band {other:?}"),
        };
        exercise(
            &["luminosity_erg_s"],
            &[column(&all, 0, n)],
            F64_FILL,
            &|c, out| {
                batch::bolometric_luminosity_continuum_erg_s_batch(&settings, band, c[0], out)
            },
            &|a| bolometric::bolometric_luminosity_continuum_erg_s_with(&settings, band, a[0]),
        );
    }
}

fn check_classes(n: Option<usize>) {
    // The class functions have no rows of their own: the points `(log_x, log_y)` of the rows of
    // `demarcation_excess_dex` lie on both sides of each curve and are used as the points to classify.
    let points = rows("diagnostics.tsv", "demarcation_excess_dex", 1, 2);
    let columns = [column(&points, 0, n), column(&points, 1, n)];
    let settings = Settings::DEFAULT;
    exercise(
        &["log_nii_ha", "log_oiii_hb"],
        &columns,
        CLASS_FILL,
        &|c, out| batch::nii_class_batch(&settings, c[0], c[1], out),
        &|a| diagnostics::nii_class_with(&settings, a[0], a[1]).map(Some),
    );
    exercise(
        &["log_sii_ha", "log_oiii_hb"],
        &columns,
        CLASS_FILL,
        &|c, out| batch::sii_class_batch(&settings, c[0], c[1], out),
        &|a| diagnostics::sii_class_with(&settings, a[0], a[1]).map(Some),
    );
    exercise(
        &["log_oi_ha", "log_oiii_hb"],
        &columns,
        CLASS_FILL,
        &|c, out| batch::oi_class_batch(&settings, c[0], c[1], out),
        &|a| diagnostics::oi_class_with(&settings, a[0], a[1]).map(Some),
    );
}

fn check_lf(n: Option<usize>) {
    let dex = rows("lf.tsv", "double_power_law_per_dex", 0, 1);
    for (_, p) in &dex {
        exercise(
            &["log_luminosity"],
            &[column(&dex, 0, n)],
            F64_FILL,
            &|c, out| batch::double_power_law_per_dex_batch(c[0], p[1], p[2], p[3], p[4], out),
            &|a| lf::double_power_law_per_dex(a[0], p[1], p[2], p[3], p[4]),
        );
    }
    let mag = rows("lf.tsv", "double_power_law_per_mag", 0, 1);
    for (_, p) in &mag {
        exercise(
            &["absolute_magnitude"],
            &[column(&mag, 0, n)],
            F64_FILL,
            &|c, out| batch::double_power_law_per_mag_batch(c[0], p[1], p[2], p[3], p[4], out),
            &|a| lf::double_power_law_per_mag(a[0], p[1], p[2], p[3], p[4]),
        );
    }
    let bol = rows("lf.tsv", "bolometric_lf_per_dex_mpc3", 0, 1);
    let settings = Settings::DEFAULT;
    exercise(
        &["log_luminosity_bol_erg_s", "redshift"],
        &[column(&bol, 0, n), column(&bol, 1, n)],
        F64_FILL,
        &|c, out| batch::bolometric_lf_per_dex_mpc3_batch(&settings, c[0], c[1], out),
        &|a| lf::bolometric_lf_per_dex_mpc3_with(&settings, a[0], a[1]),
    );
}

#[test]
fn the_kernel_name_follows_the_build_and_the_hook() {
    let simd = cfg!(all(
        feature = "simd",
        feature = "std",
        target_arch = "x86_64"
    ));
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let simd = simd && std::is_x86_feature_detected!("avx2");
    let neon = cfg!(all(
        feature = "simd",
        feature = "std",
        target_arch = "aarch64"
    ));
    let want = if simd {
        "avx2"
    } else if neon {
        "neon"
    } else {
        "scalar"
    };
    assert_eq!(batch::batch_kernel(), want);
    assert_eq!(ricemath_agn::batch_kernel(), want);
    batch::force_scalar_kernel(true);
    assert_eq!(batch::batch_kernel(), "scalar");
    batch::force_scalar_kernel(false);
    assert_eq!(batch::batch_kernel(), want);
}

/// A grid with the edge cases of a vector kernel: zeros, signs, tiny and huge numbers, and points on the
/// curves of the classes.
fn grid() -> Vec<f64> {
    let mut v = vec![
        0.0,
        -0.0,
        1.0,
        -1.0,
        1.0e-300,
        1.0e300,
        -1.0e300,
        f64::MIN_POSITIVE,
        5.0e-324,
        0.4,
        -0.4,
        0.47,
        1.1,
    ];
    v.extend((-60..60).map(|i| f64::from(i) * 0.037));
    v
}

#[test]
fn the_forced_scalar_kernel_and_the_chosen_kernel_give_the_same_bits() {
    let points = grid();
    let (xs, ys): (Vec<f64>, Vec<f64>) = points
        .iter()
        .flat_map(|&first| points.iter().map(move |&second| (first, second)))
        .unzip();
    let settings = Settings::DEFAULT;
    let band = ContinuumBand::Angstrom3000;
    for force in [true, false] {
        batch::force_scalar_kernel(force);
        let mut ratio = vec![0.0; xs.len()];
        let mut bol = vec![0.0; xs.len()];
        let ratio_result = batch::eddington_ratio_batch(&settings, &xs, &ys, &mut ratio);
        let bol_result =
            batch::bolometric_luminosity_continuum_erg_s_batch(&settings, band, &xs, &mut bol);
        assert!(ratio_result.is_err() && bol_result.is_err());
        for i in 0..xs.len() {
            let want = eddington::eddington_ratio_with(&settings, xs[i], ys[i]);
            assert_eq!(
                ratio[i].to_bits(),
                want.unwrap_or(f64::NAN).to_bits(),
                "{} {}",
                xs[i],
                ys[i]
            );
            let want =
                bolometric::bolometric_luminosity_continuum_erg_s_with(&settings, band, xs[i]);
            assert_eq!(
                bol[i].to_bits(),
                want.unwrap_or(f64::NAN).to_bits(),
                "{}",
                xs[i]
            );
        }
        let mut nii = vec![None; xs.len()];
        let mut sii = vec![None; xs.len()];
        let mut oi = vec![None; xs.len()];
        batch::nii_class_batch(&settings, &xs, &ys, &mut nii).unwrap();
        batch::sii_class_batch(&settings, &xs, &ys, &mut sii).unwrap();
        batch::oi_class_batch(&settings, &xs, &ys, &mut oi).unwrap();
        for i in 0..xs.len() {
            assert_eq!(
                nii[i],
                diagnostics::nii_class_with(&settings, xs[i], ys[i]).ok()
            );
            assert_eq!(
                sii[i],
                diagnostics::sii_class_with(&settings, xs[i], ys[i]).ok()
            );
            assert_eq!(
                oi[i],
                diagnostics::oi_class_with(&settings, xs[i], ys[i]).ok()
            );
        }
    }
    batch::force_scalar_kernel(false);
}

#[test]
fn the_fixture_checks_pass_with_the_forced_scalar_kernel() {
    batch::force_scalar_kernel(true);
    check_eddington(Some(65));
    check_continuum(Some(65));
    check_classes(Some(65));
    batch::force_scalar_kernel(false);
}

#[test]
fn fixture_rows_have_the_bits_or_the_error_of_the_plain_function() {
    check_virial(None);
    check_eddington(None);
    check_continuum(None);
    check_classes(None);
    check_lf(None);
}

#[test]
fn lengths_0_1_63_64_65_and_200() {
    for n in LENGTHS {
        check_virial(Some(n));
        check_eddington(Some(n));
        check_continuum(Some(n));
        check_classes(Some(n));
        check_lf(Some(n));
    }
}

#[test]
fn one_bad_element_gets_nan_and_the_call_returns_its_index() {
    let all = rows("eddington.tsv", "eddington_ratio", 2, 3);
    let luminosity = column(&all, 0, Some(200));
    let good_mass = column(&all, 1, Some(200));
    for (index, bad) in [(0, f64::NAN), (64, f64::INFINITY), (199, -1.0), (70, 0.0)] {
        let mut mass = good_mass.clone();
        mass[index] = bad;
        let mut out = [0.0_f64; 200];
        let result = batch::eddington_ratio_batch(&Settings::DEFAULT, &luminosity, &mass, &mut out);
        let error = eddington::eddington_ratio(luminosity[index], bad).unwrap_err();
        assert_eq!(result, Err(BatchError::Element { index, error }));
        for (i, value) in out.iter().enumerate() {
            let want = eddington::eddington_ratio(luminosity[i], mass[i]).unwrap_or(f64::NAN);
            assert_eq!(value.to_bits(), want.to_bits(), "element {i}");
            assert_eq!(value.is_nan(), i == index, "element {i}");
        }
    }
}

#[test]
fn two_bad_elements_give_the_first_index_and_both_get_nan() {
    let all = rows("eddington.tsv", "eddington_ratio", 2, 3);
    let mut luminosity = column(&all, 0, Some(200));
    let mut mass = column(&all, 1, Some(200));
    luminosity[150] = f64::NAN;
    mass[66] = -1.0;
    let mut out = [0.0_f64; 200];
    let result = batch::eddington_ratio_batch(&Settings::DEFAULT, &luminosity, &mass, &mut out);
    let error = Error::OutOfRange {
        argument: "mass_msun",
    };
    assert_eq!(result, Err(BatchError::Element { index: 66, error }));
    assert_eq!(out.iter().filter(|value| value.is_nan()).count(), 2);
    assert!(out[66].is_nan() && out[150].is_nan());
    let text = result.unwrap_err().to_string();
    assert_eq!(text, format!("element 66: {error}"));
}

#[test]
fn a_wrong_length_is_an_error_and_writes_nothing() {
    let all = rows("eddington.tsv", "eddington_ratio", 2, 3);
    let luminosity = column(&all, 0, Some(65));
    let mass = column(&all, 1, Some(64));
    let mut out = [f64::MIN_POSITIVE; 65];
    let result = batch::eddington_ratio_batch(&Settings::DEFAULT, &luminosity, &mass, &mut out);
    let want = BatchError::Length {
        argument: "mass_msun",
        expected: 65,
        found: 64,
    };
    assert_eq!(result, Err(want));
    assert!(
        out.iter()
            .all(|v| v.to_bits() == f64::MIN_POSITIVE.to_bits())
    );
    assert_eq!(
        want.to_string(),
        "slice `mass_msun` has 64 elements, the result slice has 65"
    );
    // A result slice that is too short is the same error: it names the first input slice.
    let result =
        batch::eddington_ratio_batch(&Settings::DEFAULT, &luminosity, &luminosity, &mut out[..3]);
    let want = BatchError::Length {
        argument: "luminosity_bol_erg_s",
        expected: 3,
        found: 65,
    };
    assert_eq!(result, Err(want));
}

#[test]
fn a_bad_setting_is_the_error_of_each_element() {
    let all = rows("eddington.tsv", "eddington_ratio", 2, 3);
    let (luminosity, mass) = (column(&all, 0, None), column(&all, 1, None));
    let mut settings = Settings::DEFAULT;
    settings.electron_mean_molecular_weight = Measured::exact(-1.0);
    let error = eddington::eddington_ratio_with(&settings, luminosity[0], mass[0]).unwrap_err();
    let mut out = vec![0.0_f64; luminosity.len()];
    let result = batch::eddington_ratio_batch(&settings, &luminosity, &mass, &mut out);
    assert_eq!(result, Err(BatchError::Element { index: 0, error }));
    assert!(out.iter().all(|value| value.is_nan()));
    // No element, no error: an empty call does not look at the settings.
    assert_eq!(
        batch::eddington_ratio_batch(&settings, &[], &[], &mut []),
        Ok(())
    );
}
