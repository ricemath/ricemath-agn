//! WebAssembly build of `ricemath-agn` for `wasm32-unknown-unknown`, with named exports and no
//! wasm-bindgen.
//!
//! The exports are the calls of `ricemath-agn-capi`, with the same names (`rm_agn_<name>`), the same
//! arguments and the same status codes: the plain, `_with`, `_u`, `_propagate` and `_budget` calls, the
//! batch calls and the settings calls. A pointer is an offset in the linear memory of the module and
//! `size_t` is a 32-bit integer. Config text goes in as bytes and written text comes out in a buffer of
//! the caller (`rm_agn_settings_yaml`).
//!
//! Memory of the caller: `rm_agn_wasm_alloc` gives a block and `rm_agn_wasm_free` takes it back. A
//! wrong length or an unknown block gives a status code and never a trap.
use std::sync::Mutex;

/// The calls of the C interface. The glob use keeps each `rm_agn_*` export in the module.
pub use ricemath_agn_capi::batch::*;
pub use ricemath_agn_capi::calls::*;
pub use ricemath_agn_capi::calls_more::*;
pub use ricemath_agn_capi::calls_u::*;
pub use ricemath_agn_capi::settings::*;
pub use ricemath_agn_capi::status::{
    RM_AGN_LENGTH, RM_AGN_NULL_POINTER, RM_AGN_OK, RM_AGN_OUT_OF_RANGE,
};

/// The blocks that `rm_agn_wasm_alloc` gave and that are not yet freed: address and length.
static BLOCKS: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

/// The alignment of each block.
const ALIGN: usize = 16;

fn layout(len: usize) -> Option<core::alloc::Layout> {
    core::alloc::Layout::from_size_align(len.max(1), ALIGN).ok()
}

/// Gives a block of `len` bytes (filled with zero, aligned to 16 bytes) and returns its address, an
/// offset in the module memory. It returns 0 (no block) when `len` is zero or too big or when no memory
/// is left.
#[unsafe(no_mangle)]
pub extern "C" fn rm_agn_wasm_alloc(len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let Some(l) = layout(len) else {
        return 0;
    };
    // SAFETY: the layout has a non-zero size.
    let p = unsafe { std::alloc::alloc_zeroed(l) };
    if p.is_null() {
        return 0;
    }
    if let Ok(mut b) = BLOCKS.lock() {
        b.push((p as usize, len));
    }
    p as usize
}

/// Takes a block back. The `ptr` and `len` must be the values of the call to `rm_agn_wasm_alloc`. An
/// unknown block gives `RM_AGN_NULL_POINTER`; a wrong length gives `RM_AGN_LENGTH` and the block stays.
#[unsafe(no_mangle)]
pub extern "C" fn rm_agn_wasm_free(ptr: usize, len: usize) -> i32 {
    let Ok(mut b) = BLOCKS.lock() else {
        return RM_AGN_OUT_OF_RANGE;
    };
    let Some(i) = b.iter().position(|&(p, _)| p == ptr) else {
        return RM_AGN_NULL_POINTER;
    };
    if b.get(i).map(|e| e.1) != Some(len) {
        return RM_AGN_LENGTH;
    }
    b.swap_remove(i);
    drop(b);
    if let Some(l) = layout(len) {
        // SAFETY: the address and the layout are those of the `alloc_zeroed` call in `rm_agn_wasm_alloc`,
        // and the block was in the list, so it is freed once.
        unsafe { std::alloc::dealloc(ptr as *mut u8, l) };
    }
    RM_AGN_OK
}

/// Gives the number of blocks that are not freed (for tests of the caller).
#[unsafe(no_mangle)]
pub extern "C" fn rm_agn_wasm_blocks() -> usize {
    BLOCKS.lock().map_or(0, |b| b.len())
}
