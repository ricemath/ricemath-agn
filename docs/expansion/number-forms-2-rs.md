# Virial and X-ray number forms

The eleven plain functions in `virial` and five in `xray` now have generated
`name_f32` and `name_ratio` functions at their existing module paths. The plain
functions, signatures and fixtures are unchanged. `src/lib.rs` exports modules
rather than individual mathematical functions, so no additional root exports
are needed.

The f32 forms widen their inputs to f64, call the plain function, then round the
result once to f32. The ratio forms accept i32, u32, i64, u64, Fraction and
(numerator, denominator) pairs of i64. They return f64 except for
`rest_frame_lag_days_ratio`, which returns `Result<Fraction, Error>` and evaluates
`lag_observed_days / (1 + redshift)` with checked fraction arithmetic.

All 16 generated comparison tests passed: rounded ratios agree exactly with
the plain function on the list examples, and f32 results have the same bits as
the widened plain call rounded to f32. The exact lag comparison also passed.
The existing virial, X-ray/radio, plain API and edge-input tests passed.
Additional Rust tests cover mixed integer widths, invalid denominators, invalid
ranges and NaN. This is example and regression coverage, not a bound on error
across the full input domain.

No generated form was disabled. The six settings-taking plain functions have
no separately named `_with_u` form; each list names the existing `_u` call that
accepts caller settings. The functions involving settings, logarithms, general
powers or pi retain rounded ratio results. Small valid luminosities and
distances keep generated comparison examples within the generator's integer
and f32 result ranges; these examples do not assert calibration validity.
Other modules, language bindings and the joined number-form list are left to
their respective tasks. The bibliography scanner excludes only src/generated/;
hand-written function citation checks remain active. Other function readers
already use top-level source files, bibliography entries or the unchanged C
header and therefore do not encounter these generated declarations.

The full gate is reserved for merge tests by this task's execution rules.
