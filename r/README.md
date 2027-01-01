<!-- user-page -->
# ricemathagn

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)



R interface of ricemath-agn: formulas for active galactic nuclei (Eddington quantities, black hole masses from
line widths, bolometric corrections, X-ray and radio relations, host scaling relations, emission-line
diagnostics, outflow energetics and luminosity functions). The mathematics is in the C library of the project;
this package passes vectors to it and gives back the results with the same bits.

Each number that a paper measured is a setting with a citation. A name ends with its unit (`mass_msun`).

## Install

Build the C library (`cargo build -p ricemath-agn-capi`), then
`RMR_CAPI_DIR=<folder of libricemath_agn_capi.a> R CMD INSTALL r`.

## A plain call takes vectors

```r
library(ricemathagn)
eddington_luminosity_erg_s(c(1e7, 1e8))
```

```output
[1] 1.257065e+45 1.257065e+46
```

## An uncertain result

An argument `std_dev` (a vector for one numeric argument, else a list with one element for each) gives a data frame.

```r
eddington_luminosity_erg_s(1e8, std_dev = 1e7)
```

```output
         value      std_dev warning warning_input
1 1.257065e+46 1.257065e+45    none          <NA>
```

## Settings

`settings()` gives the default settings of the process: the library defaults, then the file of `RICEMATH_CONFIG`,
then the variables `RICEMATH_AGN_*`. No other file is read. A call takes `settings =` as its last word.

```r
s <- settings_set(settings(), "constants.speed_of_light", 3e8)
settings_get("constants.speed_of_light", s)
```

```output
  value std_dev 
  3e+08   0e+00 
```

`settings_from_file(path)`, `settings_from_env()`, `set_default_settings(s)`, `settings_yaml(s)` and
`describe_settings(s)` (a data frame with value, unit, citation and source) do the same as in the Python package.

## Errors

An error is a condition of class `ricemath_agn_error` with the fields `kind`, `argument` and `reason`.

```r
tryCatch(eddington_luminosity_erg_s(-1), ricemath_agn_error = function(e) c(e$kind, e$argument))
```

```output
[1] "OutOfRange" "mass_msun" 
```

## Functions

Each function of the Python package that takes numbers and returns a number or a class has the same name here
(`std_dev` and `settings` are arguments); see `?ricemathagn-functions`. Enum arguments take a name (`"hbeta"`)
or a code. The `_budget` functions return a data frame with `value`, `from_inputs`, `from_settings`,
`scatter`, `total`, `warning` and `warning_input`. They take the same `std_dev` argument as the plain call;
when omitted the input uncertainties are zero.

The `_batch` functions call the C batch interface. Array inputs must have equal lengths; enum arguments
and other controls are scalars. On a bad row, the error condition has its one-based `index`.

`profile_velocities(velocity_km_s, flux)` returns a named numeric vector of nine velocity measures.
`gaussian_sum_velocities(components)` takes a numeric matrix, one row per component, with columns
`flux`, `velocity_km_s`, `sigma_km_s`, and returns the same measures.
`double_power_law_mag_parameters(phi_star_per_dex, gamma_1, gamma_2)` returns the named magnitude parameters.
`one_over_va_density(accessible_volumes_mpc3, bin_width)` and
`binned_density(count, nodes, accessible_volumes_mpc3)` return named vectors with `value` and `std_dev`.
The count must be an exact nonnegative R number no larger than `2^53 - 1`.

`settings_set_fraction(s, key, num, den)` copies settings with an exact fraction. Pass signed 64-bit integers
as character strings when R cannot represent them exactly. `settings_validate(s)` returns `TRUE` or raises
`ricemath_agn_error`.

The `_propagate` forms remain outside this interface.

### Budget and batch entry points

| Function | Result |
|---|---|
| `accretion_rate_thin_disc_msun_yr_budget` | Uncertainty budget |
| `bolometric_lf_per_dex_mpc3_batch` | Vector |
| `bolometric_luminosity_constant_erg_s_budget` | Uncertainty budget |
| `bolometric_luminosity_continuum_erg_s_batch` | Vector |
| `bolometric_luminosity_xray_erg_s_budget` | Uncertainty budget |
| `dimensionless_accretion_rate_thin_disc_budget` | Uncertainty budget |
| `double_power_law_per_dex_batch` | Vector |
| `double_power_law_per_mag_batch` | Vector |
| `eddington_ratio_batch` | Vector |
| `hbeta_log_radius_light_days_budget` | Uncertainty budget |
| `host_log_mass_msun_budget` | Uncertainty budget |
| `log_cavity_power_erg_s_budget` | Uncertainty budget |
| `log_luminosity_2_kev_erg_s_hz_budget` | Uncertainty budget |
| `log_mass_msun_from_fundamental_plane_budget` | Uncertainty budget |
| `log_radio_core_luminosity_erg_s_budget` | Uncertainty budget |
| `nii_class_batch` | Vector |
| `oi_class_batch` | Vector |
| `radius_luminosity_log_radius_light_days_budget` | Uncertainty budget |
| `sii_class_batch` | Vector |
| `single_epoch_log_mass_msun_batch` | Vector |
| `single_epoch_log_mass_msun_budget` | Uncertainty budget |
| `virial_log_mass_msun_batch` | Vector |
| `virial_log_mass_msun_budget` | Uncertainty budget |
| `xray_bolometric_correction_budget` | Uncertainty budget |


## Release notes

- 0.1.0-dev: first version. The plain and uncertain calls, the settings and the errors. Nothing is released yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
