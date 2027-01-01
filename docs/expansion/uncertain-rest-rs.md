# Uncertainty forms audit

The 38 numeric settings variants named by AGN-UNCERTAIN-REST-1 already have
analytic uncertainty forms. Their number-form lists identify the existing
`name_u(settings, measured_inputs...)` call, with the same settings as
`name_with(settings, plain_inputs...)`. No signature or formula was added.

| Module | Numeric settings variants already covered | Reference tests |
|---|---:|---|
| bolometric | 6 | tests/bolometric.rs |
| diagnostics | 2 | tests/diagnostics.rs |
| eddington | 10 | tests/eddington.rs, tests/thin_disc.rs, tests/thin_disc_dimensionless.rs |
| lf | 2 | tests/lf.rs |
| outflow | 6 | tests/outflow.rs |
| radio | 4 | tests/xray_radio.rs |
| scaling | 2 | tests/scaling.rs |
| virial | 4 | tests/virial.rs |
| xray | 2 | tests/xray_radio.rs |

The existing reference tests compare analytic partial derivatives and propagated
settings deviations with generated high-precision oracle data. Their derivative
limits are 1e-9 relative, with the absolute tolerance documented in each test
where a derivative can approach zero. The tests also exercise fixed-seed Monte
Carlo comparisons, domain warnings and unavailable results. No new accuracy
claim or numerical approximation is introduced by this documentation correction.

The seven named classification functions return discrete emission-line classes.
Their omission reason is `uncertain: the result is a discrete class`. The list
previously referred the three settings variants to nonexistent uncertainty forms;
these entries now give the discrete-class reason. The same correction applies to
`combined_class_with`, whose base function is among the seven named classifiers.
The regression in tests/diagnostics.rs checks all eight classifier entries.

No numeric form remains to implement for the named functions. No numeric slopes,
new public functions, language exports, settings, fixtures or plain results were
added or changed. The full project gate is reserved for merge testing.

Validation: the focused `mw-test --full` run passed all 14 selected Rust test
targets in 21 seconds, including the classifier regression, the numeric oracle
and Monte Carlo tests, number-form tests, documentation examples and user-page
tests. The bibliography, complete number-form check, lint standard, exact-number
check, function specifications, formatting, ruff and diagnostics clippy also
passed. The regression failed on the old `nii_class_with` reason before the fix.
