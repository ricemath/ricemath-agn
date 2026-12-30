# Methods of the module `eddington`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## eddington_luminosity_erg_s
**What.** Eddington luminosity for electron scattering.

**Equation.** L_Edd = 4 pi G M m_p c mu_e / sigma_T (erg/s; M in solar masses times the solar mass constant).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It multiplies the constants of the settings; `mu_e` is the setting `electron_mean_molecular_weight`.

**Range and errors.** `mass_msun` finite and above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. Radiation force on one electron at radius r is F_rad = sigma_T L / (4 pi r^2 c). Gravity on the mass mu_e m_p that goes with one electron is F_g = G M mu_e m_p / r^2. The two are equal when L = 4 pi G M mu_e m_p c / sigma_T. The radius cancels.

## eddington_luminosity_opacity_erg_s
**What.** Eddington luminosity for a given opacity.

**Equation.** L_Edd = 4 pi G M c / kappa (erg/s; kappa in cm^2/g).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It multiplies the constants of the settings and divides by the opacity.

**Range and errors.** `mass_msun` and `opacity_cm2_g` finite and above 0 (no default opacity). Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. Radiation force on a unit mass is kappa L / (4 pi r^2 c); gravity on it is G M / r^2. Equal forces give L = 4 pi G M c / kappa.

## electron_scattering_opacity_cm2_g
**What.** Electron scattering opacity of fully ionised hydrogen and helium.

**Equation.** kappa = sigma_T (1 + X) / (2 m_u) (cm^2/g).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It evaluates the formula with the constants of the settings.

**Range and errors.** `hydrogen_mass_fraction` X from 0 to 1. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. kappa = sigma_T n_e / rho. For hydrogen of mass fraction X each atom of mass m_u gives 1 electron; for helium of mass fraction 1 - X each 4 m_u gives 2 electrons. So n_e / rho = (X + (1 - X) / 2) / m_u = (1 + X) / (2 m_u).

## eddington_ratio
**What.** The Eddington ratio.

**Equation.** lambda = L_bol / L_Edd(M), no unit.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It divides the luminosity by `eddington_luminosity_erg_s_with`.

**Range and errors.** Both arguments finite and above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the Eddington ratio.

## accretion_rate_msun_yr
**What.** Accretion rate for a bolometric luminosity.

**Equation.** Mdot = L / (eta c^2), in solar masses per Julian year; eta = setting `radiative_efficiency`.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It divides by eta c^2 and converts the unit.

**Range and errors.** Luminosity finite and above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. The definition of the radiative efficiency is L = eta Mdot c^2.

## eddington_accretion_rate_msun_yr
**What.** Accretion rate at the Eddington luminosity.

**Equation.** Mdot_Edd = L_Edd / (k c^2), k = setting `eddington_rate_efficiency` (k = 1 gives L_Edd / c^2).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It divides `eddington_luminosity_erg_s_with` by k c^2 and converts the unit.

**Range and errors.** `mass_msun` finite and above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. Same definition as for `accretion_rate_msun_yr`, with L = L_Edd and the efficiency k.

## salpeter_time_yr
**What.** E-folding time of the black hole mass at a constant Eddington ratio.

**Equation.** t_S = eta sigma_T c / ((1 - eta) 4 pi G m_p mu_e) / lambda (years).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It evaluates the formula with eta = `radiative_efficiency`.

**Range and errors.** `eddington_ratio` finite and above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. The mass grows by (1 - eta) Mdot with Mdot = L / (eta c^2) and L = lambda L_Edd(M) = lambda 4 pi G M m_p mu_e c / sigma_T. So dM/dt = M / t_S with 1 / t_S = lambda (1 - eta) 4 pi G m_p mu_e / (eta sigma_T c).

## mass_after_growth_msun
**What.** Mass after growth at a constant Eddington ratio.

**Equation.** M(t) = M0 exp(t / t_S).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It computes `salpeter_time_yr_with`, then the exponential. A time of 0 gives the mass.

**Range and errors.** Mass and ratio finite and above 0; time 0 or more. Errors: `Error::OutOfRange`; `Error::NotFinite` when the result overflows.

**Source or derivation.** Derivation. The solution of dM/dt = M / t_S (see `salpeter_time_yr`).
