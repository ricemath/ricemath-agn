//! The kernels of the batch calls: one function for each batch call. A kernel computes one chunk of at
//! most [`CHUNK`] elements; its input slices and its result slice have the same length.
//!
//! These are the scalar kernels. Each one calls the plain function for each element, so a result has the
//! bits of the plain function by construction. A kernel for a vector unit does the operations of the plain
//! function in the same order for each lane: no fused multiply-add and no reordered sum.

#![expect(
    clippy::indexing_slicing,
    reason = "numeric code: the indexes are in range by the length checks of the caller"
)]
use crate::bolometric::{ContinuumBand, bolometric_luminosity_continuum_erg_s_with};
use crate::diagnostics::{EmissionLineClass, nii_class_with, oi_class_with, sii_class_with};
use crate::eddington::eddington_ratio_with;
use crate::error::Error;
use crate::lf::{
    bolometric_lf_per_dex_mpc3_with, double_power_law_per_dex, double_power_law_per_mag,
};
use crate::settings::{Settings, VirialCalibration};
use crate::virial::{BroadLine, single_epoch_log_mass_msun_with, virial_log_mass_msun};

/// The name of the kernels that this build uses now.
pub(crate) fn name() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if crate::simd::avx2().is_some() {
        return "avx2";
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if crate::simd::neon().is_some() {
        return "neon";
    }
    "scalar"
}

/// The largest number of elements of one chunk.
pub(crate) const CHUNK: usize = 64;

/// The first element with an error: its index in the chunk and the error of the plain function.
pub(crate) type FirstError = Option<(usize, Error)>;

/// Writes `plain(i)` into each element `i` of `out`, and `invalid` where the plain function gives an error.
fn each<T: Copy>(
    out: &mut [T],
    invalid: T,
    plain: impl Fn(usize) -> Result<T, Error>,
) -> FirstError {
    let mut first = None;
    for (i, element) in out.iter_mut().enumerate() {
        match plain(i) {
            Ok(value) => *element = value,
            Err(error) => {
                *element = invalid;
                first = first.or(Some((i, error)));
            }
        }
    }
    first
}

pub(crate) fn virial_log_mass_msun_chunk(
    set: &VirialCalibration,
    line_width_km_s: &[f64],
    luminosity_erg_s: &[f64],
    out: &mut [f64],
) -> FirstError {
    each(out, f64::NAN, |i| {
        virial_log_mass_msun(set, line_width_km_s[i], luminosity_erg_s[i])
    })
}

pub(crate) fn single_epoch_log_mass_msun_chunk(
    settings: &Settings,
    line: BroadLine,
    line_width_km_s: &[f64],
    luminosity_erg_s: &[f64],
    out: &mut [f64],
) -> FirstError {
    each(out, f64::NAN, |i| {
        single_epoch_log_mass_msun_with(settings, line, line_width_km_s[i], luminosity_erg_s[i])
    })
}

