# WebAssembly build

`wasm/` is the crate `ricemath-agn-wasm` (`publish = false`) for `wasm32-unknown-unknown`. It has named
exports and no wasm-bindgen. Build the file with `sh wasm/build.sh`; it writes `wasm/ricemath_agn.wasm`
(not in git). The script stops with an error when the Rust target is missing.
The Fortran package in `fortran/` uses the C library, not this build.

## Exports

Each call of the C interface (docs/c-api.md) is an export with the same name, arguments and status
codes: the plain, `_with`, `_u`, `_propagate` and `_budget` calls, the batch calls and the settings
calls. A pointer is an offset in the module memory (`memory`); `size_t` is 32 bits. Config text goes in
as bytes (`rm_agn_settings_apply_yaml`, `rm_agn_settings_apply_env_text`) and text comes out in a buffer
of the caller (`rm_agn_settings_yaml`; a small buffer gives status 5 and the needed size).

## Memory of the caller

- `rm_agn_wasm_alloc(len) -> ptr` gives a zeroed block aligned to 16 bytes; 0 means no block.
- `rm_agn_wasm_free(ptr, len) -> status` takes it back: status 6 for a wrong length (the block stays),
  1 for an unknown block, 0 for success. No wrong length gives a trap.
- `rm_agn_wasm_blocks() -> count` is the number of blocks not freed.

## Tests

`RM_AGN_BITS_OUT=<file> cargo test -p ricemath-agn-wasm` runs the host tests and writes the bits of the
Rust calls for the rows of tests/data/*.tsv (calls with no set) and the cases of spec/config_cases.tsv.
`node wasm/tests/replay.mjs wasm/ricemath_agn.wasm <file>` replays the same rows through the module and
compares the bits. tools/gate.sh runs both.

## Open

The Node replay covers the set-free reference rows and all config cases. The other calls are checked
to be exports of the module (the list is the header capi/include/ricemath_agn.h); their values are
those of the C interface tests.

The Java package `com.ricemath.agn` (`java/`) has the same function names, settings and errors: see `java/README.md`.

## Excel

`excel-xll/` is a native Windows add-in over the C library, not a WebAssembly module. It replays the same reference data. See `excel-xll/README.md`.

The Perl package `Math::RiceMath::Agn` (`perl/`) uses the C interface, not this build; see `perl/README.md`.

The same library is available in C# (`csharp/`); see `csharp/README.md`.

The Excel (Office.js) package in `excel/` loads this module through `wasm/js/`; see `excel/README.md`.

The COBOL package (`cobol/`) calls the C library, not this module; see `cobol/README.md`.

The Ada library (`ada/`) is written in Ada and does not call this module; see `ada/README.md`.

The MATLAB and GNU Octave package `ricemath.agn` (`matlab/`) has the same function names and settings.

The Go package (`go/`) is pure Go and does not use this module; see `go/README.md`.
