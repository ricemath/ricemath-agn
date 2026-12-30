# AGN-BOLOMETRIC-CORRECTIONS-RS: expansion note

Module `bolometric` (`src/bolometric.rs`), kinds in `src/calibration_bolometric.rs`. All functions of the work list exist.

## New signatures

Each function has the plain form, `_with` (when it reads a setting), `_u` and `_propagate`; `_budget` where marked.

- `bolometric_luminosity_continuum_erg_s(band: ContinuumBand, luminosity_erg_s: f64) -> Result<f64, Error>`
- `bolometric_luminosity_constant_erg_s(set: &ConstantCorrection, luminosity_erg_s: f64) -> Result<f64, Error>` (budget; no `_with`)
- `bolometric_luminosity_power_law_erg_s(set: &PowerLawCorrection, luminosity_erg_s: f64) -> Result<f64, Error>` (no `_with`)
- `xray_bolometric_correction(luminosity_bol_erg_s: f64) -> Result<f64, Error>` (budget)
- `bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s: f64) -> Result<f64, Error>` (budget)
- `alpha_ox(luminosity_2500_erg_s_hz: f64, luminosity_2_kev_erg_s_hz: f64) -> Result<f64, Error>`
- `log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz: f64) -> Result<f64, Error>` (budget)
- `alpha_ox_expected(log_luminosity_2500_erg_s_hz: f64) -> Result<f64, Error>`

New kinds: `ContinuumCorrections`, `ConstantCorrection`, `PowerLawCorrection`, `LogPowerCorrection`, `LogLinearRelation`;
enum `ContinuumBand`. Settings fields: `continuum_corrections`, `constant_correction`, `power_law_correction`,
`xray_correction_from_bol`, `xray_correction_from_x`, `lx_luv`, `alpha_ox_luv`. Shipped sets: `shen11_bc_dr7`,
`heckman04_oiii`, `duras20_ko_lbol`, `netzer19_5100`, `netzer19_1400`, `netzer19_xray`, `netzer19_hbeta`,
`duras20_kx_lbol_general`, `duras20_kx_lbol_type1`, `duras20_kx_lbol_type2`, `duras20_kx_lx_general`,
`just07_alphaox_luv`, `lusso16_odr_g19`, `lusso16_odr_g16`. The sets and their sources are in
`docs/pages/calibrations.md`. Each number was read again in the fetched document and equals the planner record
(Shen 2011 Section 4; Duras 2020 Table 2; Just 2007 Eq. 3; Lusso & Risaliti 2016 Table 4). The helper items of
`src/virial.rs` are `pub(crate)` and `bolometric` uses them; `Limit` has a new flag for an argument that is a logarithm.

## Accuracy (measured)

`tests/bolometric.rs` compares with `tools/oracle/bolometric.py` (mpmath, 50 digits; 53 cases): values to a relative
1e-12, each derivative and each coefficient part to a relative 1e-9. A Monte Carlo check with a fixed seed (40 000 draws)
agrees with the propagated standard deviation within 3 % (for `alpha_ox`-type relations and for the X-ray correction).

## Left out

- The record `duras20_forms` was used only for the form of `LogPowerCorrection`; it is not a named set.
- The coefficients of `lx_luv` and `alpha_ox_luv` are treated as independent (no covariance is printed), so the part of
  the uncertainty from the coefficients can be much too large; see `docs/pages/functions.md`.
- No batch functions (the batch tasks write them).
