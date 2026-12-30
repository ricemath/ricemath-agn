# Methods of the module `exact`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## fraction
**What.** The `f64` nearest to num / den.

**Equation.** x = num / den.

**Steps.** It returns `None` when den is below 1 or when num or den is above 2^53 in size. Else both conversions are exact and the division is correctly rounded.

**Range and errors.** `None` outside the range; no error.

**Source or derivation.** Definition. See `spec/exact.md`.
