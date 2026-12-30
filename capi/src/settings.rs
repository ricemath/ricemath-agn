//! The settings record as an opaque block of the caller. Each call goes to the functions of the modules
//! `settings` and `config` of the root crate; there is no second parser.
//!
//! Text arguments are a pointer and a length in bytes (UTF-8, no terminating zero needed). The detail
//! argument may be null; it is written only when the status is not 0. After an error the outputs are
//! unchanged.

#![expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "C interface: one raw pointer read and one write form one step"
)]

use core::ffi::{c_char, c_void};
use core::fmt::{self, Write};
use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use ricemath_agn::Settings;
use ricemath_agn::uncertain::Measured;

use crate::status::{
    Failure, RM_AGN_BAD_UTF8, RM_AGN_BUFFER_TOO_SMALL, RM_AGN_CONFIG_NEGATIVE_STD_DEV,
    RM_AGN_INTERNAL, RM_AGN_MISALIGNED, RM_AGN_NULL_POINTER, RM_AGN_OK, RM_AGN_OUT_OF_RANGE,
};
use crate::types::{rm_agn_detail, rm_agn_measured, rm_agn_setting_info};

type Outcome = Result<(), Failure>;

/// Runs `f`, catches a panic, and writes the detail on failure.
pub(crate) unsafe fn guard(detail: *mut rm_agn_detail, f: impl FnOnce() -> Outcome) -> i32 {
    let failure = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => return RM_AGN_OK,
        Ok(Err(failure)) => failure,
        Err(_) => Failure::code(RM_AGN_INTERNAL),
    };
    if !detail.is_null() && detail.is_aligned() {
        // SAFETY: the caller gave a non-null, aligned pointer to a writable `rm_agn_detail`.
        unsafe { detail.write(failure.detail) };
    }
    failure.status
}

fn static_text(s: &'static str) -> (*const c_char, usize) {
    (s.as_ptr().cast(), s.len())
}

/// A text argument as `&str`.
pub(crate) unsafe fn text<'a>(p: *const c_char, len: usize) -> Result<&'a str, Failure> {
    if p.is_null() {
        return Err(Failure::code(RM_AGN_NULL_POINTER));
    }
    // SAFETY: the caller promises `len` readable bytes at `p`.
    let bytes = unsafe { core::slice::from_raw_parts(p.cast::<u8>(), len) };
    core::str::from_utf8(bytes).map_err(|_| Failure::code(RM_AGN_BAD_UTF8))
}

/// A checked pointer to the settings block, for reading.
pub(crate) unsafe fn block<'a>(p: *const c_void) -> Result<&'a Settings, Failure> {
    if p.is_null() {
        return Err(Failure::code(RM_AGN_NULL_POINTER));
    }
    let q = p.cast::<Settings>();
    if !q.is_aligned() {
        return Err(Failure::code(RM_AGN_MISALIGNED));
    }
    // SAFETY: the block is non-null, aligned, and the caller made it with `rm_agn_settings_default`.
    Ok(unsafe { &*q })
}

/// A checked pointer to the settings block, for writing.
unsafe fn block_mut<'a>(p: *mut c_void) -> Result<&'a mut Settings, Failure> {
    if p.is_null() {
        return Err(Failure::code(RM_AGN_NULL_POINTER));
    }
    let q = p.cast::<Settings>();
    if !q.is_aligned() {
        return Err(Failure::code(RM_AGN_MISALIGNED));
    }
    // SAFETY: the block is non-null, aligned, and the caller made it with `rm_agn_settings_default`.
    Ok(unsafe { &mut *q })
}

/// A checked output pointer.
pub(crate) unsafe fn out<'a, T>(p: *mut T) -> Result<&'a mut T, Failure> {
    if p.is_null() {
        return Err(Failure::code(RM_AGN_NULL_POINTER));
    }
    if !p.is_aligned() {
        return Err(Failure::code(RM_AGN_MISALIGNED));
    }
    // SAFETY: non-null, aligned, and the caller promises that it is writable.
    Ok(unsafe { &mut *p })
}

/// Gives the size in bytes of the settings block.
///
/// # Safety
/// `out_size` must be null or point to a writable `size_t`; `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_size(
    out_size: *mut usize,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: the pointers are checked in `out`; the caller promises they are writable.
    unsafe {
        guard(detail, || {
            *out(out_size)? = size_of::<Settings>();
            Ok(())
        })
    }
}

/// Gives the alignment in bytes of the settings block.
///
/// # Safety
/// `out_align` must be null or point to a writable `size_t`; `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_align(
    out_align: *mut usize,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: the pointers are checked in `out`; the caller promises they are writable.
    unsafe {
        guard(detail, || {
            *out(out_align)? = align_of::<Settings>();
            Ok(())
        })
    }
}

