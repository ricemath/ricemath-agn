# AGN-XRAY-RADIO-AND-JET-RELATIONS-RS: expansion note

Modules `xray` (`src/xray.rs`) and `radio` (`src/radio.rs`); the new kind `LogPlaneRelation` is in
`src/calibration_bolometric.rs`. All functions of the work list exist.

## New signatures

Each has `_u` and `_propagate`; `_with` where a setting is read; `_budget` where marked.

- `power_law_band_ratio(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev) -> Result<f64, Error>`
- `xray_luminosity_erg_s(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index) -> Result<f64, Error>`
- `log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s) -> Result<f64, Error>`
- `radio_luminosity_w_hz(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index) -> Result<f64, Error>`
- `radio_loudness(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy) -> Result<f64, Error>`
- `log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s, log_mass_msun) -> Result<f64, Error>` (budget)
- `log_mass_msun_from_fundamental_plane(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s) -> Result<f64, Error>` (budget)
- `log_cavity_power_erg_s(set: &LogLinearRelation, log_radio_luminosity_erg_s) -> Result<f64, Error>` (budget; no `_with`)

New setting `radio_loudness_frequency_ghz`; new fields `xray_mir`, `cavity_power_radio`, `fundamental_plane_radio`,
`fundamental_plane_mass`. Shipped sets: `asmus15_x_from_mir`, `merloni03_fundamental_plane`,
`gultekin19_mass_predictor`, `cavagnolo10_14`, `cavagnolo10_200_400` (each number read again in the fetched document and
equal to the planner record).

## Accuracy (measured)

`tests/xray_radio.rs` compares with `tools/oracle/xray_radio.py` (mpmath, 50 digits; 52 cases): values to a relative
1e-12, derivatives and coefficient parts to a relative 1e-9. Checks of identities (equal bands, band chain, photon index
2 plus and minus 1e-9 within 1e-7, redshift independence, `alpha = 1 - G` link, setting sensitivity) and one Monte
Carlo check with a fixed seed for each module agree within 3 %.

## Left out

- `jiang07_radio_loudness` is used for the form of `radio_loudness` only; it is not a named set.
- The coefficients of the relations are treated as independent (no covariance is printed), so the part of the
  uncertainty from the coefficients can be much too large; see `docs/pages/functions.md`.
- No batch functions (the batch tasks write them).
