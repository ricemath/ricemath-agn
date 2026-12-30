# AGN-EMISSION-LINE-DIAGNOSTICS-RS: expansion note

Module `diagnostics` (`src/diagnostics.rs`), kinds in `src/calibration_diagnostics.rs`. All functions of the work list exist.
Nothing was left out.

## New signatures

- `demarcation_log_ratio(curve: &Demarcation, log_x: f64) -> Result<f64, Error>`; forms `_u`, `_propagate`; no setting, so no `_with`.
- `demarcation_excess_dex(curve: &Demarcation, log_x: f64, log_y: f64) -> Result<f64, Error>` (derived); forms `_u`, `_propagate`.
- `nii_class(log_nii_ha: f64, log_oiii_hb: f64) -> Result<EmissionLineClass, Error>`; form `_with(&Settings, ..)`.
- `sii_class(log_sii_ha: f64, log_oiii_hb: f64) -> Result<EmissionLineClass, Error>`; form `_with`.
- `oi_class(log_oi_ha: f64, log_oiii_hb: f64) -> Result<EmissionLineClass, Error>`; form `_with`.
- `combined_class(log_nii_ha: f64, log_sii_ha: f64, log_oi_ha: f64, log_oiii_hb: f64) -> Result<EmissionLineClass, Error>`; form `_with`.
- `electron_density_cm3(doublet: DensityDoublet, ratio: f64) -> Result<f64, Error>`; forms `_with`, `_u(&Settings, doublet, Measured)`, `_propagate(&Settings, doublet, &[f64;1], &[f64;1], Option<&[[f64;1];1]>)`.
- `electron_temperature_oiii_k(ratio: f64) -> Result<f64, Error>`; forms `_with`, `_u`, `_propagate`.

Types: `EmissionLineClass` (`#[non_exhaustive]`: `StarForming`, `Composite`, `Seyfert`, `Liner`, `Ambiguous`), `Demarcation` (`Hyperbola`, `Line`),
and in `settings`: `DemarcationHyperbola`, `DemarcationLine`, `DoubletDensity`, `OiiiTemperature`, `LineDiagram`, `DensityDoublet`.
Settings fields: `nii_star_forming_limit`, `nii_maximum_starburst`, `nii_seyfert_liner`, `sii_maximum_starburst`, `sii_seyfert_liner`,
`oi_maximum_starburst`, `oi_seyfert_liner`, `density_sii`, `density_oii`, `temperature_oiii` (no new numeric setting; the parser is unchanged).
The class functions have no `_u` and no `_propagate`: a class has no standard deviation (use `demarcation_excess_dex_u`).

## Sources and sets

The six documents of the task were read in `docs/sources/` (text extracted with `pdftotext`; rows added to `PROVENANCE.md`).
Each number of the ten records was read again in its document: Eqs. 5, 6 and 7 of Kewley et al. 2001, Eq. 1 of Kauffmann et al. 2003,
Eq. 1 of Schawinski et al. 2007, Eqs. 10 and 11 of Kewley et al. 2006, Table 1 of Sanders et al. 2016 and Eq. 1 of Proxauf et al. 2014.
Each reading equals its record, so the ten sets are shipped (59 lines in `spec/calibrations/shipped.tsv`). The three-diagram scheme
(`ke06_star_forming`, `ke06_composite`) is a form and not a named set; its numbers are those of the shipped sets (Eqs. 1 to 5 of Kewley et al. 2006
print the same numbers as the sets of Kauffmann et al. 2003 and Kewley et al. 2001).
The form of `demarcation_excess_dex` is derived from its definition (`read: none`, `locator: missing`).

## Measured accuracy

The reference values come from `tools/oracle/diagnostics.py` (mpmath, 50 digits; no code shared with the crate), in `tests/data/diagnostics.tsv`
(66 rows). Values agree within a relative 1e-12, gradients and the standard deviation that the coefficients give (each coefficient at 1 per cent)
within 1e-9. Monte Carlo checks with a fixed seed (20 000 draws) of the density, the temperature and the excess agree with the propagated
standard deviation within 5 per cent. All tests of the module run in about one second.

## Choices that the papers do not make

- A point exactly on a curve is "above" (the rule is in the module documentation).
- `combined_class` follows the order of the task text. `Composite` needs only "above `nii_star_forming_limit` and below `nii_maximum_starburst`".
- A `near_limit` warning for the density is given when the ratio is within 2 standard deviations of `ratio_min` or `ratio_max`.
- The default sets are a choice of the library. `nii_star_forming_limit` and `nii_maximum_starburst` accept both `ka03_sf_nii` and `k01_maxsb_nii`
  (both are hyperbolas of the [N II] diagram); each other field accepts only its own set.
- The result of the temperature has no `near_limit` warning; only `outside_calibration` (a result outside 5000 to 24000 K).