/// Writes the default settings into the block. The block has `rm_agn_settings_size` bytes and the
/// alignment of `rm_agn_settings_align`.
///
/// # Safety
/// `settings` must be null or point to writable memory of the size and alignment of the block.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_default(
    settings: *mut c_void,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: the pointers are checked; the caller promises the block is writable.
    unsafe {
        guard(detail, || {
            if settings.is_null() {
                return Err(Failure::code(RM_AGN_NULL_POINTER));
            }
            let q = settings.cast::<Settings>();
            if !q.is_aligned() {
                return Err(Failure::code(RM_AGN_MISALIGNED));
            }
            // `write` does not read the old (maybe uninitialised) bytes.
            q.write(Settings::DEFAULT);
            Ok(())
        })
    }
}

/// Reads a value and its standard deviation by key (`Settings::get`). A key `name_sd` gives the
/// standard deviation of `name` as the value.
///
/// # Safety
/// The pointers must be null or valid as the argument names say; `key` has `key_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_get(
    settings: *const c_void,
    key: *const c_char,
    key_len: usize,
    out_value: *mut rm_agn_measured,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block(settings)?;
            let k = text(key, key_len)?;
            let o = out(out_value)?;
            let m = s.get(k).ok_or_else(|| Failure::from(unknown_key()))?;
            *o = m.into();
            Ok(())
        })
    }
}

fn unknown_key() -> ricemath_agn::ConfigError {
    ricemath_agn::ConfigError {
        kind: ricemath_agn::ConfigErrorKind::UnknownKey,
        line: 0,
        start: 0,
        end: 0,
    }
}

/// Sets a value and its standard deviation by key (`Settings::set`). With a key `name_sd` the standard
/// deviation of `name` becomes `value`.
///
/// # Safety
/// The pointers must be null or valid as the argument names say; `key` has `key_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_set(
    settings: *mut c_void,
    key: *const c_char,
    key_len: usize,
    value: f64,
    std_dev: f64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block_mut(settings)?;
            let k = text(key, key_len)?;
            let m = Measured::new(value, std_dev)
                .map_err(|_| Failure::code(RM_AGN_CONFIG_NEGATIVE_STD_DEV))?;
            s.set(k, m).map_err(Failure::from)
        })
    }
}

/// Sets a value by key to the fraction `num / den` with standard deviation 0 (`Settings::set_fraction`).
///
/// # Safety
/// The pointers must be null or valid as the argument names say; `key` has `key_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_set_fraction(
    settings: *mut c_void,
    key: *const c_char,
    key_len: usize,
    num: i64,
    den: i64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block_mut(settings)?;
            let k = text(key, key_len)?;
            s.set_fraction(k, num, den).map_err(Failure::from)
        })
    }
}

/// Selects a named set for a set field (`Settings::set_named`).
///
/// # Safety
/// The pointers must be null or valid as the argument names say; each text has its length in bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_set_named(
    settings: *mut c_void,
    key: *const c_char,
    key_len: usize,
    set_key: *const c_char,
    set_key_len: usize,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block_mut(settings)?;
            let k = text(key, key_len)?;
            let n = text(set_key, set_key_len)?;
            s.set_named(k, n).map_err(Failure::from)
        })
    }
}

/// Applies the text of a `.yml` file, section `agn` (`Settings::apply_yaml`). Gives the number of lines
/// that it applied. Nothing changes on error.
///
/// # Safety
/// The pointers must be null or valid as the argument names say; `yaml` has `yaml_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_apply_yaml(
    settings: *mut c_void,
    yaml: *const c_char,
    yaml_len: usize,
    out_applied: *mut usize,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block_mut(settings)?;
            let t = text(yaml, yaml_len)?;
            let o = out(out_applied)?;
            *o = s.apply_yaml(t).map_err(Failure::from)?;
            Ok(())
        })
    }
}

/// Applies the text of a `.env` file (`Settings::apply_env_text`). Gives the number of lines that it
/// applied. Nothing changes on error.
///
/// # Safety
/// The pointers must be null or valid as the argument names say; `env_text` has `env_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_apply_env_text(
    settings: *mut c_void,
    env_text: *const c_char,
    env_len: usize,
    out_applied: *mut usize,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block_mut(settings)?;
            let t = text(env_text, env_len)?;
            let o = out(out_applied)?;
            *o = s.apply_env_text(t).map_err(Failure::from)?;
            Ok(())
        })
    }
}

