<!-- user-page -->
# ricemath_agn for Fortran

This package gives the functions of the ricemath-agn library to Fortran programs. It has formulas for the
mass, the luminosity and the accretion of active galactic nuclei (AGN). The module `ricemath_agn` calls
the C library of ricemath-agn with `iso_c_binding`. Each function has the name that it has in the C
interface, without the prefix `rm_agn_`. The same names are in the Python package and in the
JavaScript package.

## Install

You need a Fortran 2018 compiler (gfortran), `fpm` (the Fortran Package Manager), and the C library of
ricemath-agn. Build the C library from the source folder, then build the package:

```sh
cargo build --release -p ricemath-agn-capi
cd fortran
fpm build --flag "-std=f2018 -Wall -Wextra -Werror" \
    --link-flag "$PWD/../target/release/libricemath_agn_capi.a -lm -ldl -lpthread"
```

In your own program write `use ricemath_agn` and link with the same files.

## Example

This program is `fortran/examples/example.f90`:

```fortran
@EXAMPLE@
```

The output is:

```text
@OUTPUT@
```

## How to read an error

Each function has the optional arguments `stat` and `errmsg`. When the library refuses an input,
`stat` is the number of the error kind (`ok` is 0) and `errmsg` says the kind, the name of the argument
and the reason, for example `out_of_range: luminosity_bol_erg_s (...)`. The function then gives NaN (not a
number) or, for a class function, `rm_agn_class_none`. The program does not stop. When you give no `stat`,
the function also gives NaN and the program goes on. `error_kind_name(stat)` gives the name of a kind.

## How to give an uncertainty

Give each input as `measured(value, std_dev)`. The function then gives a result of the type `uncertain`
with the fields `value`, `std_dev`, `warning_kind` and `warning_input`. An exact input has a standard
deviation of 0. Give `correlation=` (a square matrix, one row for each input) when the inputs are
correlated. A function with a `_budget` name gives the type `budget`: `from_inputs`, `from_settings`,
`scatter` and `total`. The rules are the rules of the library for standard deviations and correlation.

## Settings

A function that uses a constant of a paper has the optional argument `settings` of the type `settings_t`.

- `call settings_init(s)` gives the default settings.
- `call settings_set(s, 'constants.speed_of_light', 3.0e8_c_double)` and `settings_get` change and read one value.
- `settings_from_file(s, 'agn.yml')` reads a `.yml` file. `settings_from_env(s)` reads the variables
  `RICEMATH_AGN_*`. `settings_apply_yaml` and `settings_apply_env_text` read text.
- `settings_to_yaml(s, text)` writes the settings as text. `settings_info(i, ...)` describes setting number
  `i` (1 to `settings_info_count()`).
- `set_default_settings(s)` sets the settings that a call uses when it has no `settings` argument.

The text is read by the parser of the C library.

## Functions

The call has this form: `result = name(inputs, settings=s, stat=stat, errmsg=message)`. The inputs have the
units that their names say (`mass_msun`, `luminosity_erg_s`, `fwhm_km_s`, and so on).

@FUNCTIONS@

## Functions of the C interface only

These functions have arrays or structures as arguments. Use them through the module `ricemath_agn_c`.

@C_ONLY@

## Release notes

- First release: functions, uncertain forms, settings, and the error reports described above.
