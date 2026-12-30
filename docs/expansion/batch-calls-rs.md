# AGN-SIMD-1-BATCH-API-SCALAR-KERNELS: expansion note

Module `batch` (`src/batch.rs`), kernels in `src/batch/kernel.rs`. This is part 1 of the four batch parts: the
batch calls with scalar kernels. No SIMD code and no `unsafe` line exist; the feature `simd` does nothing yet.
`docs/benchmarks.md` has the list of chosen functions, the functions that were left out with the reason for
each, and the SIMD candidates.

## New signatures

All in `ricemath_agn::batch`. Each returns `Result<(), BatchError>` and writes into `out`.

- `virial_log_mass_msun_batch(set: &VirialCalibration, line_width_km_s: &[f64], luminosity_erg_s: &[f64], out: &mut [f64])`
- `single_epoch_log_mass_msun_batch(settings: &Settings, line: BroadLine, line_width_km_s: &[f64], luminosity_erg_s: &[f64], out: &mut [f64])`
- `eddington_ratio_batch(settings: &Settings, luminosity_bol_erg_s: &[f64], mass_msun: &[f64], out: &mut [f64])`
- `bolometric_luminosity_continuum_erg_s_batch(settings: &Settings, band: ContinuumBand, luminosity_erg_s: &[f64], out: &mut [f64])`
- `nii_class_batch(settings: &Settings, log_nii_ha: &[f64], log_oiii_hb: &[f64], out: &mut [Option<EmissionLineClass>])`
- `sii_class_batch(settings: &Settings, log_sii_ha: &[f64], log_oiii_hb: &[f64], out: &mut [Option<EmissionLineClass>])`
- `oi_class_batch(settings: &Settings, log_oi_ha: &[f64], log_oiii_hb: &[f64], out: &mut [Option<EmissionLineClass>])`
- `double_power_law_per_dex_batch(log_luminosity: &[f64], log_luminosity_star: f64, phi_star: f64, gamma_1: f64, gamma_2: f64, out: &mut [f64])`
- `double_power_law_per_mag_batch(absolute_magnitude: &[f64], magnitude_star: f64, phi_star_per_mag: f64, alpha: f64, beta: f64, out: &mut [f64])`
- `bolometric_lf_per_dex_mpc3_batch(settings: &Settings, log_luminosity_bol_erg_s: &[f64], redshift: &[f64], out: &mut [f64])`
- `batch_kernel() -> &'static str` (a `const fn`): `"scalar"`.

Type: `#[non_exhaustive] pub enum BatchError { Length { argument: &'static str, expected: usize, found: usize }, Element { index: usize, error: Error } }`
(Debug, Clone, Copy, PartialEq, Eq, Display; `std::error::Error` with the feature `std`).
`BatchError` and `batch_kernel` are also exported from the crate root.

## Rules of a batch call

- Each input slice has the length of `out`. The first input slice with another length gives `Length`
  (`expected` is the length of `out`), and nothing is written.
- An element for which the plain function gives an error gets NaN, or `None` for a class. Every other element
  gets its value. The call then returns `Element` with the first such index and the error of the plain
  function. A NaN in `out` is therefore always an element with an error: the plain functions return
  `Error::NotFinite` in place of a NaN result.
- A bad setting or a bad set is the error of each element: every element is NaN and the index is 0.
- An empty call is `Ok`.
- The work is done in chunks of at most 64 elements; the results of a chunk are in an array on the stack and
  are then copied to `out`. No memory is allocated and the crate stays `no_std`.

## Design decisions

- One slice for each input that changes from row to row. An input that is the same for the whole array is one
  value: the line, the band, the calibration set and the four parameters of a double power law (five slices
  for one curve would not be useful). The redshift of `bolometric_lf_per_dex_mpc3_batch` is a slice, because
  the rows of a catalogue have different redshifts.
- A class has no NaN, and `EmissionLineClass` got no new variant: the result slice of a class call holds
  `Option<EmissionLineClass>`.
- A function that reads a setting has one batch form, with `&Settings`. The caller gives `&Settings::DEFAULT`
  for the plain call.
- The scalar kernels call the plain function for each element. Equal bits follow from the construction, and
  the tests still compare each element.

## Accuracy

Measured in `tests/batch.rs` (7 tests, about one second): on the fixture rows of the chosen functions, and on
the same rows repeated to the lengths 0, 1, 63, 64, 65 and 200, each element has the bits (`f64::to_bits`) of
the plain function. With a NaN, an infinity and a negative number in one element of each input slice, that
element has the error of the plain function and each other element keeps its bits. Each input slice one
element too short and one too long gives `Length`, and the result slice keeps its bytes. The file has no
reference value of its own: the plain functions, which the other test files compare with the oracle, are the
reference.

`single_epoch_log_mass_msun` and the three class functions have no fixture rows of their own. Their tests use
the argument columns of the rows of `virial_log_mass_msun`, and the points of the rows of
`demarcation_excess_dex`.

## Left out

- The functions that `docs/benchmarks.md` names, with the reason for each; `combined_class` needs a decision
  about its argument names.
- No time was measured (part 4), and no SIMD kernel was written (parts 2 and 3).
- No change to `tools/gate.sh` or `Cargo.toml` was needed.