pub(crate) fn eddington_ratio_chunk(
    settings: &Settings,
    luminosity_bol_erg_s: &[f64],
    mass_msun: &[f64],
    out: &mut [f64],
) -> FirstError {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if let Some(avx2) = crate::simd::avx2() {
        return crate::simd::eddington_ratio_chunk(
            avx2,
            settings,
            luminosity_bol_erg_s,
            mass_msun,
            out,
        );
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if let Some(neon) = crate::simd::neon() {
        return crate::simd::eddington_ratio_chunk(
            neon,
            settings,
            luminosity_bol_erg_s,
            mass_msun,
            out,
        );
    }
    eddington_ratio_scalar(settings, luminosity_bol_erg_s, mass_msun, out)
}

pub(crate) fn eddington_ratio_scalar(
    settings: &Settings,
    luminosity_bol_erg_s: &[f64],
    mass_msun: &[f64],
    out: &mut [f64],
) -> FirstError {
    each(out, f64::NAN, |i| {
        eddington_ratio_with(settings, luminosity_bol_erg_s[i], mass_msun[i])
    })
}

pub(crate) fn bolometric_luminosity_continuum_erg_s_chunk(
    settings: &Settings,
    band: ContinuumBand,
    luminosity_erg_s: &[f64],
    out: &mut [f64],
) -> FirstError {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if let Some(avx2) = crate::simd::avx2() {
        return crate::simd::bolometric_luminosity_continuum_erg_s_chunk(
            avx2,
            settings,
            band,
            luminosity_erg_s,
            out,
        );
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if let Some(neon) = crate::simd::neon() {
        return crate::simd::bolometric_luminosity_continuum_erg_s_chunk(
            neon,
            settings,
            band,
            luminosity_erg_s,
            out,
        );
    }
    bolometric_luminosity_continuum_erg_s_scalar(settings, band, luminosity_erg_s, out)
}

pub(crate) fn bolometric_luminosity_continuum_erg_s_scalar(
    settings: &Settings,
    band: ContinuumBand,
    luminosity_erg_s: &[f64],
    out: &mut [f64],
) -> FirstError {
    each(out, f64::NAN, |i| {
        bolometric_luminosity_continuum_erg_s_with(settings, band, luminosity_erg_s[i])
    })
}

pub(crate) fn nii_class_chunk(
    settings: &Settings,
    log_nii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if let Some(avx2) = crate::simd::avx2() {
        return crate::simd::nii_class_chunk(avx2, settings, log_nii_ha, log_oiii_hb, out);
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if let Some(neon) = crate::simd::neon() {
        return crate::simd::nii_class_chunk(neon, settings, log_nii_ha, log_oiii_hb, out);
    }
    nii_class_scalar(settings, log_nii_ha, log_oiii_hb, out)
}

pub(crate) fn nii_class_scalar(
    settings: &Settings,
    log_nii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    each(out, None, |i| {
        nii_class_with(settings, log_nii_ha[i], log_oiii_hb[i]).map(Some)
    })
}

pub(crate) fn sii_class_chunk(
    settings: &Settings,
    log_sii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if let Some(avx2) = crate::simd::avx2() {
        return crate::simd::sii_class_chunk(avx2, settings, log_sii_ha, log_oiii_hb, out);
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if let Some(neon) = crate::simd::neon() {
        return crate::simd::sii_class_chunk(neon, settings, log_sii_ha, log_oiii_hb, out);
    }
    sii_class_scalar(settings, log_sii_ha, log_oiii_hb, out)
}

pub(crate) fn sii_class_scalar(
    settings: &Settings,
    log_sii_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    each(out, None, |i| {
        sii_class_with(settings, log_sii_ha[i], log_oiii_hb[i]).map(Some)
    })
}

pub(crate) fn oi_class_chunk(
    settings: &Settings,
    log_oi_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if let Some(avx2) = crate::simd::avx2() {
        return crate::simd::oi_class_chunk(avx2, settings, log_oi_ha, log_oiii_hb, out);
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if let Some(neon) = crate::simd::neon() {
        return crate::simd::oi_class_chunk(neon, settings, log_oi_ha, log_oiii_hb, out);
    }
    oi_class_scalar(settings, log_oi_ha, log_oiii_hb, out)
}

pub(crate) fn oi_class_scalar(
    settings: &Settings,
    log_oi_ha: &[f64],
    log_oiii_hb: &[f64],
    out: &mut [Option<EmissionLineClass>],
) -> FirstError {
    each(out, None, |i| {
        oi_class_with(settings, log_oi_ha[i], log_oiii_hb[i]).map(Some)
    })
}

/// `parameters`: the break, the normalisation and the two slopes, in the order of the plain function.
pub(crate) fn double_power_law_per_dex_chunk(
    log_luminosity: &[f64],
    parameters: [f64; 4],
    out: &mut [f64],
) -> FirstError {
    let [log_luminosity_star, phi_star, gamma_1, gamma_2] = parameters;
    each(out, f64::NAN, |i| {
        double_power_law_per_dex(
            log_luminosity[i],
            log_luminosity_star,
            phi_star,
            gamma_1,
            gamma_2,
        )
    })
}

/// `parameters`: the break, the normalisation and the two slopes, in the order of the plain function.
pub(crate) fn double_power_law_per_mag_chunk(
    absolute_magnitude: &[f64],
    parameters: [f64; 4],
    out: &mut [f64],
) -> FirstError {
    let [magnitude_star, phi_star_per_mag, alpha, beta] = parameters;
    each(out, f64::NAN, |i| {
        double_power_law_per_mag(
            absolute_magnitude[i],
            magnitude_star,
            phi_star_per_mag,
            alpha,
            beta,
        )
    })
}

pub(crate) fn bolometric_lf_per_dex_mpc3_chunk(
    settings: &Settings,
    log_luminosity_bol_erg_s: &[f64],
    redshift: &[f64],
    out: &mut [f64],
) -> FirstError {
    each(out, f64::NAN, |i| {
        bolometric_lf_per_dex_mpc3_with(settings, log_luminosity_bol_erg_s[i], redshift[i])
    })
}
