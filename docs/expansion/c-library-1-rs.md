# C library, part 1: status codes and settings

Crate `ricemath-agn-capi` (folder `capi/`, library `ricemath_agn_capi`, staticlib, cdylib and rlib, not published).
Header: `capi/include/ricemath_agn.h`, written by `tools/gen_capi.py`; the gate runs it with `--check`.

## Rules
- Each export is `rm_agn_<name>` and returns an `int32_t` status. 0 is success.
- No allocation, no thread-local state; a panic is caught and gives `RM_AGN_INTERNAL`.
- After an error the outputs are unchanged. The last argument, `rm_agn_detail*`, may be null; it is written on error only.
- Text is a pointer and a length in bytes. Text results (info, detail) point to static text without a final zero.
- `unsafe` only at the C boundary, each time with a `// SAFETY:` comment.

## Status codes
0 ok; 1 null pointer; 2 internal; 3 bad UTF-8; 4 misaligned block; 5 buffer too small;
10-11 `Error` (out of range, not finite); 20-22 `UncertainError` (bad std dev, bad correlation, unavailable);
30-39 `ConfigErrorKind` in the order of the enum.

## Settings
The caller owns a block of `rm_agn_settings_size` bytes with the alignment `rm_agn_settings_align`.
Calls: `_default`, `_get`, `_set`, `_set_fraction`, `_set_named`, `_apply_yaml`, `_apply_env_text`,
`_apply_env_var`, `_yaml` (writes text and a final zero, gives the needed size), `_fingerprint`, `_validate`,
`_info_count` and `_info`. Each calls the function of the same name in `settings` or `config`.
Structs: `rm_agn_measured`, `rm_agn_uncertain`, `rm_agn_budget` (for the calls of later tasks), `rm_agn_setting_info`, `rm_agn_detail`.

## Tests
- `capi/tests/config_cases.rs`: each line of `spec/config_cases.tsv` through the C calls, compared with the Rust result; null pointers; short buffer.
- `capi/tests/smoke.c`: C99 program, compiled and run by `tools/gate.sh`.

## Left out
The calls of the formula modules (they come in later tasks). Header checks with C++ and other compilers.
