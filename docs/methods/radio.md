# Methods of the module `radio`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## log_radio_core_luminosity_erg_s
**What.** log10 of nu L_nu of the radio core at 5 GHz from the 2-10 keV luminosity and the mass.

**Equation.** y = ry + b + s1 (x1 - r1) + s2 (x2 - r2) in log10(erg/s); x1 = log10 of the 2-10 keV luminosity in erg/s, x2 = log10(M/Msun); the set is `merloni03_fundamental_plane`.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings and the set with `is_valid`, then each argument against its limit, then evaluates `ry + b + s1 (x1 - r1) + s2 (x2 - r2)` with the coefficients of the set field. The `_u` form adds the standard deviation of the arguments and of the coefficients (independent, first order), `_propagate` gives the parts, and `_budget` adds the scatter of the set in dex.

**Range and errors.** Both arguments finite. Errors: `Error::OutOfRange` for an argument outside its range, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** The relation and the coefficients are the fit of the paper (spec/functions/log_radio_core_luminosity_erg_s.yaml, read: direct). The coefficients are treated as independent: the record gives no covariance.

## log_mass_msun_from_fundamental_plane
**What.** log10(M/Msun) from the radio core luminosity and the 2-10 keV luminosity.

**Equation.** Same plane form with the set `gultekin19_mass_predictor`; x1 = log10 of nu L_nu (radio core, erg/s), x2 = log10 of the 2-10 keV luminosity (erg/s). It is a fit with the mass as the dependent variable, not the inverse of the radio plane.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings and the set with `is_valid`, then each argument against its limit, then evaluates `ry + b + s1 (x1 - r1) + s2 (x2 - r2)` with the coefficients of the set field. The `_u` form adds the standard deviation of the arguments and of the coefficients (independent, first order), `_propagate` gives the parts, and `_budget` adds the scatter of the set in dex.

**Range and errors.** Both arguments finite. Errors: `Error::OutOfRange` for an argument outside its range, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** The relation and the coefficients are the mass predictor of the paper (spec read: direct).

## log_cavity_power_erg_s
**What.** log10 of the cavity (mechanical) power from log10 of the radio nu P_nu of the total source.

**Equation.** y = ry + a + b (x - rx) in log10(erg/s); the set is an argument (`cavagnolo10_14`, 1.4 GHz, or `cavagnolo10_200_400`, 200 to 400 MHz).

**Steps.** The function checks the set with `is_valid` and the argument, then calls the shared log-linear core. It reads no settings. `_u` and `_propagate` add the standard deviation of the argument and of the coefficients; `_budget` adds the scatter.

**Range and errors.** The argument is finite. Errors: `Error::OutOfRange` for an argument outside its range, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** Cavagnolo et al. 2010, Eq. 1 and 2 (spec read: direct).

## radio_luminosity_w_hz
**What.** The monochromatic radio luminosity of a source with S_nu proportional to nu^alpha.

**Equation.** L = 4 pi D^2 S (1+z)^-(1+alpha) in W/Hz; S in Jy (1 Jy = 1e-26 W m^-2 Hz^-1), D = D_Mpc 1e6 parsec in m.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It converts Mpc to m with `constants.parsec` and Jy to SI with two exact factors of 1e-13, then evaluates the formula with `pow` for the K correction.

**Range and errors.** Flux density and distance finite and above 0; redshift 0 or above; alpha finite. Errors: `Error::OutOfRange` for an argument outside its range, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** Derivation. The flux density at the observed frequency nu is S = L(nu (1+z)) (1+z) / (4 pi D^2) for the luminosity distance D (energy and photon bandwidth each stretch by 1+z). With L_nu proportional to nu^alpha, L(nu(1+z)) = L(nu) (1+z)^alpha. So L(nu) = 4 pi D^2 S (1+z)^-(1+alpha). The definition of D and the power law are the starting equations.

## radio_loudness
**What.** The radio loudness R = f(6 cm) / f(2500 Angstrom) in the rest frame.

**Equation.** R = S (nu_R / ((1+z) nu))^alpha / S_2500, no unit; nu_R = `radio_loudness_frequency_ghz` (5 GHz).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. The radio part moves the flux density from the observed frequency nu to the rest-frame frequency nu_R with the power law; the last argument is already the flux density at 2500 (1+z) Angstrom.

**Range and errors.** Flux densities and frequency above 0; redshift 0 or above; alpha finite. Errors: `Error::OutOfRange` for an argument outside its range, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** Derivation. For S_nu proportional to nu^alpha the rest-frame frequency nu_R is seen at the observed frequency nu_R/(1+z), so the flux density there is S (nu_R / ((1+z) nu))^alpha. The factor (1+z) of the two rest-frame flux densities cancels. Jiang et al. 2007 (see-also) use the same ratio; that work was not read in this row.
