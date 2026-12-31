# Number forms, part 1

The per-module lists in `docs/number-forms/` describe the forms of bolometric,
diagnostics, eddington, exact, lf, outflow, radio, scaling, settings and uncertain.
The generated signatures live in `src/generated/`; existing public functions
and their input validation remain unchanged. Module paths export the new forms.
The crate root exports types, so it needs no additional function re-exports.

A generated `name_f32` accepts scalar `f32` inputs and calculates with `f64`, then
rounds a scalar result once. Structures keep their existing numeric types.
A generated `name_ratio` accepts `impl ExactNumber`, including 32- and 64-bit
integers, integer pairs and `Fraction`. Slices require caller-provided `f64`
work memory. Each ratio is rounded once before the existing function is called.

No function reviewed here has a whole scalar result expressible using only
rational arithmetic of its parameters: physical settings, fitted coefficients,
transcendental operations, cases or structured results prevent exact output.
Formula cells are therefore empty; no exact `Fraction` result is promised.

The 91 generated example tests pass. They compare rounded scalar results by
bits and ratio results directly with the plain function, and reject integers
that cannot be represented exactly as `f64`. No fixture values were changed.

The generator cannot encode successful default examples for
`xray_bolometric_correction` and `bolometric_luminosity_xray_erg_s`: the required
luminosities exceed its signed 64-bit example limit. Their f32 and ratio forms
are disabled with reasons. Their `_with` forms are generated and tested with
caller-supplied solar luminosity. `named_set_value_f32` is disabled because the
generator emits an unused empty import for this text lookup. Gaussian-component
records and measured-input conversions have no generated forms. Missing forms
and existing measured alternatives are explained in each module list.
