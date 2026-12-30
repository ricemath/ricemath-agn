# Methods of the module `lf`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## double_power_law_per_dex
**What.** The double power law per dex.

**Equation.** phi = phi_star / (r^gamma_1 + r^gamma_2), r = 10^(log L - log L_star).

**Steps.** It computes r from the difference of the two logarithms, then the two powers and the quotient. A result too small for `f64` is 0. No setting.

**Range and errors.** Arguments finite; `phi_star` above 0. Errors: `Error::OutOfRange`; `Error::NotFinite`.

**Source or derivation.** The form is the definition used by the library; the notation follows Eq. 11 of Shen et al. 2020 (see-also; the work gives the form, not a number that the code needs).

## double_power_law_per_mag
**What.** The double power law per magnitude.

**Equation.** phi = phi_star_mag / (10^(0.4 (alpha + 1) d) + 10^(0.4 (beta + 1) d)), d = M - M_star.

**Steps.** It computes d, the two powers of ten and the quotient. No setting.

**Range and errors.** Arguments finite; `phi_star_per_mag` above 0. Errors: `Error::OutOfRange`; `Error::NotFinite`.

**Source or derivation.** Derivation from `double_power_law_per_dex`. With L proportional to 10^(-0.4 M), r = 10^(-0.4 d), so r^gamma = 10^(-0.4 gamma d). Set alpha = -(gamma_1 + 1) and beta = -(gamma_2 + 1); then 10^(0.4 (alpha + 1) d) = r^gamma_1. Per magnitude, phi_mag = 0.4 phi_dex, because dlogL = 0.4 dM.

## double_power_law_mag_parameters
**What.** The parameters of the magnitude form from those of the dex form.

**Equation.** phi_star_mag = 0.4 phi_star_dex, alpha = -(gamma_1 + 1), beta = -(gamma_2 + 1).

**Steps.** It evaluates the three expressions. No setting.

**Range and errors.** `phi_star_per_dex` finite and above 0; slopes finite. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation: see `double_power_law_per_mag`.

## bolometric_lf_per_dex_mpc3
**What.** The bolometric quasar luminosity function per dex per Mpc^3.

**Equation.** Double power law per dex with phi_star = 10^log_phi_star; log L_star = (log L_star)_0 + kL1 xi + kL2 xi^2 + kL3 xi^3, xi = log10((1+z)/(1+z_ref)); gamma_1 = g1_0 10^(kg1 xi); gamma_2 = 2 g2_0 / (10^(kg2_1 xi) + 10^(kg2_2 xi)).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It evaluates the evolution at the redshift, then `double_power_law_per_dex`, with the set of the setting `bolometric_lf` (default `hopkins2007_full_fit_parameters`).

**Range and errors.** Luminosity finite; redshift 0 or more. Errors: `Error::OutOfRange`; `Error::NotFinite`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## xray_lf_per_dex_mpc3
**What.** The X-ray luminosity function with luminosity-dependent density evolution.

**Equation.** Double power law at z = 0 times e(z, L); e = (1+z)^p1 for z <= zc1, a second power up to zc2, a third above; p1 = p1* + beta_1 (log L - log L_p); cut-offs z* (L/La)^alpha below La, z* above.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It builds the cut-off redshifts at the luminosity, picks the branch of the redshift, then multiplies with the law at z = 0. Setting `xray_lf` (default `ueda2014_parameters`).

**Range and errors.** Luminosity finite; redshift 0 or more; zc1 not above zc2. Errors: `Error::OutOfRange`; `Error::NotFinite`. Units: h70.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## one_over_va_density
**What.** The 1/Va density of one bin.

**Equation.** phi = (1/width) sum 1/Va_i; sd = (1/width) sqrt(sum (1/Va_i)^2).

**Steps.** It sums 1/Va and its squares in one pass over the volumes. There is only this form.

**Range and errors.** At least one volume; volumes and width finite and above 0. Errors: `Error::OutOfRange`; `Error::NotFinite`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## binned_density
**What.** The binned density estimator.

**Equation.** phi = N / I, sd = sqrt(N) / I, I = integral of the accessible volume V(L) over the bin.

**Steps.** It computes I with the trapezoid rule over the nodes, then divides.

**Range and errors.** Slices of equal length, at least 2; nodes increasing; volumes 0 or more; I above 0; count at least 1. Errors: `Error::OutOfRange`; `Error::NotFinite`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.

## irac_agn_selected
**What.** The IRAC AGN wedge test.

**Equation.** True when x >= x_min, y >= y_min, y >= slope x + offset_lower, y <= slope x + offset_upper, f4.5 > f3.6, f5.8 > f4.5, f8.0 > f5.8; x = log10(f5.8/f3.6), y = log10(f8.0/f4.5).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It computes x and y, then the seven tests with the setting `irac_wedge`.

**Range and errors.** Flux densities finite and above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** The equation was read in the arXiv e-print of the work (PROVENANCE.md); the publication data were checked in the Crossref register.
