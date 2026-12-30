# Methods of the module `xray`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## power_law_band_ratio
**What.** The energy flux in one band divided by the energy flux in another band for a power-law photon spectrum.

**Equation.** R = I(to) / I(from); I(E1,E2) = E1^s expm1(s ln(E2/E1)) / s with s = 2 - G; ln(E2/E1) at s = 0.

**Steps.** It evaluates the band integral for each band (a series for small s ln(E2/E1) keeps it smooth at G = 2) and divides. `_u` and `_propagate` use the derivatives of the integral.

**Range and errors.** G finite; energies finite and above 0; each band low below high. Errors: `Error::OutOfRange` for an argument outside its range, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** Derivation. N(E) proportional to E^-G gives energy flux proportional to the integral of E^(1-G) dE = (E2^s - E1^s)/s; at s = 0 it is ln(E2/E1).

## xray_luminosity_erg_s
**What.** The rest-frame X-ray luminosity in the band of the observed flux.

**Equation.** L = 4 pi D^2 F (1+z)^(G-2) in erg/s; D in cm.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It converts Mpc to cm with `constants.parsec` and evaluates.

**Range and errors.** F and D above 0; z 0 or above; G finite. Errors: `Error::OutOfRange` for an argument outside its range, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** Derivation. The band flux F in the observed band E1..E2 comes from the rest-frame band E1(1+z)..E2(1+z). For N(E) proportional to E^-G the band energy flux scales as (1+z)^(2-G) between these bands, so the K correction is (1+z)^(G-2) and L = 4 pi D^2 F (1+z)^(G-2).

## log_luminosity_2_10_kev_from_mir_erg_s
**What.** log10 of the intrinsic 2-10 keV luminosity from log10 of the nuclear nu L_nu at 12 micrometres.

**Equation.** y = ry + a + b (x - rx) in log10(erg/s); set `asmus15_x_from_mir` of the field `xray_mir`.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings and the set with `is_valid`, then each argument against its limit, then evaluates `ry + a + b (x - rx)` with the coefficients of the set field. The `_u` and `_propagate` forms add the standard deviation of the argument and of the coefficients.

**Range and errors.** The argument is finite. Errors: `Error::OutOfRange` for an argument outside its range, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** Asmus et al. 2015, Eq. 2 (spec read: direct). The inverse of the line is not the fit for the other direction.
