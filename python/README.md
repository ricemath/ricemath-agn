<!-- user-page -->
# pyrmathagn

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#vb)


Python interface of `ricemath-agn`: formulas for active galactic nuclei (black hole mass, accretion, line
classes, luminosity functions). Each number that a paper measured or chose is a setting with a citation, so you
can say in a paper which numbers you used. The package has no dependency. It calls the Rust library through a C
library that is inside the wheel. Python 3.10 or later. The same functions are in the Fortran package (`fortran/README.md`).

## Install

```sh
pip install pyrmathagn
```

The wheel holds one C library (`pyrmathagn/_lib/`). To build it from the source tree: run
`cargo build -p ricemath-agn-capi`, copy `libricemath_agn_capi.so` to `python/pyrmathagn/_lib/`, then
`pip wheel --no-deps python/`.

## A first call

```python
import pyrmathagn as agn

print(agn.eddington_ratio(luminosity_bol_erg_s=9e44, mass_msun=1e8))
```

```output
0.07159533249030499
```

## The same call with an uncertainty

An argument that is a pair `(value, std_dev)` gives an `Uncertain` result: value, standard deviation, warning.

```python
import pyrmathagn as agn

print(agn.eddington_ratio(9e44, (1e8, 2e7)))
```

```output
Uncertain(value=0.07159533249030499, std_dev=0.014319066498060997, warning=None)
```

## Settings

A `Settings` holds every number with its standard deviation. The sources are, from the weakest: the defaults, the file
named by `RICEMATH_CONFIG` (section `agn` of a `ricemath.yml`), the variables `RICEMATH_AGN_*`, the program,
and `settings=` of one call. The package never searches a folder for a file.

```python
import pyrmathagn as agn

s = agn.Settings()
s.apply_yaml("agn:\n  electron_mean_molecular_weight: 1.17\n", file="ricemath.yml")
print(agn.eddington_ratio(9e44, 1e8, settings=s))
row = s.describe(as_dict=True)["electron_mean_molecular_weight"]
print(row["value"], row["std_dev"], row["citation"], row["source"], row["where"])
```

```output
0.06119259187205556
1.17 0.0 eddington_pure_h file ricemath.yml:2
```

`describe()` gives text with one line for each key: value, standard deviation, unit, citation, and where the value
came from: `default`, `file` with its line, `environment variable` or `program`. `describe(as_dict=True)` gives a
dictionary. See `docs/pages/settings.md` for the keys.

## Arrays

A `_batch` function takes a list, an `array.array` or any object with the buffer protocol (a NumPy array works;
NumPy is no dependency) and gives an `array.array`.

```python
import pyrmathagn as agn
from array import array

print(agn.eddington_ratio_batch([9e44, 2.7e46], array("d", [1e8, 2e9])))
```

```output
array('d', [0.07159533249030499, 0.1073929987354575])
```

## Errors

Each error is a `ValueError` (`AgnError`) with the fields `kind`, `line`, `key` and `reason`. A config error also
has the file and the line. A batch error has `index` (the first bad element) and `partial` (the results, NaN at
that element).

```python
import pyrmathagn as agn

try:
    agn.eddington_ratio(-1.0, 1e8)
except agn.AgnError as error:
    print(error.kind, error.key)
try:
    agn.Settings().apply_yaml("agn:\n  radiative_efficiency: 7\n", file="ricemath.yml")
except agn.ConfigError as error:
    print(error)
```

```output
OutOfRange luminosity_bol_erg_s
ricemath.yml: line 2: OutOfRange (7)
```

## Functions and units

Each function also takes `settings=` (a `Settings` or a dictionary of changes). Arguments have the units in their
names. The table is written by `tools/gen_python_readme.py`.

