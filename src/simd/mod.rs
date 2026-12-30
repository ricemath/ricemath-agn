//! Vector kernels of the batch calls, behind the cargo feature `simd`. Each kernel gives the bits of the
//! scalar kernel in `src/batch/kernel.rs`: no fused multiply-add and no reordered sum, and a group of
//! elements that is not an ordinary finite case goes through the scalar kernel.

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "x86_64")]
pub(crate) use x86_64::{
    avx2, bolometric_luminosity_continuum_erg_s_chunk, eddington_ratio_chunk, nii_class_chunk,
    oi_class_chunk, sii_class_chunk,
};

#[cfg(target_arch = "aarch64")]
mod aarch64;

#[cfg(target_arch = "aarch64")]
pub(crate) use aarch64::{
    bolometric_luminosity_continuum_erg_s_chunk, eddington_ratio_chunk, neon, nii_class_chunk,
    oi_class_chunk, sii_class_chunk,
};
