# WebAssembly package @ricemath/agn (JavaScript)

New files: `wasm/js/` (`index.js`, `runtime.js`, `calls.js`, `index.d.ts`, `package.json`, `README.md`,
`tsconfig.json`, `test/`), `tools/gen_wasm_js.py`.

- `calls.js` and `index.d.ts` are written by `tools/gen_wasm_js.py` from `capi/include/ricemath_agn.h`;
  the gate runs it with `--check`. The 65 function names, the `_with`, `_u`, `_budget` and `_batch` forms
  come from the header, so they follow the Rust names (`eddington_ratio` is `eddingtonRatio`).
- `runtime.js` (hand written): `init(bytes)`, the arena of memory that goes back after each call, the
  class `Settings`, the class `AgnError` (kind, status, argument, reason, line, batch index).
- The package reads no file and no environment. The gate runs `tsc --strict` on `index.d.ts` and the test
  file, `test/agn.test.mjs` (names against the spec and the header, reference rows, errors, memory, settings)
  and `test/readme.mjs` (the example of the user page and its output).

Left out: the 50 `_propagate` calls (correlations and gradients), the `Settings` calls
`set_fraction`, `apply_env_var`, `validate` and `info`, and the licence files in the package folder.
