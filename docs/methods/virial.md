# Methods of the module `virial`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## rest_frame_lag_days
**What.** The rest-frame lag from the observed lag.

**Equation.** tau_rest = tau_obs / (1 + z) in days.

**Steps.** It checks the arguments and divides. `_u` and `_propagate` add the standard deviation.

**Range and errors.** Lag above 0, z 0 or above. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. Time dilation: intervals at the source are shorter by 1+z than at the observer.

## virial_product_msun
**What.** The virial product in solar masses.

**Equation.** VP = c tau W^2 / (G Msun); tau in days (86400 s), W in km/s (1000 m/s).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It multiplies `constants.speed_of_light`, the lag in s and the squared width in m/s, and divides by `solar_mass_parameter`.

**Range and errors.** Lag and width above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. R = c tau is the radius of the broad line region and the virial mass is f R W^2 / G; VP is the part without f.

## reverberation_log_mass_msun
**What.** log10 of the reverberation mass.

**Equation.** log10(M/Msun) = log10(VP) + log f; log f of the setting for FWHM or line dispersion.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It evaluates the virial product and adds the log factor of the kind of width.

**Range and errors.** Lag and width above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** The factor log f comes from Woo et al. 2015 (Section 3.2 and Appendix per the spec); that work was not read in this row.

## virial_log_mass_msun
**What.** log10 of the single-epoch mass for a set of the caller.

**Equation.** log10(M/Msun) = zero_point + log10(coefficient) + log_virial_factor + luminosity_exponent log10(L/L0) + width_exponent log10(W/W0).

**Steps.** It checks the set with `is_valid` and the arguments, then evaluates the line. `_u`, `_propagate` and `_budget` add the standard deviation, the calibration-range warning and the scatter.

**Range and errors.** W and L above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form. The coefficients are the caller's; the shipped sets are in docs/pages/calibrations.md.

## single_epoch_log_mass_msun
**What.** log10 of the single-epoch mass with the default set of the line.

**Equation.** As `virial_log_mass_msun` with the default set of `Settings` for the line.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It picks the set of the line (H alpha, H beta, Mg II or C IV) and calls the set form.

**Range and errors.** W and L above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form; the coefficients of the default sets come from works that are not in the register.

## radius_luminosity_log_radius_light_days
**What.** log10 of the radius in light-days for a set of the caller.

**Equation.** log10(R/light-day) = zero_point + log10(coefficient radius_unit_light_days) + luminosity_exponent log10(L/L0).

**Steps.** It checks the set with `is_valid` and L, then evaluates the line. `_u`, `_propagate` and `_budget` add the standard deviation, the warning and the scatter.

**Range and errors.** L above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form. The coefficients are the caller's.

## hbeta_log_radius_light_days
**What.** log10 of the H beta radius in light-days with the set of `Settings::radius_luminosity_hbeta`.

**Equation.** As `radius_luminosity_log_radius_light_days` with the set of the field (default `bentz13_rl_all`).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It calls the set form with the field.

**Range and errors.** L above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form; the coefficients of the default set come from a work that is not in the register.
