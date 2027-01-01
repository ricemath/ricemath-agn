# MATLAB language gaps

New calls in `ricemath.agn`:

- `settings_fingerprint(s)` returns the C fingerprint as `uint64`.
- `settings_set_fraction(s, key, numerator, denominator)` returns a copy of the settings. It passes `int64` integers to the C core, which requires magnitudes at most 2^53 and a positive denominator.
- `settings_validate(s)` returns true or raises the C configuration error.

The settings replay reads the generated `tests/data/plain_api.tsv` values: fingerprint comparison is exact in uint64, and fraction value and standard deviation comparisons are exact in double. Ten batch interfaces use the existing plain MATLAB calls with array arguments. Their replay uses generated plain API rows and named-set virial rows, with relative tolerance 1e-12 (absolute tolerance 1e-12 below unit magnitude); it also checks row, column and empty-array shapes.

Fourteen budget records and five aggregate or record conversions remain excluded by the existing scalar MEX dispatcher. Their individual technical reasons are recorded in `docs/language-coverage.md` and the generated MATLAB README. The uncertain calls provide totals, not a decomposition of a budget. No Rust formula, C header or fixture changed.
