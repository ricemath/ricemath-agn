# Methods of the module `calibration`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## VirialCalibration::by_key
**What.** The named virial set with this key.

**Equation.** No equation.

**Steps.** It searches the shipped sets in order and returns the first with an equal `key`; `None` when none.

**Range and errors.** No error; the result is `bool` or `Option`.

**Source or derivation.** Definition of a helper of the library; no source is needed.

## RadiusLuminosity::by_key
**What.** The named radius-luminosity set with this key.

**Equation.** No equation.

**Steps.** It searches the shipped sets in order and returns the first with an equal `key`; `None` when none.

**Range and errors.** No error; the result is `bool` or `Option`.

**Source or derivation.** Definition of a helper of the library; no source is needed.

## VirialCalibration::is_valid
**What.** True when each coefficient is in its range.

**Equation.** No equation.

**Steps.** It tests: zero point and virial factor within 100 in size, exponents within 10, coefficient and references above 0, each standard deviation finite and 0 or more, scatter finite and 0 or more.

**Range and errors.** No error; the result is `bool` or `Option`.

**Source or derivation.** Definition of a helper of the library; no source is needed.

## RadiusLuminosity::is_valid
**What.** True when each coefficient is in its range.

**Equation.** No equation.

**Steps.** It tests: zero point within 100, exponent within 10, coefficient, reference luminosity and radius unit above 0, each standard deviation finite and 0 or more, scatter finite and 0 or more.

**Range and errors.** No error; the result is `bool` or `Option`.

**Source or derivation.** Definition of a helper of the library; no source is needed.
