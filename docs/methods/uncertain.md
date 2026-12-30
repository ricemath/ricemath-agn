# Methods of the module `uncertain`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## Measured::new
**What.** A measured number from a value and a standard deviation.

**Equation.** No equation.

**Steps.** It accepts the standard deviation when it is finite and 0 or more.

**Range and errors.** `UncertainError::BadStdDev` for a negative, infinite or NaN standard deviation.

**Source or derivation.** Definition of a data type of the library; no source is needed.

## Measured::exact
**What.** A measured number with standard deviation 0.

**Equation.** No equation.

**Steps.** It stores the value and 0.

**Range and errors.** No error.

**Source or derivation.** Definition of a data type of the library; no source is needed.

## Measured::value
**What.** The nominal value.

**Equation.** No equation.

**Steps.** It returns the stored value.

**Range and errors.** No error.

**Source or derivation.** Definition of a data type of the library; no source is needed.

## Measured::std_dev
**What.** The standard deviation.

**Equation.** No equation.

**Steps.** It returns the stored standard deviation.

**Range and errors.** No error.

**Source or derivation.** Definition of a data type of the library; no source is needed.

## linear_from_log10
**What.** A log10 value with a standard deviation in dex as a value with a lower and an upper bound.

**Equation.** (10^v, 10^(v - s), 10^(v + s)).

**Steps.** It calls `exp10` three times.

**Range and errors.** No error check; a result can be infinite for a huge value.

**Source or derivation.** Derivation. The bounds are the images of v - s and v + s under the monotonic map 10^x; the interval is not symmetric.

## log10_from_linear
**What.** A linear value with a standard deviation as log10 with a standard deviation in dex.

**Equation.** v_dex = log10(v); s_dex = s / (v ln 10).

**Steps.** It checks that v is finite and above 0, then evaluates the two formulas.

**Range and errors.** `UncertainError::Plain(Error::OutOfRange)` when v is not finite or not above 0.

**Source or derivation.** Derivation. First-order propagation: d log10(v) = dv / (v ln 10).
