//! Batch calls: one slice for each input, the results into a slice of the caller.
//!
//! A batch call `name_batch` does the work of the plain function `name` (or `name_with`, when the function
//! reads a setting) for each element. Each result has the same bits as the plain function for that element:
//! the plain function is the definition. No memory is allocated: the work is done in chunks of at most 64
//! elements on the stack.
//!
//! Rules of every batch call:
//!
//! - Each input slice has the length of the result slice `out`. A slice with another length gives
//!   [`BatchError::Length`], and nothing is written.
//! - An element for which the plain function gives an error gets NaN (`None` for a class). The other
//!   elements get their values, and the call returns [`BatchError::Element`] with the index of the first
//!   such element and the error of the plain function.
//! - An input that is the same for the whole array (a line, a band, a calibration set, the parameters of a
//!   double power law) is one value, not a slice.
//! - An empty call (all slices empty) is `Ok` and does not look at the settings.
//!
//! [`batch_kernel`] names the kernels that the build uses.
//!
//! ```
//! use ricemath_agn::Settings;
//! use ricemath_agn::batch::eddington_ratio_batch;
//! use ricemath_agn::eddington::eddington_ratio;
//! let luminosity = [1.0e45, 3.0e46, 2.0e44];
//! let mass = [1.0e8, 2.0e9, 5.0e6];
//! let mut ratio = [0.0; 3];
//! eddington_ratio_batch(&Settings::DEFAULT, &luminosity, &mass, &mut ratio).unwrap();
//! assert_eq!(ratio[1], eddington_ratio(3.0e46, 2.0e9).unwrap());
//! ```

#![expect(
    clippy::indexing_slicing,
    reason = "numeric code: the indexes are in range by the length checks of the caller"
)]

pub(crate) mod kernel;

use crate::bolometric::ContinuumBand;
use crate::diagnostics::EmissionLineClass;
use crate::error::Error;
use crate::settings::{Settings, VirialCalibration};
use crate::virial::BroadLine;
use core::fmt;
use core::ops::Range;
use kernel::{CHUNK, FirstError};

/// The error of a batch call.
///
/// ```
/// use ricemath_agn::batch::{BatchError, eddington_ratio_batch};
/// use ricemath_agn::{Error, Settings};
/// let mut out = [0.0; 2];
/// let short = eddington_ratio_batch(&Settings::DEFAULT, &[1.0e45, 1.0e46], &[1.0e8], &mut out);
/// let want = BatchError::Length { argument: "mass_msun", expected: 2, found: 1 };
/// assert_eq!(short, Err(want));
/// assert_eq!(want.to_string(), "slice `mass_msun` has 1 elements, the result slice has 2");
/// let bad = eddington_ratio_batch(&Settings::DEFAULT, &[1.0e45, 1.0e46], &[1.0e8, -1.0], &mut out);
/// let error = Error::OutOfRange { argument: "mass_msun" };
/// assert_eq!(bad, Err(BatchError::Element { index: 1, error }));
/// assert!(out[0] > 0.0 && out[1].is_nan());
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchError {
    /// An input slice does not have the length of the result slice. Nothing was written.
    Length {
        /// The name of the first input slice with a wrong length.
        argument: &'static str,
        /// The length of the result slice.
        expected: usize,
        /// The length of the input slice.
        found: usize,
    },
    /// The plain function gave an error for at least one element. Each such element is NaN (`None` for a
    /// class); each other element has its value.
    Element {
        /// The index of the first element with an error.
        index: usize,
        /// The error of the plain function for that element.
        error: Error,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length {
                argument,
                expected,
                found,
            } => write!(
                f,
                "slice `{argument}` has {found} elements, the result slice has {expected}"
            ),
            Self::Element { index, error } => write!(f, "element {index}: {error}"),
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for BatchError {}

/// The name of the kernels that the batch calls use now: `"avx2"` when the build has the feature `simd` and
/// `std`, and the processor has AVX2 (x86-64-v3); `"neon"` on ARM64 with the same features; `"scalar"` in each
/// other case.
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_agn::batch::batch_kernel()));
/// ```
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel`.
/// - No published source: definition.
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

#[cfg(feature = "std")]
std::thread_local! {
    static SCALAR_FORCED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Test hook: with `true` the batch calls of the current thread use the scalar kernels, with `false` they
/// choose the kernels again. It changes no result: each kernel gives the bits of the plain function.
///
/// # References
///
/// Method: `docs/methods/batch.md#force_scalar_kernel`.
/// - No published source: definition.
#[cfg(feature = "std")]
#[doc(hidden)]
pub fn force_scalar_kernel(force: bool) {
    SCALAR_FORCED.with(|cell| cell.set(force));
}

