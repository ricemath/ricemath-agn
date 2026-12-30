# Settings and config text (Rust)

## Public signatures

Module `error`: `#[non_exhaustive] enum Error { OutOfRange { argument }, NotFinite { argument } }` (Display; `std::error::Error` with `std`).

Module `uncertain`: `Measured<T>` (`Measured<f64>::new(value, std_dev) -> Result<Self, UncertainError>`, `const exact(value)`, `value()`, `std_dev()`);
`WarningKind`; `Warning { kind, input }`; `Uncertain<T> { value, std_dev, warning }`; `Unavailable { reason }`; `Field<T>`;
`UncertainError { BadStdDev, BadCorrelation, Unavailable, Plain }`; `Propagated<T, N>`; `Budget<T>`;
`linear_from_log10(Measured<f64>) -> (f64, f64, f64)`; `log10_from_linear(Measured<f64>) -> Result<Measured<f64>, UncertainError>`.
Crate-private: `quadrature`, `Budget::from_parts`, `linear_scatter`, `Measured::raw`.

Module `settings`: `Constants` (17 `Measured<f64>` fields, `key`, `citation`, `CODATA2022_IAU2015`, `KEYS`, `by_key`, `solar_mass`);
`Settings { constants }`, `Settings::DEFAULT`, `info`, `get`, `set`, `set_named`, `validate`; `SettingInfo`; `named_set_value(set_key, coefficient)`.
The tables are `NUMBERS` and `SET_FIELDS` (crate-private); a new setting is one table entry.

Module `config`: `ConfigError { kind, line, start, end }`, `ConfigErrorKind`; `Settings::{apply_yaml, apply_env_text, apply_env_var, from_yaml, yaml, fingerprint}`.

## Measured accuracy

Not applicable: no function of mathematics in this task. The data test compares each constant with its line of `spec/constants.tsv` bit for bit.

## Left out, and open points

- The five source documents are in docs/sources/. Each constant of spec/constants.tsv was read again in its document (`read: direct`; the locators are in the citation). The reading of each number equals the line of the file. The documents print the Stefan-Boltzmann constant as 5.670 374 419... and the parsec as 3.085677581491...e16; the file gives the computed values, and the code uses the file.
- `Settings::yaml()` writes `set:` only for a set whose key is a named set. A set with a key that the user gave cannot be read back by name.
- A `.env` text may set a key two times: the later line wins (the rules of section 3.1 on duplicate keys apply to the `.yml` form).
