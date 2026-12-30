# Eddington luminosity, accretion rate and black hole growth (Rust)

## New signatures

Module `ricemath_agn::eddington`. Each function has the forms `name`, `name_with(&Settings, ..)`,
`name_u(&Settings, Measured..)` and `name_propagate(&Settings, &[f64; N], &[f64; N], Option<&[[f64; N]; N]>)`.
Plain and `_with` return `Result<f64, Error>`.

- `eddington_luminosity_erg_s(mass_msun)`
- `eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g)`
- `electron_scattering_opacity_cm2_g(hydrogen_mass_fraction)`
- `eddington_ratio(luminosity_bol_erg_s, mass_msun)`
- `accretion_rate_msun_yr(luminosity_bol_erg_s)`
- `eddington_accretion_rate_msun_yr(mass_msun)`
- `salpeter_time_yr(eddington_ratio)`
- `mass_after_growth_msun(mass_msun, eddington_ratio, time_yr)`

New fields of `Settings`: `electron_mean_molecular_weight`, `radiative_efficiency`, `eddington_rate_efficiency`
(each has a line in `spec/settings.tsv` and an entry in the table of keys; the parser is unchanged). The three lines
come before the line of `constants`, because the written text lists the plain numbers first.

## Thin-disc rate (added in this run)

- `accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination)`, with `_with`, `_u`,
  `_propagate` and `_budget` forms. Set kind `ThinDiscRate`; field `Settings::thin_disc_rate`; set `davislaor11_mdot`.
- Reading of Eq. 7 of arXiv:1012.3213 (page image): coefficient 2.6, luminosity exponent 3/2, mass exponent -1,
  `L_opt,45` and `M_8`. The record reads the same; the set is shipped. Reference values:
  `tools/oracle/thin_disc.py`, `tests/data/thin_disc.tsv`; accuracy: value 1e-12, derivatives and set deviation 1e-9
  (`tests/thin_disc.rs`, with a Monte Carlo check at 3 %).

## Measured accuracy

Reference values: `tools/oracle/eddington.py` (mpmath, 50 digits), `tests/data/eddington.tsv` (40 cases, three sets of
settings). Values agree to a relative difference below 1e-12. Gradients and the standard deviation that comes from the
settings agree below 1e-9 (`tests/eddington.rs`). The Monte Carlo check (fixed seed, 40000 draws, one case with
correlated inputs) agrees with the first-order standard deviation within 3 %.

`salpeter_time_yr` for eta = 0.1 is 5.005e7 yr. The record `yutremaine02_salpeter` prints
`4.5e7 yr * eps / (0.1 (1 - eps))`, which is 5.0e7 yr for eta = 0.1; the test uses a tolerance of 2 %. The planner
record was not read again in the document in this run: the tools of the run could not extract the text of the PDF.

## Left out, with the reason

- `dimensionless_accretion_rate_thin_disc`, the set `du16_dimensionless_mdot` and the settings field
  `thin_disc_dimensionless_rate`: `arxiv-1604.06218.pdf` is now in `docs/sources/`, but the tools of this run could not
  extract its text, so the coefficient 20.1, the exponents and the value of cos i were not read again. The planner
  record was not compared with the document, so no set is shipped. No coefficient is written from memory.
- The documents `arxiv-1203.6851.pdf` and `arxiv-1401.0586.pdf` (records `eddington_pure_h`, `eddington_kappa`) are
  not fetched either. The two forms are the definitions that the task text gives. They carry the record keys and were
  not compared with the documents.
- `PROVENANCE.md` has the row of Yu & Tremaine 2002 only. The rows of the other four documents come with the files.