/// Whether the test hook forces the scalar kernels in this thread.
#[cfg(all(
    feature = "simd",
    feature = "std",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub(crate) fn scalar_forced() -> bool {
    SCALAR_FORCED.with(core::cell::Cell::get)
}

/// The length error of the first input slice whose length is not `expected`.
fn check_lengths(expected: usize, inputs: &[(&'static str, usize)]) -> Result<(), BatchError> {
    for &(argument, found) in inputs {
        if found != expected {
            return Err(BatchError::Length {
                argument,
                expected,
                found,
            });
        }
    }
    Ok(())
}

/// Runs `kernel` on each chunk: it gets the index range of the chunk and a result buffer on the stack.
fn in_chunks<T: Copy>(
    out: &mut [T],
    invalid: T,
    kernel: impl Fn(Range<usize>, &mut [T]) -> FirstError,
) -> Result<(), BatchError> {
    let mut first = None;
    let mut start = 0;
    for chunk in out.chunks_mut(CHUNK) {
        let mut buffer = [invalid; CHUNK];
        let results = &mut buffer[..chunk.len()];
        let failed = kernel(start..start + chunk.len(), results);
        chunk.copy_from_slice(results);
        if let (None, Some((i, error))) = (first, failed) {
            first = Some(BatchError::Element {
                index: start + i,
                error,
            });
        }
        start += chunk.len();
    }
    first.map_or(Ok(()), Err)
}

/// [`virial_log_mass_msun`](crate::virial::virial_log_mass_msun) for each element: log10 of the
/// single-epoch mass in solar masses for the set of the caller.
///
/// Units: `line_width_km_s` in km/s, `luminosity_erg_s` in erg/s, both above 0; `out` is log10 of solar masses.
///
/// # Errors
/// `BatchError::Length` when an input slice does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is NaN).
///
/// ```
/// use ricemath_agn::batch::virial_log_mass_msun_batch;
/// use ricemath_agn::settings::VirialCalibration;
/// use ricemath_agn::virial::virial_log_mass_msun;
/// let set = VirialCalibration::VP06_HBETA_FWHM_L5100;
/// let mut log_mass = [0.0; 2];
/// virial_log_mass_msun_batch(&set, &[4000.0, 2500.0], &[1.0e44, 3.0e45], &mut log_mass).unwrap();
/// assert_eq!(log_mass[1], virial_log_mass_msun(&set, 2500.0, 3.0e45).unwrap());
/// ```
///
/// # References
///
/// Same method and sources as `virial_log_mass_msun`.
pub fn virial_log_mass_msun_batch(
    set: &VirialCalibration,
    line_width_km_s: &[f64],
    luminosity_erg_s: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    check_lengths(
        out.len(),
        &[
            ("line_width_km_s", line_width_km_s.len()),
            ("luminosity_erg_s", luminosity_erg_s.len()),
        ],
    )?;
    in_chunks(out, f64::NAN, |r, o| {
        kernel::virial_log_mass_msun_chunk(
            set,
            &line_width_km_s[r.clone()],
            &luminosity_erg_s[r],
            o,
        )
    })
}

/// [`single_epoch_log_mass_msun_with`](crate::virial::single_epoch_log_mass_msun_with) for each element:
/// log10 of the single-epoch mass in solar masses with the set of `settings` for the line.
///
/// Units: as [`virial_log_mass_msun_batch`]. The line is the same for the whole array.
///
/// # Errors
/// `BatchError::Length` when an input slice does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is NaN). A bad setting is the error of each element.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::batch::single_epoch_log_mass_msun_batch;
/// use ricemath_agn::virial::{BroadLine, single_epoch_log_mass_msun};
/// let mut log_mass = [0.0; 2];
/// single_epoch_log_mass_msun_batch(
///     &Settings::DEFAULT, BroadLine::MgII, &[4000.0, 2500.0], &[1.0e45, 3.0e45], &mut log_mass).unwrap();
/// assert_eq!(log_mass[0], single_epoch_log_mass_msun(BroadLine::MgII, 4000.0, 1.0e45).unwrap());
/// ```
///
/// # References
///
/// Same method and sources as `single_epoch_log_mass_msun`.
pub fn single_epoch_log_mass_msun_batch(
    settings: &Settings,
    line: BroadLine,
    line_width_km_s: &[f64],
    luminosity_erg_s: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    check_lengths(
        out.len(),
        &[
            ("line_width_km_s", line_width_km_s.len()),
            ("luminosity_erg_s", luminosity_erg_s.len()),
        ],
    )?;
    in_chunks(out, f64::NAN, |r, o| {
        let widths = &line_width_km_s[r.clone()];
        kernel::single_epoch_log_mass_msun_chunk(settings, line, widths, &luminosity_erg_s[r], o)
    })
}

/// [`eddington_ratio_with`](crate::eddington::eddington_ratio_with) for each element: the bolometric
/// luminosity divided by the Eddington luminosity of the mass.
///
/// Units: `luminosity_bol_erg_s` in erg/s, `mass_msun` in solar masses, both above 0; `out` has no unit.
///
/// # Errors
/// `BatchError::Length` when an input slice does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is NaN). A bad setting is the error of each element.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::batch::eddington_ratio_batch;
/// use ricemath_agn::eddington::eddington_ratio;
/// let mut ratio = [0.0; 2];
/// eddington_ratio_batch(&Settings::DEFAULT, &[1.0e45, 3.0e46], &[1.0e8, 2.0e9], &mut ratio).unwrap();
/// assert_eq!(ratio[0], eddington_ratio(1.0e45, 1.0e8).unwrap());
/// ```
///
/// # References
///
/// Same method and sources as `eddington_ratio`.
pub fn eddington_ratio_batch(
    settings: &Settings,
    luminosity_bol_erg_s: &[f64],
    mass_msun: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    check_lengths(
        out.len(),
        &[
            ("luminosity_bol_erg_s", luminosity_bol_erg_s.len()),
            ("mass_msun", mass_msun.len()),
        ],
    )?;
    in_chunks(out, f64::NAN, |r, o| {
        kernel::eddington_ratio_chunk(settings, &luminosity_bol_erg_s[r.clone()], &mass_msun[r], o)
    })
}

/// [`bolometric_luminosity_continuum_erg_s_with`](crate::bolometric::bolometric_luminosity_continuum_erg_s_with)
/// for each element: the factor of the band times the luminosity.
///
/// Units: erg/s; `luminosity_erg_s` is `lambda L_lambda` of the band, above 0. The band is the same for the
/// whole array.
///
/// # Errors
/// `BatchError::Length` when `luminosity_erg_s` does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is NaN). A bad setting is the error of each element.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::batch::bolometric_luminosity_continuum_erg_s_batch;
/// use ricemath_agn::bolometric::{ContinuumBand, bolometric_luminosity_continuum_erg_s};
/// let band = ContinuumBand::Angstrom5100;
/// let mut bol = [0.0; 2];
/// bolometric_luminosity_continuum_erg_s_batch(&Settings::DEFAULT, band, &[1.0e45, 2.0e44], &mut bol).unwrap();
/// assert_eq!(bol[1], bolometric_luminosity_continuum_erg_s(band, 2.0e44).unwrap());
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_luminosity_continuum_erg_s`.
pub fn bolometric_luminosity_continuum_erg_s_batch(
    settings: &Settings,
    band: ContinuumBand,
    luminosity_erg_s: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    check_lengths(out.len(), &[("luminosity_erg_s", luminosity_erg_s.len())])?;
    in_chunks(out, f64::NAN, |r, o| {
        kernel::bolometric_luminosity_continuum_erg_s_chunk(settings, band, &luminosity_erg_s[r], o)
    })
}

/// [`nii_class_with`](crate::diagnostics::nii_class_with) for each element: the class of each point of the
/// [N II] diagram.
///
/// The arguments are log10 of the line ratios and are finite. An element of `out` is `Some(class)`, or
/// `None` where the plain function gives an error (a class has no NaN).
///
/// # Errors
/// `BatchError::Length` when an input slice does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is `None`). A bad setting is the error of each element.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::batch::nii_class_batch;
/// use ricemath_agn::diagnostics::EmissionLineClass;
/// let mut class = [None; 2];
/// nii_class_batch(&Settings::DEFAULT, &[-1.0, 0.5], &[0.0, 1.0], &mut class).unwrap();
/// assert_eq!(class, [Some(EmissionLineClass::StarForming), Some(EmissionLineClass::Seyfert)]);
/// ```
///
/// # References
///
/// Same method and sources as `nii_class`.
pub fn nii_class_batch(
    settings: &Settings,
    log_nii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> Result<(), BatchError> {
    check_lengths(
        out.len(),
        &[
            ("log_nii_ha", log_nii_ha.len()),
            ("log_oiii_hb", log_oiii_hb.len()),
        ],
    )?;
    in_chunks(out, None, |r, o| {
        kernel::nii_class_chunk(settings, &log_nii_ha[r.clone()], &log_oiii_hb[r], o)
    })
}

/// [`sii_class_with`](crate::diagnostics::sii_class_with) for each element: the class of each point of the
/// [S II] diagram.
///
/// The arguments are log10 of the line ratios and are finite. An element of `out` is `Some(class)`, or
/// `None` where the plain function gives an error (a class has no NaN).
///
/// # Errors
/// `BatchError::Length` when an input slice does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is `None`). A bad setting is the error of each element.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::batch::sii_class_batch;
/// use ricemath_agn::diagnostics::{EmissionLineClass, sii_class};
/// let mut class = [None; 2];
/// sii_class_batch(&Settings::DEFAULT, &[-1.0, 0.0], &[0.0, 1.5], &mut class).unwrap();
/// assert_eq!(class[0], Some(EmissionLineClass::StarForming));
/// assert_eq!(class[1], Some(sii_class(0.0, 1.5).unwrap()));
/// ```
///
/// # References
///
/// Same method and sources as `sii_class`.
pub fn sii_class_batch(
    settings: &Settings,
    log_sii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> Result<(), BatchError> {
    check_lengths(
        out.len(),
        &[
            ("log_sii_ha", log_sii_ha.len()),
            ("log_oiii_hb", log_oiii_hb.len()),
        ],
    )?;
    in_chunks(out, None, |r, o| {
        kernel::sii_class_chunk(settings, &log_sii_ha[r.clone()], &log_oiii_hb[r], o)
    })
}

/// [`oi_class_with`](crate::diagnostics::oi_class_with) for each element: the class of each point of the
/// [O I] diagram.
///
/// The arguments are log10 of the line ratios and are finite. An element of `out` is `Some(class)`, or
/// `None` where the plain function gives an error (a class has no NaN).
///
/// # Errors
/// `BatchError::Length` when an input slice does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is `None`). A bad setting is the error of each element.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::batch::oi_class_batch;
/// use ricemath_agn::diagnostics::{EmissionLineClass, oi_class};
/// let mut class = [None; 2];
/// oi_class_batch(&Settings::DEFAULT, &[-2.0, 0.0], &[0.0, 1.5], &mut class).unwrap();
/// assert_eq!(class[0], Some(EmissionLineClass::StarForming));
/// assert_eq!(class[1], Some(oi_class(0.0, 1.5).unwrap()));
/// ```
///
/// # References
///
/// Same method and sources as `oi_class`.
pub fn oi_class_batch(
    settings: &Settings,
    log_oi_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> Result<(), BatchError> {
    check_lengths(
        out.len(),
        &[
            ("log_oi_ha", log_oi_ha.len()),
            ("log_oiii_hb", log_oiii_hb.len()),
        ],
    )?;
    in_chunks(out, None, |r, o| {
        kernel::oi_class_chunk(settings, &log_oi_ha[r.clone()], &log_oiii_hb[r], o)
    })
}

/// [`double_power_law_per_dex`](crate::lf::double_power_law_per_dex) for each luminosity: the double power
/// law per dex with one set of parameters.
///
/// `log_luminosity` is the array (log10, finite). The four parameters are the same for the whole array:
/// `log_luminosity_star` (log10), `phi_star` (above 0; its unit is the unit of `out`), `gamma_1`, `gamma_2`.
///
/// # Errors
/// `BatchError::Length` when `log_luminosity` does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is NaN). A bad parameter is the error of each element.
///
/// ```
/// use ricemath_agn::batch::double_power_law_per_dex_batch;
/// use ricemath_agn::lf::double_power_law_per_dex;
/// let mut phi = [0.0; 3];
/// double_power_law_per_dex_batch(&[43.0, 44.0, 45.0], 44.0, 1.0e-6, 0.5, 2.5, &mut phi).unwrap();
/// assert_eq!(phi[2], double_power_law_per_dex(45.0, 44.0, 1.0e-6, 0.5, 2.5).unwrap());
/// ```
///
/// # References
///
/// Same method and sources as `double_power_law_per_dex`.
pub fn double_power_law_per_dex_batch(
    log_luminosity: &[f64],
    log_luminosity_star: f64,
    phi_star: f64,
    gamma_1: f64,
    gamma_2: f64,
    out: &mut [f64],
) -> Result<(), BatchError> {
    check_lengths(out.len(), &[("log_luminosity", log_luminosity.len())])?;
    let parameters = [log_luminosity_star, phi_star, gamma_1, gamma_2];
    in_chunks(out, f64::NAN, |r, o| {
        kernel::double_power_law_per_dex_chunk(&log_luminosity[r], parameters, o)
    })
}

/// [`double_power_law_per_mag`](crate::lf::double_power_law_per_mag) for each magnitude: the double power
/// law per magnitude with one set of parameters.
///
/// `absolute_magnitude` is the array (finite). The four parameters are the same for the whole array:
/// `magnitude_star`, `phi_star_per_mag` (above 0; its unit is the unit of `out`), `alpha`, `beta`.
///
/// # Errors
/// `BatchError::Length` when `absolute_magnitude` does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is NaN). A bad parameter is the error of each element.
///
/// ```
/// use ricemath_agn::batch::double_power_law_per_mag_batch;
/// use ricemath_agn::lf::double_power_law_per_mag;
/// let mut phi = [0.0; 3];
/// double_power_law_per_mag_batch(&[-24.0, -26.0, -28.0], -26.0, 2.0e-6, -1.5, -3.5, &mut phi).unwrap();
/// assert_eq!(phi[0], double_power_law_per_mag(-24.0, -26.0, 2.0e-6, -1.5, -3.5).unwrap());
/// ```
///
/// # References
///
/// Same method and sources as `double_power_law_per_mag`.
pub fn double_power_law_per_mag_batch(
    absolute_magnitude: &[f64],
    magnitude_star: f64,
    phi_star_per_mag: f64,
    alpha: f64,
    beta: f64,
    out: &mut [f64],
) -> Result<(), BatchError> {
    check_lengths(
        out.len(),
        &[("absolute_magnitude", absolute_magnitude.len())],
    )?;
    let parameters = [magnitude_star, phi_star_per_mag, alpha, beta];
    in_chunks(out, f64::NAN, |r, o| {
        kernel::double_power_law_per_mag_chunk(&absolute_magnitude[r], parameters, o)
    })
}

/// [`bolometric_lf_per_dex_mpc3_with`](crate::lf::bolometric_lf_per_dex_mpc3_with) for each element: the
/// bolometric quasar luminosity function per dex per Mpc^3.
///
/// Units: `log_luminosity_bol_erg_s` is log10 of erg/s (finite), `redshift` is 0 or more; `out` is in
/// Mpc^-3 dex^-1. The redshift is a slice: for one redshift, fill a slice with it.
///
/// # Errors
/// `BatchError::Length` when an input slice does not have the length of `out` (nothing is written);
/// `BatchError::Element` with the first index for which the plain function gives an error (that element
/// is NaN). A bad setting is the error of each element.
///
/// ```
/// use ricemath_agn::Settings;
/// use ricemath_agn::batch::bolometric_lf_per_dex_mpc3_batch;
/// use ricemath_agn::lf::bolometric_lf_per_dex_mpc3;
/// let mut phi = [0.0; 2];
/// bolometric_lf_per_dex_mpc3_batch(&Settings::DEFAULT, &[45.0, 46.0], &[2.0, 2.0], &mut phi).unwrap();
/// assert_eq!(phi[1], bolometric_lf_per_dex_mpc3(46.0, 2.0).unwrap());
/// ```
///
/// # References
///
/// Same method and sources as `bolometric_lf_per_dex_mpc3`.
pub fn bolometric_lf_per_dex_mpc3_batch(
    settings: &Settings,
    log_luminosity_bol_erg_s: &[f64],
    redshift: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    check_lengths(
        out.len(),
        &[
            ("log_luminosity_bol_erg_s", log_luminosity_bol_erg_s.len()),
            ("redshift", redshift.len()),
        ],
    )?;
    in_chunks(out, f64::NAN, |r, o| {
        let luminosities = &log_luminosity_bol_erg_s[r.clone()];
        kernel::bolometric_lf_per_dex_mpc3_chunk(settings, luminosities, &redshift[r], o)
    })
}
