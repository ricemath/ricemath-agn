# Methods of the module `scaling`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## host_log_mass_msun
**What.** log10 of the black hole mass from a host property, for a set of the caller.

**Equation.** log10(M/Msun) = zero_point + log10(coefficient mass_unit_msun) + exponent log10(x / reference).

**Steps.** It checks the set with `is_valid`, the argument above 0, and evaluates the line. `_u`, `_propagate` and `_budget` add the standard deviation of x and of the coefficients (independent, first order) and the scatter.

**Range and errors.** x above 0 and in the calibration range of the set (a warning in `_u`). Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form. The coefficients of the set are the caller's; the shipped sets are in docs/pages/calibrations.md.

## log_mass_msun_from_velocity_dispersion
**What.** log10 of the black hole mass from one host property, with the set of `Settings::scaling_velocity_dispersion`.

**Equation.** As `host_log_mass_msun` with the set of the field.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`; it evaluates `host_log_mass_msun` with the set of the field (default `kh13_msigma`).

**Range and errors.** x above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form; the coefficients of the default set `kh13_msigma` come from a work that is not in the register.

## log_mass_msun_from_bulge_mass
**What.** log10 of the black hole mass from one host property, with the set of `Settings::scaling_bulge_mass`.

**Equation.** As `host_log_mass_msun` with the set of the field.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`; it evaluates `host_log_mass_msun` with the set of the field (default `kh13_mbulge`).

**Range and errors.** x above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form; the coefficients of the default set `kh13_mbulge` come from a work that is not in the register.

## log_mass_msun_from_bulge_luminosity_k
**What.** log10 of the black hole mass from one host property, with the set of `Settings::scaling_bulge_luminosity_k`.

**Equation.** As `host_log_mass_msun` with the set of the field.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`; it evaluates `host_log_mass_msun` with the set of the field (default `kh13_mlk`).

**Range and errors.** x above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form; the coefficients of the default set `kh13_mlk` come from a work that is not in the register.

## log_mass_msun_from_bulge_luminosity_v
**What.** log10 of the black hole mass from one host property, with the set of `Settings::scaling_bulge_luminosity_v`.

**Equation.** As `host_log_mass_msun` with the set of the field.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`; it evaluates `host_log_mass_msun` with the set of the field (default `mm13_ml_early`).

**Range and errors.** x above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form; the coefficients of the default set `mm13_ml_early` come from a work that is not in the register.

## log_mass_msun_from_stellar_mass
**What.** log10 of the black hole mass from one host property, with the set of `Settings::scaling_stellar_mass`.

**Equation.** As `host_log_mass_msun` with the set of the field.

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`; it evaluates `host_log_mass_msun` with the set of the field (default `rv15_mbh_mstar_agn`).

**Range and errors.** x above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the relation form; the coefficients of the default set `rv15_mbh_mstar_agn` come from a work that is not in the register.

## sphere_of_influence_radius_pc
**What.** The radius of the sphere of influence in parsec.

**Equation.** r = G M / sigma^2 / parsec; G M = `constants.solar_mass_parameter` times the mass in Msun; sigma in km/s (1000 m/s).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It evaluates the formula in SI and divides by `constants.parsec`.

**Range and errors.** Mass and sigma above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Definition of the radius r = G M / sigma^2.

## sphere_of_influence_angle_arcsec
**What.** The angular radius of the sphere of influence in arcsecond.

**Equation.** theta = r / D x 648000 / pi; D in pc (distance_mpc 1e6).

**Steps.** The plain form calls the `_with` form with `Settings::DEFAULT`. The `_with` form checks the settings, then each argument against its limit, then evaluates the formula. It calls the radius core, divides by the distance and multiplies by 648000/pi (small angle).

**Range and errors.** Mass, sigma and distance above 0. Errors: `Error::OutOfRange`.

**Source or derivation.** Derivation. For a small angle theta = r / D in radian; one radian is 648000/pi arcsecond.
