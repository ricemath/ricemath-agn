# Methods of the module `bolometric`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## bolometric_luminosity_constant_erg_s
**What.** Bolometric luminosity from a band luminosity with one constant factor.

**Equation.** L_bol = factor * L_band (erg/s, factor without unit).

**Steps.** The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. The set is an argument (`ConstantCorrection`).

**Range and errors.** `luminosity_erg_s` finite and above 0; the factor above 0. Errors: `Error::OutOfRange` for an argument or a bad set.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register. The factor is a choice of the caller.

## bolometric_luminosity_power_law_erg_s
**What.** Bolometric luminosity from a band luminosity with a power law correction.

**Equation.** L_bol = coefficient (L / L_ref)^exponent L (erg/s).

**Steps.** The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. The set is an argument (`PowerLawCorrection`).

**Range and errors.** `luminosity_erg_s` finite and above 0; coefficient and reference above 0; exponent from -10 to 10. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## xray_bolometric_correction
**What.** The bolometric correction K = L_bol / L_X from the bolometric luminosity.

**Equation.** K(L) = a (1 + (log10(L / L_sun) / b)^c), L_sun = 1 W = 1e7 erg/s times the setting `constants.solar_luminosity`.

**Steps.** The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It checks that the set `xray_correction_from_bol` is valid, that L is above L_sun, then computes x = log10(L / L_sun), K = a (1 + (x/b)^c).

**Range and errors.** `luminosity_bol_erg_s` finite and above L_sun. Errors: `Error::OutOfRange` for an argument, a setting or a set.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## bolometric_luminosity_xray_erg_s
**What.** Bolometric luminosity from the 2-10 keV luminosity.

**Equation.** L_bol = K(L_X) L_X with K(L) = a (1 + (log10(L / L_sun) / b)^c). No iteration is necessary.

**Steps.** The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It checks the set `xray_correction_from_x` and L_X above L_sun, then evaluates K at L_X and multiplies.

**Range and errors.** `luminosity_2_10_kev_erg_s` finite and above L_sun. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## alpha_ox
**What.** The optical to X-ray slope between 2500 Angstrom and 2 keV.

**Equation.** alpha_ox = log10(L_2keV / L_2500) / D, D = log10(nu_2keV / nu_2500), nu_2keV = 2000 e / h, nu_2500 = c / (2500 Angstrom).

**Steps.** The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It computes D from the constants `e`, `h`, `c` of the settings and the exact numbers 2000 and 2500e-10 m, then the logarithm of the luminosity ratio divided by D.

**Range and errors.** Both luminosities (erg/s/Hz) finite and above 0. The sign is negative when L_2keV is the smaller one. Errors: `Error::OutOfRange`.

**Source or derivation.** Derived from the definition of the slope: the spectrum between two points is a power law L_nu proportional to nu^alpha, so alpha = log10(L_2 / L_1) / log10(nu_2 / nu_1). This work uses the sign of that definition.

## alpha_ox_expected
**What.** The alpha_ox that a relation expects from the 2500 Angstrom luminosity.

**Equation.** alpha_ox = log_reference_y + intercept + slope (x - log_reference_x), with x the log10 luminosity at 2500 Angstrom.

**Steps.** The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It evaluates the linear relation of the setting `alpha_ox_luv` (default `just07_alphaox_luv`; scatter 0; coefficients independent).

**Range and errors.** The argument is finite (any sign). Errors: `Error::OutOfRange`, `Error::NotFinite` for a result that is not finite.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## log_luminosity_2_kev_erg_s_hz
**What.** The log10 luminosity at 2 keV that a relation expects from the one at 2500 Angstrom.

**Equation.** y = log_reference_y + intercept + slope (x - log_reference_x).

**Steps.** The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It evaluates the linear relation of the setting `lx_luv` (default `lusso16_odr_g19`; also `lusso16_odr_g16`).

**Range and errors.** The argument is finite (any sign). Errors: `Error::OutOfRange`, `Error::NotFinite`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## bolometric_luminosity_continuum_erg_s
**What.** Bolometric luminosity from lambda L_lambda at 5100, 3000 or 1350 Angstrom.

**Equation.** L_bol = factor(band) * lambda L_lambda.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It picks the factor of the band from the setting `continuum_corrections` (default `shen11_bc_dr7`).

**Range and errors.** Luminosity finite and above 0. Errors: `Error::OutOfRange`; `Error::NotFinite` for a result that is not finite.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.
