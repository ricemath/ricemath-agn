# Exact numbers stay exact (Rust)

## New signatures

- `exact::fraction(num: i64, den: i64) -> Option<f64>` (public, `const`).
- `exact::ratio(num: i64, den: i64) -> f64` (crate only, `const`; a refused fraction stops the build).
- `Settings::set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError>`.
- Config text: the form `p/q` for a value and for a `_sd` line, in the `.yml` and `.env` forms (one function,
  `parse_number`, reads both).
- `Settings::yaml()` writes `p/q` by the rule of `spec/exact.md` section 4 rule 5.

## Changed literals

None. Each decimal literal of `src/` is exact in binary or a number of `spec/constants.tsv`, so the check
passes with no change and no result changed.

## Tests and tools

- `tools/check_exact_numbers.py` (`--self-test` is a step of `tools/gate.sh`).
- `tools/oracle/exact_numbers.py` writes `tests/fixtures/exact_numbers.tsv` (the 60 digit values use `decimal`,
  because `mpmath` is not installed here).
- `tests/exact_numbers.rs`; 13 new lines in `spec/config_cases.tsv`.
- Both computed constants of `spec/constants.tsv` (`stefan_boltzmann_constant`, `parsec`) have the bits of the
  generator.

## Left out

- The test that a `const` made with `ratio` has the bits of `fraction` is a unit test in `src/exact.rs`
  (`ratio` is not public).
- `-1/5` cannot be a setting value (all constants are above 0); its written form is a unit test in `src/config.rs`.
