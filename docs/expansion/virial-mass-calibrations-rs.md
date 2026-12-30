# Virial black hole masses and radius-luminosity relations (Rust)

## New signatures

Module `ricemath_agn::virial`. Types: `BroadLine { HAlpha, HBeta, MgII, CIV }` and
`LineWidthKind { Fwhm, LineDispersion }` (both `non_exhaustive`). Kinds of set (in `ricemath_agn::settings`):
`VirialCalibration` and `RadiusLuminosity`. Each function returns `Result<f64, Error>` (plain and `_with`),
`Result<Uncertain<f64>, UncertainError>` (`_u`), `Result<Propagated<f64, N>, UncertainError>` (`_propagate`) or
`Result<Budget<f64>, UncertainError>` (`_budget`).

- `rest_frame_lag_days(lag_observed_days, redshift)`, `_u(Measured, Measured)`, `_propagate(&[f64; 2], &[f64; 2], Option<..>)`
- `virial_product_msun(lag_days, line_width_km_s)`, `_with(&Settings, ..)`, `_u(&Settings, Measured, Measured)`, `_propagate(&Settings, ..)`
- `reverberation_log_mass_msun(width_kind, lag_days, line_width_km_s)`, `_with`, `_u`, `_propagate` (the kind comes before the values)
- `virial_log_mass_msun(&VirialCalibration, line_width_km_s, luminosity_erg_s)`, `_u`, `_propagate`, `_budget` (no `_with`)
- `single_epoch_log_mass_msun(line, line_width_km_s, luminosity_erg_s)`, `_with`, `_u`, `_propagate`, `_budget`
- `radius_luminosity_log_radius_light_days(&RadiusLuminosity, luminosity_erg_s)`, `_u`, `_propagate`, `_budget` (no `_with`)
- `hbeta_log_radius_light_days(luminosity_5100_erg_s)`, `_with`, `_u`, `_propagate`, `_budget`

New fields of `Settings` (each has a line in `spec/settings.tsv`, an entry of the table of keys; the parser is unchanged):
`log_virial_factor_line_dispersion` (0.65, sd 0.12), `log_virial_factor_fwhm` (0.05, sd 0.12), `virial_hbeta`,
`virial_mgii`, `virial_civ`, `virial_halpha`, `radius_luminosity_hbeta`. The lines come after the line of `constants`
in the table. The tests compare the lines of `spec/settings.tsv` with the code in the same order.

Shipped sets (84 lines in `spec/calibrations/shipped.tsv`): `vp06_hbeta_fwhm_l5100`, `vp06_hbeta_fwhm_lhbeta`,
`vp06_civ_fwhm_l1350`, `vp06_civ_sigma_l1350`, `vo09_mgii_fwhm_l3000`, `shen11_mgii`, `shen11_eq10_halpha`,
`woo15_halpha_fwhm`, `woo15_halpha_sigma`, `bentz13_rl_all`, `bentz13_rl_clean`. The sets are written with the private
`const fn`s `virial` and `radius` of `src/calibration.rs`; one short statement for each set. The shipped lines also
hold `scatter` for each set. `named_set_value` and `set_named` know the two new kinds; `set_named` accepts for a field
only its own sets.

Reading of the sources: for each shipped set, the equation or table that the record names was read again in the
fetched document (page images). The reading equals the record for each number and each standard deviation:
Vestergaard & Peterson 2006 Eqs. 5 to 8; Vestergaard & Osmer 2009 Eq. 1 (`zp` 6.86 at 3000 A, exponent 0.5, scatter
0.55 dex); Shen et al. 2011 Eq. 8 (`a, b` = 0.740, 0.62) and Eq. 10; Woo et al. 2015 Eqs. 5 and 6 and the
`log f` values 0.05 and 0.65 (each +-0.12); Bentz et al. 2013 Table 14, rows All and Clean. The record
`virial_product_definition` is derived (no source text); the equation was derived from the definition.

## Accuracy (measured)

`tests/virial.rs` compares with `tools/oracle/virial.py` (mpmath, 50 digits; 66 cases; the set "custom" has a standard
deviation on each coefficient, so each derivative with respect to a coefficient is checked): values to a relative 1e-12,
each derivative and each settings part to a relative 1e-9. A Monte Carlo check with a fixed seed (40 000 draws, every
input and coefficient varied) agrees with the propagated standard deviation within 3 %. The virial product of
1 day and 1000 km/s is 1.95e5 solar masses.

## Left out

- Second reading of Shen et al. 2024 (arXiv:2305.01014): Table 4 (PDF page 23) and Eqs. 3 to 5 (PDF page 27) were read
  as page images (260 dpi) in task AGN-VIRIAL-SHEN-2024-SETS-SECOND-READING-RS. The reading equals the record for each
  number, each standard deviation, each pivot and each range: C 0.85, -2.05, 1.40 with exponents 0.5/2.0, 0.6/3.0,
  0.5/2.0; pivots 1e44 (H-beta) and 1e45 (Mg II, C IV); scatter 0.45, 0.47, 0.58; the lag fits (a, b) = (1.458, 0.41),
  (2.086, 0.31), (1.840, 0.32) with their standard deviations, scatter 0.32, 0.32, 0.51 and ranges 42.87-45.40,
  43.58-46.28, 44.22-46.95. Shipped now: `shen24_se_hbeta`, `shen24_se_mgii`, `shen24_se_civ`, `shen24_rl_hbeta`,
  `shen24_rl_mgii`, `shen24_rl_civ`. Sets that stay out: none. Only `shen24_rl_hbeta` can be selected in a settings
  field (`radius_luminosity_hbeta`); `shen24_rl_mgii` and `shen24_rl_civ` have no field and are arguments only.
  The record files were not changed.
- `valid_min` and `valid_max` are infinite for each shipped set (the papers give no range of the fit for these
  relations). The six Shen et al. 2024 radius-luminosity sets hold the range of the fit; the single-epoch sets of that paper hold none.
- No batch functions (the batch tasks write them).
