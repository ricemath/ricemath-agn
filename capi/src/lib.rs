//! C interface of `ricemath-agn`.
//!
//! Each export is named `rm_agn_<name>` and returns an `int32_t` status (0 is success). The code does not
//! allocate memory, keeps no state between calls and lets no panic cross the boundary. `unsafe` is only at
//! the C boundary, each time with a `// SAFETY:` comment. The header is `include/ricemath_agn.h`; it is
//! written by `tools/gen_capi.py` from these sources.
pub mod batch;
pub mod calls;
pub mod calls_more;
pub mod calls_u;
pub mod settings;
pub mod status;
pub mod types;

pub mod number_forms;
pub mod number_forms_generated;
