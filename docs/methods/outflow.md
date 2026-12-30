# Methods of the module `outflow`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## outflow_kinetic_power_erg_s
**What.** The kinetic power of an outflow.

**Equation.** P = (Mdot / 2)(v^2 + 3 sigma^2) in erg/s.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It converts the units and evaluates.

**Range and errors.** All arguments 0 or more. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. The kinetic energy per mass is (|u|^2)/2 with u = v + w, w with dispersion sigma on each of three axes and mean 0; the mean of |u|^2 is v^2 + 3 sigma^2. The power is the mass rate times this energy per mass.

## outflow_momentum_rate_dyn
**What.** The momentum rate of an outflow.

**Equation.** pdot = Mdot v in dyn.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It converts the units and multiplies.

**Range and errors.** Both arguments 0 or more. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition: mass rate times velocity.
