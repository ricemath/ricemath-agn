# Methods of the module `config`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## Settings::apply_yaml
**What.** Applies the text of a `.yml` file (section `agn`).

**Equation.** Returns the number of `key: value` lines applied.

**Steps.** It parses each line and sets the field. Nothing changes when it returns an error.

**Range and errors.** A `ConfigError` with kind, line and byte range.

**Source or derivation.** Definition of the function; no source is needed.

## Settings::apply_env_text
**What.** Applies the text of a `.env` file.

**Equation.** Names start with `RICEMATH_AGN_`.

**Steps.** It reads each line and applies the settings that match.

**Range and errors.** A `ConfigError` with kind, line and byte range.

**Source or derivation.** Definition of the function; no source is needed.

## Settings::apply_env_var
**What.** Applies one environment variable.

**Equation.** Returns `false` when the name is not for this library.

**Steps.** It checks the name prefix, then sets the field.

**Range and errors.** A `ConfigError` (line 0) for a bad key or value.

**Source or derivation.** Definition of the function; no source is needed.

## Settings::from_yaml
**What.** The defaults, then `apply_yaml`.

**Equation.** Settings = DEFAULT + yaml text.

**Steps.** It copies the defaults and calls `apply_yaml`.

**Range and errors.** A `ConfigError` as for `apply_yaml`.

**Source or derivation.** Definition of the function; no source is needed.

## Settings::yaml
**What.** The full settings as config text (section `agn`).

**Equation.** `from_yaml` of the text gives equal settings, when each key is a named set.

**Steps.** It writes each field as a `key: value` line.

**Range and errors.** No error.

**Source or derivation.** Definition of the function; no source is needed.

## Settings::fingerprint
**What.** A 64 bit identifier of a set of settings.

**Equation.** FNV-1a (64 bit) of the bytes of `yaml()`; offset 0xcbf29ce484222325, prime 0x100000001b3.

**Steps.** It writes `yaml()` into a hashing writer: for each byte, xor, then multiply with wrap.

**Range and errors.** No error. It is not a security hash.

**Source or derivation.** Definition of the function; no source is needed.
