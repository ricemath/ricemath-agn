<!-- user-page -->
# ricemathagn

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#vb)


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
or a code. Open: the `_budget`, `_propagate` and `_batch` forms and the functions with array or record
arguments.

## Release notes

- 0.1.0-dev: first version. The plain and uncertain calls, the settings and the errors. Nothing is released yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
