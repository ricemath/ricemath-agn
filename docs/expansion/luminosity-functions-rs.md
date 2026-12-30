# Luminosity functions and estimators (module `lf`)

## New signatures

All in `ricemath_agn::lf` (forms: plain, `_with`, `_u`, `_propagate` unless noted).

- `double_power_law_per_dex(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2) -> Result<f64, Error>` (plain, `_u`, `_propagate`)
- `double_power_law_per_mag(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta) -> Result<f64, Error>` (plain, `_u`, `_propagate`)
- `double_power_law_mag_parameters(phi_star_per_dex, gamma_1, gamma_2) -> Result<MagParameters, Error>` (plain, `_u` giving `MagParametersU`)
- `bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift) -> Result<f64, Error>`
- `xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift) -> Result<f64, Error>`
- `one_over_va_density(accessible_volumes_mpc3: &[f64], bin_width: f64) -> Result<Uncertain<f64>, Error>` (only form)
- `binned_density(count: u64, nodes: &[f64], accessible_volumes_mpc3: &[f64]) -> Result<Uncertain<f64>, Error>` (only form)
- `irac_agn_selected(flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4) -> Result<bool, Error>` (plain, `_with`)

Set kinds `BolometricLf`, `LddeLf`, `IracWedge`; settings fields `bolometric_lf`, `xray_lf`, `irac_wedge` (no new numeric setting, parser unchanged).

## Calibration readings

Each number of `hopkins2007_full_fit_parameters` (Table 3, "Full"), `ueda2014_parameters` (Table 4, 2-10 keV, and its note) and `donley2012_irac_wedge` (Eq. 2) was read again in the fetched document and equals the planner record. The three sets are shipped. The column "PLE" of Table 3 and the bolometric column of Table 4 are not shipped (not requested). The records `double_power_law_conventions`, `hopkins2007_bolometric_qlf_form`, `ueda2014_ldde_form`, `ueda2014_evolution_third_branch`, `page2000_one_over_va` and `page2000_binned_lf` are forms, not sets. The record `page2000_one_over_va` gives Eq. 7 and `page2000_binned_lf` gives Eq. 5 and 6; these numbers agree with the document.

## Accuracy

The oracle `tools/oracle/lf.py` (mpmath, 50 digits, shares no code with the crate) gives 23 reference points in `tests/data/lf.tsv`. Measured in `tests/lf.rs`: values agree to a relative 1e-12 or better, gradients (mpmath numerical derivative) to about 1e-9 relative, and the standard deviation from the coefficients to 1e-8 relative. A Monte Carlo check with a fixed seed agrees within 5 per cent (the X-ray set uses a tenth of its deviations, because the function is strongly non-linear in them). The checks of the task text (break value, swap of the slopes, the magnitude form, the reference redshift, redshift 0, continuity at the seams, equal volumes, linear volumes, a common factor of the fluxes, a changed coefficient) are tests of the same file.

## Design notes

- The settings variance of a function with more than eight coefficients is packed: the sum of the squares of each `(sd * derivative)` is one term of the table of settings terms (a private detail).
- The seams of the X-ray function: value continuous, derivative not. The `_propagate` form tries the sides of each near seam and keeps the gradient of the side with the larger deviation; the value is the same on both sides.
- Coefficient standard deviations are independent (no covariance in the sources). The set `scatter` is 0 and the valid ranges are infinite.

## Left out

Nothing of the work list. The `scatter` and valid-range rows are not in `shipped.tsv` for the three new sets (only the coefficients and `scatter`). No cosmology: volumes and the h70 conversion belong to the caller.
