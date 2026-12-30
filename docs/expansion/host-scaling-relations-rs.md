# Expansion note: host scaling relations (module `scaling`)

## New signatures

Module `ricemath_agn::scaling` (each has `_u`, `_propagate` and, when it uses a setting, `_with`; the first six
estimates from a calibration also have `_budget`):

- `host_log_mass_msun(set: &HostScaling, host_property: f64) -> Result<f64, Error>` (no `_with`; `_u`, `_propagate`, `_budget`)
- `log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s: f64)` and `_with`, `_u`, `_propagate`, `_budget`
- `log_mass_msun_from_bulge_mass(bulge_mass_msun: f64)` and the same forms
- `log_mass_msun_from_bulge_luminosity_k(luminosity_k_lsun: f64)` and the same forms
- `log_mass_msun_from_bulge_luminosity_v(luminosity_v_lsun: f64)` and the same forms
- `log_mass_msun_from_stellar_mass(stellar_mass_msun: f64)` and the same forms
- `sphere_of_influence_radius_pc(mass_msun: f64, velocity_dispersion_km_s: f64)` and `_with`, `_u`, `_propagate`
- `sphere_of_influence_angle_arcsec(mass_msun: f64, velocity_dispersion_km_s: f64, distance_mpc: f64)` and `_with`, `_u`, `_propagate`

New type `HostScaling` (`settings::HostScaling`, re-exported at the crate root) with 19 named sets, `KEYS`, `by_key`
and `is_valid`; five new fields of `Settings`: `scaling_velocity_dispersion` (`kh13_msigma`), `scaling_bulge_mass`
(`kh13_mbulge`), `scaling_bulge_luminosity_k` (`kh13_mlk`), `scaling_bulge_luminosity_v` (`mm13_ml_early`) and
`scaling_stellar_mass` (`rv15_mbh_mstar_agn`). `named_set_value` and `set_named` know the new kind. No numeric setting.

## Sets

All 19 keys of the task were shipped. Each number and standard deviation was read again in the fetched document
(Kormendy & Ho 2013 Eqs. 3, 6, 10; McConnell & Ma 2013 Table 2; Gultekin et al. 2009 Eqs. 7 and 8; Greene, Strader & Ho
2020 Table 9; Reines & Volonteri 2015 Eqs. 5 and 6; van den Bosch 2016 Eq. 2) and equals the planner record. No set was left out.
Where a source prints two sides of an uncertainty (the Kormendy & Ho linear forms), the larger side is the standard deviation.
The sets have no covariance of the coefficients; the part of an uncertainty from them can be too large.

## Accuracy

The reference values come from `tools/oracle/scaling.py` (mpmath, 50 digits; it reads the coefficients from
`spec/calibrations/shipped.tsv` and shares no code with the crate). The values agree within 1e-13, the gradients
and the standard deviations of the coefficients within 1e-9 (relative). A Monte Carlo check with a fixed seed
(40 000 draws) agrees with the propagated standard deviation within 3 %. The mass of `kh13_msigma` at its reference
agrees with the coefficient of the linear form within 1 %.

## Left out

The inverse of a relation (x from M) is not provided: a fit of M on x is not the best estimate of x from M. The late-type
fits of Greene, Strader & Ho 2020 without limits and the fits with no limits of the other samples are not in the task list and are not shipped.
The sphere of influence from a stellar mass of two times M needs a mass profile and is not provided.