<!-- functions:start -->
| Call | Result unit |
|---|---|
| `eddington_luminosity_erg_s(mass_msun)` | erg/s |
| `eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g)` | erg/s |
| `electron_scattering_opacity_cm2_g(hydrogen_mass_fraction)` | cm^2/g |
| `eddington_ratio(luminosity_bol_erg_s, mass_msun)` | 1 |
| `accretion_rate_msun_yr(luminosity_bol_erg_s)` | Msun/yr |
| `eddington_accretion_rate_msun_yr(mass_msun)` | Msun/yr |
| `salpeter_time_yr(eddington_ratio)` | yr |
| `mass_after_growth_msun(mass_msun, eddington_ratio, time_yr)` | Msun |
| `accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination)` | Msun/yr |
| `dimensionless_accretion_rate_thin_disc(luminosity_5100_erg_s, mass_msun, cos_inclination)` | see the docstring |
| `rest_frame_lag_days(lag_observed_days, redshift)` | see the docstring |
| `virial_product_msun(lag_days, line_width_km_s)` | see the docstring |
| `reverberation_log_mass_msun(width_kind, lag_days, line_width_km_s)` | see the docstring |
| `single_epoch_log_mass_msun(line, line_width_km_s, luminosity_erg_s)` | see the docstring |
| `hbeta_log_radius_light_days(luminosity_5100_erg_s)` | see the docstring |
| `xray_bolometric_correction(luminosity_bol_erg_s)` | see the docstring |
| `bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s)` | see the docstring |
| `alpha_ox(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz)` | see the docstring |
| `bolometric_luminosity_continuum_erg_s(band, luminosity_erg_s)` | see the docstring |
| `log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz)` | see the docstring |
| `alpha_ox_expected(log_luminosity_2500_erg_s_hz)` | see the docstring |
| `power_law_band_ratio(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev)` | see the docstring |
| `xray_luminosity_erg_s(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index)` | see the docstring |
| `log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s)` | see the docstring |
| `radio_luminosity_w_hz(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index)` | see the docstring |
| `radio_loudness(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy)` | see the docstring |
| `log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s, log_mass_msun)` | see the docstring |
| `log_mass_msun_from_fundamental_plane(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s)` | see the docstring |
| `virial_log_mass_msun(set_key, line_width_km_s, luminosity_erg_s)` | see the docstring |
| `radius_luminosity_log_radius_light_days(set_key, luminosity_erg_s)` | see the docstring |
| `bolometric_luminosity_constant_erg_s(set_key, luminosity_erg_s)` | see the docstring |
| `bolometric_luminosity_power_law_erg_s(set_key, luminosity_erg_s)` | see the docstring |
| `log_cavity_power_erg_s(set_key, log_radio_luminosity_erg_s)` | see the docstring |
| `log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s)` | see the docstring |
| `log_mass_msun_from_bulge_mass(bulge_mass_msun)` | see the docstring |
| `log_mass_msun_from_bulge_luminosity_k(bulge_luminosity_k_lsun)` | see the docstring |
| `log_mass_msun_from_bulge_luminosity_v(bulge_luminosity_v_lsun)` | see the docstring |
| `log_mass_msun_from_stellar_mass(stellar_mass_msun)` | see the docstring |
| `sphere_of_influence_radius_pc(mass_msun, velocity_dispersion_km_s)` | see the docstring |
| `sphere_of_influence_angle_arcsec(mass_msun, velocity_dispersion_km_s, distance_mpc)` | see the docstring |
| `host_log_mass_msun(set_key, host_property)` | see the docstring |
| `demarcation_log_ratio(set_key, log_x)` | see the docstring |
| `demarcation_excess_dex(set_key, log_x, log_y)` | see the docstring |
| `nii_class(log_nii_ha, log_oiii_hb)` | see the docstring |
| `sii_class(log_sii_ha, log_oiii_hb)` | see the docstring |
| `oi_class(log_oi_ha, log_oiii_hb)` | see the docstring |
| `combined_class(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb)` | see the docstring |
| `electron_density_cm3(doublet, ratio)` | see the docstring |
| `electron_temperature_oiii_k(ratio)` | see the docstring |
| `outflow_max_velocity_km_s(velocity_shift_km_s, sigma_km_s)` | km/s |
| `ionised_gas_mass_balmer_msun(line, luminosity_erg_s, density_cm3)` | Msun |
| `ionised_gas_mass_oiii_msun(luminosity_erg_s, density_cm3, log_oxygen_to_solar)` | Msun |
| `mass_outflow_rate_msun_yr(mass_msun, velocity_km_s, radius_kpc)` | Msun/yr |
| `outflow_kinetic_power_erg_s(mass_rate_msun_yr, velocity_km_s, sigma_km_s)` | erg/s |
| `outflow_momentum_rate_dyn(mass_rate_msun_yr, velocity_km_s)` | dyn |
| `double_power_law_per_dex(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | see the docstring |
| `double_power_law_per_mag(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | see the docstring |
| `bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift)` | see the docstring |
| `xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift)` | see the docstring |
| `irac_agn_selected(flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4)` | see the docstring |
| `profile_velocities(velocity_km_s, flux)` | km/s (`LineVelocities`; asymmetry has no unit) |
| `gaussian_sum_velocities(components)` | km/s (`LineVelocities`) |
| `double_power_law_mag_parameters(phi_star_per_dex, gamma_1, gamma_2)` | `MagParameters` (per mag) |
| `one_over_va_density(accessible_volumes_mpc3, bin_width)` | Mpc^-3 (with standard deviation) |
| `binned_density(count, nodes, accessible_volumes_mpc3)` | Mpc^-3 (with standard deviation) |
| `virial_log_mass_msun_batch(set_key, line_width_km_s, luminosity_erg_s)` | log10 solar masses |
| `single_epoch_log_mass_msun_batch(line, line_width_km_s, luminosity_erg_s)` | log10 solar masses |
| `eddington_ratio_batch(luminosity_bol_erg_s, mass_msun)` | 1 |
| `bolometric_luminosity_continuum_erg_s_batch(band, luminosity_erg_s)` | erg/s |
| `nii_class_batch(log_nii_ha, log_oiii_hb)` | `Class` codes (`array('i')`) |
| `sii_class_batch(log_sii_ha, log_oiii_hb)` | `Class` codes (`array('i')`) |
| `oi_class_batch(log_oi_ha, log_oiii_hb)` | `Class` codes (`array('i')`) |
| `double_power_law_per_dex_batch(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | unit of `phi_star` |
| `double_power_law_per_mag_batch(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | unit of `phi_star_per_mag` |
| `bolometric_lf_per_dex_mpc3_batch(log_luminosity_bol_erg_s, redshift)` | Mpc^-3 dex^-1 |
<!-- functions:end -->

## Other languages

The same functions are in an Excel add-in (`excel-xll/README.md`): `RMAGN_<NAME>` for each function name here, the same settings and the same errors (`#NUM!` for out of range, `#VALUE!` for other bad input).
The same library is also available for Java: see `java/README.md`.

The same library is also in Perl: see `perl/README.md`.

The same functions are in Excel (Office.js) as `RICEMATH.AGN` functions: see `excel/README.md`.

See also the COBOL package for GnuCOBOL in `cobol/README.md`: the same functions, settings and errors.
See also the Ada library in `ada/README.md`: the same settings and error kinds, with the Eddington functions.

The MATLAB and GNU Octave package has the same function names and settings: see `matlab/README.md`.

The Go package `agn` (`go/README.md`) has the same functions, settings and errors.

## Release notes

- 0.1.0-dev: first version. Each function with its uncertain forms, the settings and the errors. Nothing is released yet.

## Technical notes

Each example below is run by the gate (`tools/gate.sh`) and its output is compared with the block under it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
