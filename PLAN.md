# ricemath-agn plan

## Purpose

This library holds the short formulas that a paper about active galactic nuclei (AGN) needs: Eddington quantities, black hole masses from line widths, bolometric corrections, X-ray and radio relations, scaling relations with the host galaxy, emission-line classification, outflow energetics and luminosity functions.

Users: observers who measure line widths, luminosities and fluxes of active nuclei and quasars, and the people who compare such samples with models.

The same work is written again for each paper, each time with constants that are typed by hand. This library gives the formulas once, with the constants as cited data that the user can change.

## The rule of the design

A function holds only the form of a formula. Each number that a paper measured, fitted or chose is data: a physical constant, a choice, or a calibration set (the fitted coefficients of one relation from one paper, with a key). The user sets a number in one of three ways: an attribute of the `Settings` record, a section `agn:` of a `.yml` file, or a `RICEMATH_AGN_*` line of a `.env` file or the environment. `spec/settings.md` is the full rule.

Each number is measured (a value and a standard deviation) or exact. Each function has a plain call for a novice and calls that give the standard deviation of the result. An estimate from a calibration gives its uncertainty in three parts: from the inputs, from the coefficients, and the intrinsic scatter of the relation. `spec/uncertainty.md` is the full rule.

Where two papers give different forms or numbers for one quantity, both are named sets. The documentation says which paper each set follows. The library does not say which one is right.

## Units

The literature of this field uses erg/s, solar masses, km/s, light-days, kpc and Angstrom. A function takes the unit of its calibration, and the unit is in the name of the argument.

An argument with no unit in its name is SI or has no dimension. `log_` before a quantity means log10.

## Modules

| Module | Contents |
|---|---|
| `error, uncertain, settings, config` | the error type, the types of `spec/uncertainty.md`, `Settings`, `Constants` and the config text of `spec/settings.md` |
| `eddington` | Eddington luminosity (pure hydrogen and the opacity form with the hydrogen fraction), Eddington ratio, accretion rate from luminosity and efficiency, Salpeter time, mass growth, the Soltan argument |
| `virial` | virial product, virial factor, single-epoch mass forms for each line, radius-luminosity relations, named calibration sets |
| `bolometric` | bolometric correction forms (constant and luminosity dependent), the optical to X-ray slope and its relation with luminosity |
| `xray, radio` | power-law flux and band conversions, mid-infrared to X-ray relations, radio luminosity and loudness, the fundamental plane of black hole activity, jet power relations |
| `scaling` | black hole mass from velocity dispersion, bulge mass and luminosity; radius of the sphere of influence |
| `diagnostics` | demarcation lines of the emission-line diagrams and the class of a point; density and temperature from line ratios |
| `outflow` | velocity measures of a line profile, ionised gas mass from a line luminosity, mass outflow rate, kinetic power, momentum rate |
| `lf` | double power law, bolometric and X-ray luminosity functions, `1/Va` and binned estimators, IRAC wedge |
| `lf` | luminosity function forms and their conversions, evolution forms, the 1/V_max and binned estimators, colour selection wedges |

## Tasks (a chain, in this order)

| Task | Work |
|---|---|
| `AGN-SETTINGS-AND-CONFIG-TEXT-RS` (done) | settings, cited constants and the config text forms |
| `AGN-EXACT-NUMBERS-STAY-EXACT-RS` | exact numbers: fractions in code and config text, and the gate check |
| `AGN-EDDINGTON-AND-GROWTH-RS` (partly done: the Du et al. 2016 dimensionless rate waits for its source) | Eddington luminosity, accretion rate and black hole growth |
| `AGN-VIRIAL-MASS-CALIBRATIONS-RS` (done; the six Shen et al. 2024 sets shipped by `AGN-VIRIAL-SHEN-2024-SETS-SECOND-READING-RS`) | virial black hole masses and radius-luminosity relations |
| `AGN-BOLOMETRIC-CORRECTIONS-RS` (done) | bolometric corrections and the optical to X-ray slope |
| `AGN-XRAY-RADIO-AND-JET-RELATIONS-RS` (done) | X-ray, infrared, radio and jet power relations |
| `AGN-HOST-SCALING-RELATIONS-RS` (done) | black hole to host galaxy scaling relations |
| `AGN-EMISSION-LINE-DIAGNOSTICS-RS` (done) | emission-line classification and density diagnostics |
| `AGN-LINE-PROFILES-AND-OUTFLOWS-RS` (done) | line profile measures and outflow energetics |
| `AGN-LUMINOSITY-FUNCTIONS-RS` (done) | luminosity function forms and estimators |

After the chain: the batch calls and SIMD tasks (next section), then the other languages (Python first), the documentation pages with worked examples, and more calibration sets from `spec/calibrations/`.

## Batch calls and SIMD

A batch call takes one slice for each input and writes the results into a slice of the caller. Its results have the same bits as the plain function. The batch tasks write these calls after the chain above. Candidates:

- virial mass, Eddington ratio and bolometric luminosity for the columns of a catalogue;
- the class of each point of an emission-line diagram;
- a luminosity function on an array of luminosities or magnitudes;
- the sums of the 1/V_max estimator and the cumulative flux of a line profile (sums over an array: a SIMD kernel can give a gain here).

Done (part 1 of 4): the module `batch` has ten batch calls with scalar kernels (`batch_kernel()` is `"scalar"`). `docs/benchmarks.md` names the chosen functions, the functions that were left out with the reason for each, and the SIMD candidates. Next: the x86-64-v3 kernels, the ARM64 kernels, then the benchmarks.

A SIMD kernel (feature `simd`, off by default) is written only where a measurement shows a gain. A formula that is one or two `libm` calls for each element gives no gain; the benchmark page states the measured numbers in both cases.

## Not in this library

- Distances and volumes: use a cosmology library (ricemath-cosmo) and give the result to these functions.
- Dust curves, magnitudes and K-corrections: ricemath-astro-obs.
- Light-curve statistics and time lags: ricemath-spectral-est.
- Line fits with scatter and upper limits: ricemath-uncertain and ricemath-descriptive-stats.
- Fitting programs (spectra, images, light curves with a sampler): these are programs, not functions. This library gives them the pieces.
- File formats, catalogue access and plots.
- Any formula that could not be read with certainty in its source. The expansion note of each task names them.

## Later

- The calibration sets of `spec/calibrations/` that the first tasks do not name.
- Python: the settings loader and the functions (plain, `settings=`, uncertain, `budget=`) are done (`docs/python.md`); `describe()` is open.
- Recipe pages for the usual steps of a paper.
