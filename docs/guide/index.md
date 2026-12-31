# Task guides

- [Estimate mass from a broad line](estimate-mass-from-a-broad-line.md): use broad H-beta width and continuum luminosity.
- [Estimate the Eddington ratio](estimate-the-eddington-ratio.md): compare total luminosity with the Eddington limit.
- [Estimate total luminosity](estimate-total-luminosity.md): apply a continuum band correction.
- [Estimate mass from stellar motion](estimate-mass-from-stellar-motion.md): use the host galaxy velocity dispersion.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): give a value and a standard deviation, and get both back.

## Which function do I need?

| Your question or another name | Start here | Function |
|---|---|---|
| Black hole mass from H-beta, FWHM or a single-epoch spectrum? | [Broad line mass](estimate-mass-from-a-broad-line.md) | `single_epoch_log_mass_msun` |
| Accretion luminosity as a fraction of the Eddington limit, or Eddington ratio? | [Eddington ratio](estimate-the-eddington-ratio.md) | `eddington_ratio` |
| Total output from optical or ultraviolet light, or bolometric correction? | [Total luminosity](estimate-total-luminosity.md) | `bolometric_luminosity_continuum_erg_s` |
| Black hole mass from the host galaxy, or the M-sigma relation? | [Stellar motion mass](estimate-mass-from-stellar-motion.md) | `log_mass_msun_from_velocity_dispersion` |
| Standard deviation, error bars, scatter or correlated inputs? | [Uncertainty](numbers-with-an-uncertainty.md) | `_u`, `_propagate` and `_budget` forms |

The [function list](../pages/functions.md) covers the other calculations.
The [daily-work examples](../pages/examples.md) combine several calls.
