//! The batch calls: one pointer for each input array, one length `n` for all of them, and the results
//! into a buffer of the caller. Each call does the work of the plain call for each element and gives the
//! same bits (the Rust `batch` module is the reference).
//!
//! - A pointer that is null while `n` is more than 0 gives `RM_AGN_NULL_POINTER`; a misaligned pointer
//!   gives `RM_AGN_MISALIGNED`; an `n` for which the array would be larger than `isize::MAX` bytes gives
//!   `RM_AGN_LENGTH`. After each of these the outputs are unchanged. With `n` equal to 0 the pointers of
//!   the arrays may be null; the call writes nothing and looks at no other argument.
//! - An element for which the plain call gives an error gets NaN (`RM_AGN_CLASS_NONE` for a class). The
//!   other elements get their values, and the call returns the status of the first such element, with
//!   its index in `out_failed_index` (null when the caller does not want it).
//! - The feature `simd` of this crate switches on the feature `simd` of the root crate: the results have the
//!   same bits.
//!
//! The `export_batch!` and `export_batch_class!` lines are read by `tools/gen_capi.py` for the header.
#![expect(
    clippy::multiple_unsafe_ops_per_block,
    clippy::indexing_slicing,
    clippy::many_single_char_names,
    unused_doc_comments,
    reason = "numeric code: the form of the formula"
)]

use core::ffi::{c_char, c_void};

use ricemath_agn::batch::{self as rust_batch, BatchError};
use ricemath_agn::diagnostics::EmissionLineClass;

use ricemath_agn::VirialCalibration;

use crate::calls::{band_of, line_of, set_by_key};
use crate::calls_more::{
    RM_AGN_CLASS_AMBIGUOUS, RM_AGN_CLASS_COMPOSITE, RM_AGN_CLASS_LINER, RM_AGN_CLASS_SEYFERT,
    RM_AGN_CLASS_STAR_FORMING,
};
use crate::settings::{block, guard};
use crate::status::{
    Failure, RM_AGN_LENGTH, RM_AGN_MISALIGNED, RM_AGN_NULL_POINTER, failure_of_error,
};
use crate::types::rm_agn_detail;

/// The class code of an element for which the plain call gives an error.
pub const RM_AGN_CLASS_NONE: i32 = -1;

/// The elements of one pass over a class array.
const CHUNK: usize = 64;

fn class_code(c: Option<EmissionLineClass>) -> i32 {
    match c {
        None => RM_AGN_CLASS_NONE,
        Some(EmissionLineClass::StarForming) => RM_AGN_CLASS_STAR_FORMING,
        Some(EmissionLineClass::Composite) => RM_AGN_CLASS_COMPOSITE,
        Some(EmissionLineClass::Seyfert) => RM_AGN_CLASS_SEYFERT,
        Some(EmissionLineClass::Liner) => RM_AGN_CLASS_LINER,
        Some(_) => RM_AGN_CLASS_AMBIGUOUS,
    }
}

/// Checks the length, the pointer and the alignment; nothing is read or written.
fn check<T>(p: *const T, n: usize) -> Result<(), Failure> {
    if n == 0 {
        return Ok(());
    }
    if n > isize::MAX as usize / size_of::<T>() {
        return Err(Failure::code(RM_AGN_LENGTH));
    }
    if p.is_null() {
        return Err(Failure::code(RM_AGN_NULL_POINTER));
    }
    if !p.is_aligned() {
        return Err(Failure::code(RM_AGN_MISALIGNED));
    }
    Ok(())
}

/// The status of the result of a batch call; the index of the first failed element is written.
unsafe fn finish(
    r: Result<(), BatchError>,
    out_failed_index: *mut usize,
    offset: usize,
) -> Result<(), Failure> {
    match r {
        Ok(()) => Ok(()),
        Err(BatchError::Element { index, error }) => {
            if !out_failed_index.is_null() && out_failed_index.is_aligned() {
                // SAFETY: non-null, aligned; the caller promises that it is writable.
                unsafe { out_failed_index.write(index + offset) };
            }
            Err(failure_of_error(&error))
        }
        // A length error cannot happen: all slices are made with the same `n`.
        Err(_) => Err(Failure::code(RM_AGN_LENGTH)),
    }
}