/// Applies one environment variable (`Settings::apply_env_var`). `out_applied` is 1 when the name is for
/// this library and 0 when it is not.
///
/// # Safety
/// The pointers must be null or valid as the argument names say; each text has its length in bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_apply_env_var(
    settings: *mut c_void,
    name: *const c_char,
    name_len: usize,
    value: *const c_char,
    value_len: usize,
    out_applied: *mut i32,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block_mut(settings)?;
            let n = text(name, name_len)?;
            let v = text(value, value_len)?;
            let o = out(out_applied)?;
            *o = i32::from(s.apply_env_var(n, v).map_err(Failure::from)?);
            Ok(())
        })
    }
}

/// Writes into a caller buffer and counts all bytes.
struct BufferWriter {
    buffer: *mut u8,
    capacity: usize,
    total: usize,
}

impl Write for BufferWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.total + s.len();
        if end <= self.capacity {
            // SAFETY: `total + len <= capacity`, and the caller promises `capacity` writable bytes.
            unsafe {
                core::ptr::copy_nonoverlapping(s.as_ptr(), self.buffer.add(self.total), s.len());
            }
        }
        self.total = end;
        Ok(())
    }
}

/// Writes the settings as config text, with a final zero byte, into the buffer of the caller. `out_needed`
/// is the size that the text and the zero byte need. When `capacity` is less than that, the status is
/// `RM_AGN_BUFFER_TOO_SMALL`, `out_needed` is set, and the buffer holds an incomplete text that must not
/// be used.
///
/// # Safety
/// The pointers must be null or valid as the argument names say; `buffer` has `capacity` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_yaml(
    settings: *const c_void,
    buffer: *mut c_char,
    capacity: usize,
    out_needed: *mut usize,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block(settings)?;
            let o = out(out_needed)?;
            if buffer.is_null() {
                return Err(Failure::code(RM_AGN_NULL_POINTER));
            }
            let mut w = BufferWriter {
                buffer: buffer.cast(),
                capacity,
                total: 0,
            };
            write!(w, "{}", s.yaml()).map_err(|_| Failure::code(RM_AGN_INTERNAL))?;
            let needed = w.total + 1;
            *o = needed;
            if needed > capacity {
                return Err(Failure::code(RM_AGN_BUFFER_TOO_SMALL));
            }
            buffer.add(w.total).write(0);
            Ok(())
        })
    }
}

/// Gives the fingerprint of the settings (`Settings::fingerprint`, FNV-1a 64 bit of the config text).
///
/// # Safety
/// The pointers must be null or valid as the argument names say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_fingerprint(
    settings: *const c_void,
    out_fingerprint: *mut u64,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: every pointer is checked by the helpers before use.
    unsafe {
        guard(detail, || {
            let s = block(settings)?;
            *out(out_fingerprint)? = s.fingerprint();
            Ok(())
        })
    }
}

/// Checks that each value is finite and in its range (`Settings::validate`).
///
/// # Safety
/// The pointers must be null or valid as the argument names say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_validate(
    settings: *const c_void,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: the pointer is checked by `block`.
    unsafe {
        guard(detail, || {
            block(settings)?.validate().map_err(Failure::from)
        })
    }
}

/// Gives the number of settings that `rm_agn_settings_info` describes.
///
/// # Safety
/// `out_count` must be null or point to a writable `size_t`; `detail` must be null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_info_count(
    out_count: *mut usize,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: the pointers are checked in `out`.
    unsafe {
        guard(detail, || {
            *out(out_count)? = Settings::info().len();
            Ok(())
        })
    }
}

/// Describes the setting with this index (`Settings::info`): key, unit, citation, locator and text. The
/// text pointers are static and have no terminating zero. An index that is too large gives
/// `RM_AGN_OUT_OF_RANGE`.
///
/// # Safety
/// `out_info` must be null or point to a writable `rm_agn_setting_info`; `detail` null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_agn_settings_info(
    index: usize,
    out_info: *mut rm_agn_setting_info,
    detail: *mut rm_agn_detail,
) -> i32 {
    // SAFETY: the pointer is checked in `out`.
    unsafe {
        guard(detail, || {
            let o = out(out_info)?;
            let i = Settings::info().get(index).ok_or_else(|| {
                let mut f = Failure::code(RM_AGN_OUT_OF_RANGE);
                (f.detail.argument, f.detail.argument_len) = static_text("index");
                f
            })?;
            let (key, key_len) = static_text(i.key);
            let (unit, unit_len) = static_text(i.unit);
            let (citation, citation_len) = static_text(i.citation);
            let (locator, locator_len) = static_text(i.locator);
            let (text, text_len) = static_text(i.text);
            *o = rm_agn_setting_info {
                key,
                key_len,
                unit,
                unit_len,
                citation,
                citation_len,
                locator,
                locator_len,
                text,
                text_len,
                exact: i32::from(i.exact),
            };
            Ok(())
        })
    }
}