/// Runs a batch call with `f64` results.
pub(crate) unsafe fn run_f64<const K: usize>(
    inputs: [*const f64; K],
    n: usize,
    out_values: *mut f64,
    out_failed_index: *mut usize,
    detail: *mut rm_agn_detail,
    f: impl FnOnce([&[f64]; K], &mut [f64]) -> Result<Result<(), BatchError>, Failure>,
) -> i32 {
    // SAFETY: the pointers are checked before they are used; the caller promises `n` readable
    // elements for each input and `n` writable elements at `out_values`.
    unsafe {
        guard(detail, || {
            for p in inputs {
                check(p, n)?;
            }
            check(out_values, n)?;
            if n == 0 {
                return Ok(());
            }
            let slices: [&[f64]; K] =
                core::array::from_fn(|i| core::slice::from_raw_parts(inputs[i], n));
            let out = core::slice::from_raw_parts_mut(out_values, n);
            let r = f(slices, out)?;
            finish(r, out_failed_index, 0)
        })
    }
}

/// Runs a batch call with class results, in passes of at most `CHUNK` elements on the stack.
pub(crate) unsafe fn run_class(
    inputs: [*const f64; 2],
    n: usize,
    out_values: *mut i32,
    out_failed_index: *mut usize,
    detail: *mut rm_agn_detail,
    f: impl Fn([&[f64]; 2], &mut [Option<EmissionLineClass>]) -> Result<Result<(), BatchError>, Failure>,
) -> i32 {
    // SAFETY: as in `run_f64`.
    unsafe {
        guard(detail, || {
            for p in inputs {
                check(p, n)?;
            }
            check(out_values, n)?;
            if n == 0 {
                return Ok(());
            }
            let a = core::slice::from_raw_parts(inputs[0], n);
            let b = core::slice::from_raw_parts(inputs[1], n);
            let out = core::slice::from_raw_parts_mut(out_values, n);
            let mut first: Option<(usize, Failure)> = None;
            let mut start = 0;
            while start < n {
                let len = CHUNK.min(n - start);
                let mut buffer = [None; CHUNK];
                let r = f(
                    [&a[start..start + len], &b[start..start + len]],
                    &mut buffer[..len],
                )?;
                for (o, c) in out[start..start + len].iter_mut().zip(&buffer[..len]) {
                    *o = class_code(*c);
                }
                if let (None, Err(BatchError::Element { index, error })) = (&first, r) {
                    first = Some((start + index, failure_of_error(&error)));
                }
                start += len;
            }
            match first {
                None => Ok(()),
                Some((index, failure)) => {
                    if !out_failed_index.is_null() && out_failed_index.is_aligned() {
                        out_failed_index.write(index);
                    }
                    Err(failure)
                }
            }
        })
    }
}

/// A batch call with `double` results.
macro_rules! export_batch {
    // The settings block first.
    ($(#[$m:meta])* $name:ident(settings; $($e:ident => $c:path),*; $($i:ident),+; $($s:ident),*) => $f:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// `settings` must be a block made by `rm_agn_settings_default`; each input must be null (only for
        /// `n` 0) or point to `n` readable `double`; `out_values` must be null (only for `n` 0) or point to
        /// `n` writable `double`; `out_failed_index` and `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $($e: i32,)*
            $($i: *const f64,)+
            $($s: f64,)*
            n: usize,
            out_values: *mut f64,
            out_failed_index: *mut usize,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: see the function contract; `run_f64` checks the pointers.
            unsafe {
                run_f64([$($i),+], n, out_values, out_failed_index, detail, |[$($i),+], o| {
                    let st = block(settings)?;
                    Ok($f(st, $($c($e)?,)* $($i,)+ $($s,)* o))
                })
            }
        }
    };
    // A calibration set by its key first.
    ($(#[$m:meta])* $name:ident(key; ; $($i:ident),+; ) => $f:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// `set_key` must have `set_key_len` readable bytes; each input must be null (only for `n` 0) or
        /// point to `n` readable `double`; `out_values` must be null (only for `n` 0) or point to `n`
        /// writable `double`; `out_failed_index` and `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            set_key: *const c_char,
            set_key_len: usize,
            $($i: *const f64,)+
            n: usize,
            out_values: *mut f64,
            out_failed_index: *mut usize,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: see the function contract; `run_f64` checks the pointers.
            unsafe {
                run_f64([$($i),+], n, out_values, out_failed_index, detail, |[$($i),+], o| {
                    let set = set_by_key(set_key, set_key_len, VirialCalibration::by_key)?;
                    Ok($f(&set, $($i,)+ o))
                })
            }
        }
    };
    // No settings.
    ($(#[$m:meta])* $name:ident(none; ; $($i:ident),+; $($s:ident),*) => $f:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// Each input must be null (only for `n` 0) or point to `n` readable `double`; `out_values` must be
        /// null (only for `n` 0) or point to `n` writable `double`; `out_failed_index` and `detail` must be
        /// null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($i: *const f64,)+
            $($s: f64,)*
            n: usize,
            out_values: *mut f64,
            out_failed_index: *mut usize,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: see the function contract; `run_f64` checks the pointers.
            unsafe {
                run_f64([$($i),+], n, out_values, out_failed_index, detail, |[$($i),+], o| {
                    Ok($f($($i,)+ $($s,)* o))
                })
            }
        }
    };
}

/// A batch call with class results (`int32_t`).
macro_rules! export_batch_class {
    ($(#[$m:meta])* $name:ident(settings; ; $a:ident, $b:ident; ) => $f:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// `settings` must be a block made by `rm_agn_settings_default`; each input must be null (only for
        /// `n` 0) or point to `n` readable `double`; `out_values` must be null (only for `n` 0) or point to
        /// `n` writable `int32_t`; `out_failed_index` and `detail` must be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *const c_void,
            $a: *const f64,
            $b: *const f64,
            n: usize,
            out_values: *mut i32,
            out_failed_index: *mut usize,
            detail: *mut rm_agn_detail,
        ) -> i32 {
            // SAFETY: see the function contract; `run_class` checks the pointers.
            unsafe {
                run_class([$a, $b], n, out_values, out_failed_index, detail, |[$a, $b], o| {
                    let st = block(settings)?;
                    Ok($f(st, $a, $b, o))
                })
            }
        }
    };
}

// ---- virial ----

/// For each element: the log mass in solar masses of a virial set (key), as `rm_agn_virial_log_mass_msun`.
export_batch!(rm_agn_virial_log_mass_msun_batch(key; ; line_width_km_s, luminosity_erg_s; ) => rust_batch::virial_log_mass_msun_batch);
/// For each element: the log mass in solar masses of the set of the settings block for a line, as `rm_agn_single_epoch_log_mass_msun_with`.
export_batch!(rm_agn_single_epoch_log_mass_msun_batch(settings; line => line_of; line_width_km_s, luminosity_erg_s; ) => rust_batch::single_epoch_log_mass_msun_batch);

// ---- eddington and bolometric ----

/// For each element: the Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.
export_batch!(rm_agn_eddington_ratio_batch(settings; ; luminosity_bol_erg_s, mass_msun; ) => rust_batch::eddington_ratio_batch);
/// For each element: the bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*').
export_batch!(rm_agn_bolometric_luminosity_continuum_erg_s_batch(settings; band => band_of; luminosity_erg_s; ) => rust_batch::bolometric_luminosity_continuum_erg_s_batch);

// ---- emission-line diagrams ----

/// For each element: the class ('RM_AGN_CLASS_*') in the [N II] diagram.
export_batch_class!(rm_agn_nii_class_batch(settings; ; log_nii_ha, log_oiii_hb; ) => rust_batch::nii_class_batch);
/// For each element: the class ('RM_AGN_CLASS_*') in the [S II] diagram.
export_batch_class!(rm_agn_sii_class_batch(settings; ; log_sii_ha, log_oiii_hb; ) => rust_batch::sii_class_batch);
/// For each element: the class ('RM_AGN_CLASS_*') in the [O I] diagram.
export_batch_class!(rm_agn_oi_class_batch(settings; ; log_oi_ha, log_oiii_hb; ) => rust_batch::oi_class_batch);

// ---- luminosity functions ----

/// For each element: the double power law per dex; the four parameters are the same for the whole array.
export_batch!(rm_agn_double_power_law_per_dex_batch(none; ; log_luminosity; log_luminosity_star, phi_star, gamma_1, gamma_2) => rust_batch::double_power_law_per_dex_batch);
/// For each element: the double power law per magnitude; the four parameters are the same for the whole array.
export_batch!(rm_agn_double_power_law_per_mag_batch(none; ; absolute_magnitude; magnitude_star, phi_star_per_mag, alpha, beta) => rust_batch::double_power_law_per_mag_batch);
/// For each element: the bolometric quasar luminosity function per dex per Mpc^3 (log10 of erg/s and redshift).
export_batch!(rm_agn_bolometric_lf_per_dex_mpc3_batch(settings; ; log_luminosity_bol_erg_s, redshift; ) => rust_batch::bolometric_lf_per_dex_mpc3_batch);
