<!-- user-page -->
# ricemath-agn for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

The PHP package `ricemath/agn` gives the formulas of the ricemath-agn library for active galactic nuclei
(black hole mass, Eddington ratio, bolometric luminosity, line diagnostics, luminosity functions and more). Each
formula has the cited constants of its papers as settings that you can change. Each function has a form that takes
numbers with a standard deviation and gives a result with a standard deviation. The package calls the C library of
ricemath-agn with the FFI extension of PHP. It needs no other package.

## Install

You need PHP 8.2 or later with the `ffi` extension, and the C library `libricemath_agn_capi` built from this source
folder. This package is not on a package index. You use the folder `php/` of this source.

1. Build the C library: `cargo build --release -p ricemath-agn-capi`. The library is
   `target/release/libricemath_agn_capi.so` (`.dylib` on macOS, `ricemath_agn_capi.dll` on Windows).
2. Copy the folder `php/` of this source to your project, for example to `libs/ricemath-agn`.
3. Tell Composer about the folder with a path repository in the `composer.json` of your project, then run
   `composer update`:

```json
{
    "repositories": [{ "type": "path", "url": "libs/ricemath-agn" }],
    "require": { "ricemath/agn": "*@dev" }
}
```

4. Give the place of the C library. The package looks in this order: the environment variable
   `RICEMATH_AGN_LIB` (the full path of the library file), then the folder `php/lib/` of the package, then the
   search path of the system. When the package cannot load the library, the error lists each place that it tried.

Without Composer, call `require 'php/src/autoload.php';` instead of `vendor/autoload.php`.

## FFI in a web server

PHP allows the FFI extension only when the setting `ffi.enable` allows it. The default value is `preload`: FFI works
in the command line and in a script that `opcache.preload` runs, and a web request cannot load the C library.
To use the package in a web server you have two choices:

- Set `ffi.enable=1` in the `php.ini` of the pool that runs your code. Do this only for code that you trust,
  because the value 1 lets any script of the pool call any C function.
- Keep `ffi.enable=preload` for the web server and run the calls in a command line program (a worker or a
  queue job) with `php -d ffi.enable=1`.

To run the examples of this page from the command line, use `php -d ffi.enable=1 example.php`.

## A first call

Each function is a static method of the class `RiceMath\Agn\Agn`. The names are the names of the C library. The
arguments have the units in their names. All arguments and results are `float`, except where the table says
otherwise.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Agn\Agn;

$ratio = Agn::eddington_ratio(1.0e45, 1.0e8);
printf("Eddington ratio: %.10f\n", $ratio);
```

```output
Eddington ratio: 0.0795503694
```

## The same call with an uncertainty

A function with an uncertainty form has `_u` at the end of its name. Each number is a `Measured` (a value and a
standard deviation; a standard deviation of 0 means an exact number). The result is an `Uncertain` with three
fields:

- `value`: the result.
- `stdDev`: the standard deviation of the result.
- `warning`: `null` when there is no note. Otherwise a `Caution` with `kind` (`WarningKind::NearLimit`: an input is
  near the limit of the range; `WarningKind::OutsideCalibration`: an input is outside the range of the
  calibration) and `input` (the name of the input that caused the note).

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Agn\Agn;
use RiceMath\Agn\Measured;

$result = Agn::eddington_ratio_u(new Measured(1.0e45, 1.0e44), new Measured(1.0e8, 1.0e7));
printf("value: %.6f\n", $result->value);
printf("standard deviation: %.6f\n", $result->stdDev);
echo $result->warning === null ? "warning: none\n" : 'warning: ' . $result->warning->kind->name . "\n";

```

```output
value: 0.079550
standard deviation: 0.011250
warning: none
```

The last argument of a function with settings is the settings, or `null` for the default settings.
The `_propagate` form takes a list of rows as a correlation matrix, one row for each number, or `null` when the
numbers are independent. The `_budget` form gives a `Budget`: `fromInputs`, `fromSettings`, `scatter` (the parts of
the uncertainty) and `total`.

## Errors

A call that the library refuses throws `RiceMath\Agn\AgnException`. It has these fields:

- `kind`: an `ErrorKind` (for example `OutOfRange`, `NotFinite`, `BadStdDev`, `ConfigUnknownKey`).
- `argument`: the name of the argument or key, or `null`.
- `reason`: a short reason, or `null`.
- `configLine`: the line of a config error, or 0.
- `status`: the status code of the C library.
- `index`: for a batch call, the index of the element that failed, or `null`.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Agn\Agn;
use RiceMath\Agn\AgnException;

try {
    Agn::eddington_ratio(-1.0, 1.0e8);
} catch (AgnException $error) {
    echo 'kind: ', $error->kind->name, "\n";
    echo 'argument: ', $error->argument, "\n";
    echo 'message: ', $error->getMessage(), "\n";
}
echo "the program goes on\n";
```

```output
kind: OutOfRange
argument: luminosity_bol_erg_s
message: OutOfRange (luminosity_bol_erg_s)
the program goes on
```

## Settings

`Settings::defaults()` makes a settings object. The methods `set`, `setFraction`, `setNamed` and `applyYaml` change
it, and `get` and `validate` read it. The default settings of the process are never changed.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Agn\Agn;
use RiceMath\Agn\Settings;

$settings = Settings::defaults();
printf("default: %.6e erg/s\n", Agn::eddington_luminosity_erg_s(1.0e8, $settings));
$settings->set('electron_mean_molecular_weight', 1.2);
printf("changed: %.6e erg/s\n", Agn::eddington_luminosity_erg_s(1.0e8, $settings));
printf("process: %.6e erg/s\n", Agn::eddington_luminosity_erg_s(1.0e8));
```

```output
default: 1.257065e+46 erg/s
changed: 1.508478e+46 erg/s
process: 1.257065e+46 erg/s
```

## Arrays and batch calls

A function with the end `_batch` takes arrays of the same length and gives a list with one result for each element.
The class functions give a list of `AgnClass`. When one element fails, the call throws and the field `index` of the
error is the index of that element.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Agn\Agn;

$ratios = Agn::eddington_ratio_batch([1.0e45, 2.0e45, 4.0e45], [1.0e8, 1.0e8, 1.0e8]);
foreach ($ratios as $i => $ratio) {
    printf("%d: %.6f\n", $i, $ratio);
}
```

```output
0: 0.079550
1: 0.159101
2: 0.318201
```

## Functions and units

Each function has the plain call. A function with a settings form takes `?Settings $settings = null` as its last
argument. A function with a calibration set takes the key of the set as its first argument (a `string`). The column
Forms lists the other forms: `settings`, `u` (numbers with a standard deviation), `propagate` (correlation matrix),
`budget` and `batch`. A float form and the uncertain forms share the line of the plain call. A line that says
"not in this package" names a function of the C library that this package does not wrap, with the reason. The table
is written by `tools/gen_php.py`.

<!-- functions:start -->
| Call | Unit of the result | Result | Valid range | Forms |
|---|---|---|---|---|
| `eddington_luminosity_erg_s(mass_msun)` | erg/s | `4 pi G M m_p c mu_e / sigma_T` (float) | mass above 0 | settings, u, propagate |
| `eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g)` | erg/s | `4 pi G M c / kappa` (float) | both above 0 | settings, u, propagate |
| `electron_scattering_opacity_cm2_g(hydrogen_mass_fraction)` | cm^2/g | `sigma_T (1 + X) / (2 m_u)` (float) | X from 0 to 1 | settings, u, propagate |
| `eddington_ratio(luminosity_bol_erg_s, mass_msun)` | 1 | L divided by the Eddington luminosity (float) | both above 0 | settings, u, propagate |
| `accretion_rate_msun_yr(luminosity_bol_erg_s)` | Msun/yr | `L / (eta c^2)`; the hole grows by `(1 - eta)` times this (float) | L above 0 | settings, u, propagate |
| `eddington_accretion_rate_msun_yr(mass_msun)` | Msun/yr | Eddington luminosity `/ (k c^2)` (float) | mass above 0 | settings, u, propagate |
| `salpeter_time_yr(eddington_ratio)` | yr | e-folding time of the mass (float) | ratio above 0 | settings, u, propagate |
| `mass_after_growth_msun(mass_msun, eddington_ratio, time_yr)` | Msun | `M exp(t / t_Salpeter)` (float) | M and ratio above 0; t from 0 | settings, u, propagate |
| `accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination)` | Msun/yr | The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination (float) | - | settings, u, propagate, budget |
| `dimensionless_accretion_rate_thin_disc(luminosity_5100_erg_s, mass_msun, cos_inclination)` | - | The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s (float) | - | settings, u, propagate, budget |
| `rest_frame_lag_days(lag_observed_days, redshift)` | - | observed lag / (1 + z), days (float) | lag > 0, z >= 0 | u, propagate |
| `virial_product_msun(lag_days, line_width_km_s)` | - | `c tau W^2 / (G Msun)`, solar masses (float) | both > 0 | settings, u, propagate |
| `reverberation_log_mass_msun(width_kind, lag_days, line_width_km_s)` | - | log10 of the virial product plus the virial factor setting for the width kind (float) | both > 0 | settings, u, propagate |
| `single_epoch_log_mass_msun(line, line_width_km_s, luminosity_erg_s)` | - | the same with the default set of the line (float) | both > 0 | settings, u, propagate, budget |
| `hbeta_log_radius_light_days(luminosity_5100_erg_s)` | - | the same with `Settings::radius_luminosity_hbeta` (float) | L > 0 | settings, u, propagate, budget |
| `xray_bolometric_correction(luminosity_bol_erg_s)` | - | `K(L) = a (1 + (log10(L / L_sun) / b)^c)` (no unit) (float) | `L_bol` above `L_sun` (1 W = 1e7 erg/s) | settings, u, propagate, budget |
| `bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s)` | - | `K(L) L` (erg/s) (float) | `L` above `L_sun` | settings, u, propagate, budget |
| `alpha_ox(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz)` | - | `log10(L_2keV / L_2500) / log10(nu_2keV / nu_2500)` (float) | both above 0 | settings, u, propagate |
| `bolometric_luminosity_continuum_erg_s(band, luminosity_erg_s)` | - | `factor(band) * L` (erg/s); `band` is `ContinuumBand` (float) | `L` finite and above 0 | settings, u, propagate |
| `log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz)` | - | `y = ry + intercept + slope (x - rx)` of the field `lx_luv` (log10 of erg/s/Hz) (float) | argument finite | settings, u, propagate, budget |
| `alpha_ox_expected(log_luminosity_2500_erg_s_hz)` | - | the same form with the field `alpha_ox_luv` (the sign of `alpha_ox`) (float) | argument finite | settings, u, propagate |
| `power_law_band_ratio(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev)` | - | energy flux in band "to" over band "from" for `N(E) ~ E^-G`, no absorption; smooth at `G = 2` (float) | none | u, propagate |
| `xray_luminosity_erg_s(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index)` | - | `4 pi D^2 F (1+z)^(G-2)` (float) | erg/s | settings, u, propagate |
| `log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s)` | - | field `xray_mir` (`asmus15_x_from_mir`); log10 of nuclear `nu L_nu` at 12 um in, log10 of intrinsic 2-10 keV luminosity out (float) | log10 erg/s | settings, u, propagate |
| `radio_luminosity_w_hz(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index)` | - | `4 pi D^2 S (1+z)^-(1+alpha)` for `S_nu ~ nu^alpha` (float) | W/Hz | settings, u, propagate |
| `radio_loudness(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy)` | - | `R = f(6 cm) / f(2500 A)` of rest-frame flux densities, `S_R (nu_R / ((1+z) nu))^alpha / S_2500`, `nu_R = radio_loudness_frequency_ghz` (float) | none | settings, u, propagate |
| `log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s, log_mass_msun)` | - | field `fundamental_plane_radio` (`merloni03_fundamental_plane`); log10 `nu L_nu` of the core at 5 GHz (float) | log10 erg/s | settings, u, propagate, budget |
| `log_mass_msun_from_fundamental_plane(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s)` | - | field `fundamental_plane_mass` (`gultekin19_mass_predictor`); a fit with the mass as the dependent variable, not the inverse of the line above (float) | log10 Msun | settings, u, propagate, budget |
| `virial_log_mass_msun(set_key, line_width_km_s, luminosity_erg_s)` | - | log10 mass from the set of the caller (float) | both > 0 | u, propagate, budget |
| `radius_luminosity_log_radius_light_days(set_key, luminosity_erg_s)` | - | log10 radius in light-days from the set of the caller (float) | L > 0 | u, propagate, budget |
| `bolometric_luminosity_constant_erg_s(set_key, luminosity_erg_s)` | - | `factor * L` (erg/s) (float) | `L` finite and above 0 | u, propagate, budget |
| `bolometric_luminosity_power_law_erg_s(set_key, luminosity_erg_s)` | - | `coefficient (L / reference)^exponent L` (erg/s) (float) | `L` finite and above 0 | u, propagate |
| `log_cavity_power_erg_s(set_key, log_radio_luminosity_erg_s)` | - | mechanical power from a `LogLinearRelation`; reads no setting (no `_with`; the other forms take the set first) (float) | log10 erg/s | u, propagate, budget |
| `log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s)` | - | the same with `Settings::scaling_velocity_dispersion` (default `kh13_msigma`) (float) | velocity_dispersion_km_s > 0 | - |
| `log_mass_msun_from_bulge_mass(bulge_mass_msun)` | - | the same with `Settings::scaling_bulge_mass` (default `kh13_mbulge`) (float) | bulge_mass_msun > 0 | - |
| `log_mass_msun_from_bulge_luminosity_k(bulge_luminosity_k_lsun)` | - | the same with `Settings::scaling_bulge_luminosity_k` (default `kh13_mlk`) (float) | luminosity_k_lsun > 0 | - |
| `log_mass_msun_from_bulge_luminosity_v(bulge_luminosity_v_lsun)` | - | the same with `Settings::scaling_bulge_luminosity_v` (default `mm13_ml_early`) (float) | luminosity_v_lsun > 0 | - |
| `log_mass_msun_from_stellar_mass(stellar_mass_msun)` | - | the same with `Settings::scaling_stellar_mass` (default `rv15_mbh_mstar_agn`) (float) | stellar_mass_msun > 0 | - |
| `sphere_of_influence_radius_pc(mass_msun, velocity_dispersion_km_s)` | - | `G M / sigma^2` in parsec (the constants of the settings) (float) | both > 0 | settings, u, propagate |
| `sphere_of_influence_angle_arcsec(mass_msun, velocity_dispersion_km_s, distance_mpc)` | - | the radius over the distance, times 648000 / pi, arcsecond (float) | all > 0 | settings, u, propagate |
| `host_log_mass_msun(set_key, host_property)` | - | log10 mass from the set of the caller (`_u`, `_propagate`, `_budget`; no `_with`) (float) | x > 0 | u, propagate, budget |
| `demarcation_log_ratio(curve_key, log_x)` | - | y of the curve (dex); error at or on the right of the pole (float) | plain, `_u`, `_propagate` | u, propagate |
| `demarcation_excess_dex(curve_key, log_x, log_y)` | - | `log_y` minus the curve (dex); vertical distance, not the shortest one (float) | plain, `_u`, `_propagate` | u, propagate |
| `nii_class(log_nii_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [N II] diagram (AgnClass) | - | settings |
| `sii_class(log_sii_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [S II] diagram (AgnClass) | - | settings |
| `oi_class(log_oi_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [O I] diagram (AgnClass) | - | settings |
| `combined_class(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb)` | class | `EmissionLineClass` (also `Ambiguous`) (AgnClass) | plain, `_with` | settings |
| `electron_density_cm3(doublet, ratio)` | - | cm^-3; linear ratio 6716/6731 or 3729/3726 (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `electron_temperature_oiii_k(ratio)` | - | K; linear ratio (4959+5007)/4363 (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `outflow_max_velocity_km_s(velocity_shift_km_s, sigma_km_s)` | km/s | km/s; `\ (float) | shift\ | settings, u, propagate |
| `ionised_gas_mass_balmer_msun(line, luminosity_erg_s, density_cm3)` | Msun | Msun; `Hbeta` or `Halpha` (`Oiii5007` is an error: use the next function) (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `ionised_gas_mass_oiii_msun(luminosity_erg_s, density_cm3, log_oxygen_to_solar)` | Msun | Msun; `log_oxygen_to_solar` is log10 of the oxygen abundance in solar units (0: solar) (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `mass_outflow_rate_msun_yr(mass_msun, velocity_km_s, radius_kpc)` | Msun/yr | Msun/yr; `B M v / R` (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `outflow_kinetic_power_erg_s(mass_rate_msun_yr, velocity_km_s, sigma_km_s)` | erg/s | erg/s; `(Mdot / 2)(v^2 + 3 sigma^2)`, sigma along one axis (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `outflow_momentum_rate_dyn(mass_rate_msun_yr, velocity_km_s)` | dyn | dyn; divide by `L / c` (L in erg/s, c in cm/s) to compare with the radiation momentum (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `double_power_law_per_dex(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | - | `phi_star / (r^g1 + r^g2)`, `r = 10^(logL - logL*)`; `phi_star / 2` at the break (float) | plain, `_u`, `_propagate` | u, propagate |
| `double_power_law_per_mag(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | - | the form per magnitude (`0.4 (alpha+1) d` in the exponents) (float) | plain, `_u`, `_propagate` | u, propagate |
| `bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift)` | - | Mpc^-3 dex^-1; Hopkins et al. 2007; `bolometric_lf` (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift)` | - | Mpc^-3 dex^-1 (h70); Ueda et al. 2014 LDDE; `xray_lf` (float) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `irac_agn_selected(flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4)` | class | `bool`: the wedge of Donley et al. 2012; `irac_wedge` (bool) | plain, `_with` | settings |
| `virial_log_mass_msun_batch(set_key, line_width_km_s, luminosity_erg_s)` | - | log10 mass from the set of the caller (list of results) | both > 0 | - |
| `single_epoch_log_mass_msun_batch(line, line_width_km_s, luminosity_erg_s)` | - | the same with the default set of the line (list of results) | both > 0 | - |
| `eddington_ratio_batch(luminosity_bol_erg_s, mass_msun)` | 1 | L divided by the Eddington luminosity (list of results) | both above 0 | - |
| `bolometric_luminosity_continuum_erg_s_batch(band, luminosity_erg_s)` | - | `factor(band) * L` (erg/s); `band` is `ContinuumBand` (list of results) | `L` finite and above 0 | - |
| `nii_class_batch(log_nii_ha, log_oiii_hb)` | class | For each element: the class ('RM_AGN_CLASS_*') in the [N II] diagram (list of results) | - | - |
| `sii_class_batch(log_sii_ha, log_oiii_hb)` | class | For each element: the class ('RM_AGN_CLASS_*') in the [S II] diagram (list of results) | - | - |
| `oi_class_batch(log_oi_ha, log_oiii_hb)` | class | For each element: the class ('RM_AGN_CLASS_*') in the [O I] diagram (list of results) | - | - |
| `double_power_law_per_dex_batch(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | - | `phi_star / (r^g1 + r^g2)`, `r = 10^(logL - logL*)`; `phi_star / 2` at the break (list of results) | plain, `_u`, `_propagate` | - |
| `double_power_law_per_mag_batch(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | - | the form per magnitude (`0.4 (alpha+1) d` in the exponents) (list of results) | plain, `_u`, `_propagate` | - |
| `bolometric_lf_per_dex_mpc3_batch(log_luminosity_bol_erg_s, redshift)` | - | Mpc^-3 dex^-1; Hopkins et al. 2007; `bolometric_lf` (list of results) | plain, `_with`, `_u`, `_propagate` | - |
| `virial_log_mass_msun_batch(set_key, line_width_km_s, luminosity_erg_s)` | - | log10 mass from the set of the caller (list of results) | both > 0 | batch |
| `single_epoch_log_mass_msun_batch(line, line_width_km_s, luminosity_erg_s)` | - | the same with the default set of the line (list of results) | both > 0 | batch |
| `eddington_ratio_batch(luminosity_bol_erg_s, mass_msun)` | 1 | L divided by the Eddington luminosity (list of results) | both above 0 | batch |
| `bolometric_luminosity_continuum_erg_s_batch(band, luminosity_erg_s)` | - | `factor(band) * L` (erg/s); `band` is `ContinuumBand` (list of results) | `L` finite and above 0 | batch |
| `nii_class_batch(log_nii_ha, log_oiii_hb)` | class | For each element: the class ('RM_AGN_CLASS_*') in the [N II] diagram (list of results) | - | batch |
| `sii_class_batch(log_sii_ha, log_oiii_hb)` | class | For each element: the class ('RM_AGN_CLASS_*') in the [S II] diagram (list of results) | - | batch |
| `oi_class_batch(log_oi_ha, log_oiii_hb)` | class | For each element: the class ('RM_AGN_CLASS_*') in the [O I] diagram (list of results) | - | batch |
| `double_power_law_per_dex_batch(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | - | `phi_star / (r^g1 + r^g2)`, `r = 10^(logL - logL*)`; `phi_star / 2` at the break (list of results) | plain, `_u`, `_propagate` | batch |
| `double_power_law_per_mag_batch(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | - | the form per magnitude (`0.4 (alpha+1) d` in the exponents) (list of results) | plain, `_u`, `_propagate` | batch |
| `bolometric_lf_per_dex_mpc3_batch(log_luminosity_bol_erg_s, redshift)` | - | Mpc^-3 dex^-1; Hopkins et al. 2007; `bolometric_lf` (list of results) | plain, `_with`, `_u`, `_propagate` | batch |
| `settings_size(Settings::defaults())` | - | the size of the block (used by `defaults`) | - | settings |
| `settings_align(Settings::defaults())` | - | the alignment of the block (used by `defaults`) | - | settings |
| `settings_default(Settings::defaults())` | - | the default settings (Settings) | - | settings |
| `settings_get(get(key))` | - | the value and standard deviation of a key (Measured) | - | settings |
| `settings_set(set(key, value, stdDev))` | - | sets a key to a number with a standard deviation | - | settings |
| `settings_set_fraction(setFraction(key, num, den))` | - | sets a key to an exact fraction | - | settings |
| `settings_set_named(setNamed(key, setKey))` | - | sets a key to the value of a calibration set | - | settings |
| `settings_apply_yaml(applyYaml(yaml))` | - | applies YAML text (gives the number of keys set) | - | settings |
| `settings_validate(validate())` | - | checks the settings; throws an error when not valid | - | settings |
| `profile_velocities` | - | not in this package: it takes two arrays and gives a record of nine velocities; call the C function with FFI | - | - |
| `gaussian_sum_velocities` | - | not in this package: it takes an array of records; call the C function with FFI | - | - |
| `double_power_law_mag_parameters` | - | not in this package: it gives a record of three numbers for the magnitude form; call the C function with FFI | - | - |
| `one_over_va_density` | - | not in this package: it takes an array of volumes and a bin width; call the C function with FFI | - | - |
| `binned_density` | - | not in this package: it takes a count and two arrays; call the C function with FFI | - | - |
| `settings_apply_env_text` | - | not in this package: the settings of a PHP program come from set, setNamed and applyYaml; the environment text form is not needed | - | - |
| `settings_apply_env_var` | - | not in this package: the settings of a PHP program come from set, setNamed and applyYaml; the environment variable form is not needed | - | - |
| `settings_yaml` | - | not in this package: it fills a buffer of the caller with text; a PHP program reads one key with get | - | - |
| `settings_fingerprint` | - | not in this package: it gives a 64-bit fingerprint that PHP integers cannot hold without sign change; not needed | - | - |
| `settings_info_count` | - | not in this package: it lists the descriptions of settings with static text; see docs/pages/settings.md | - | - |
| `settings_info` | - | not in this package: it lists the descriptions of settings with static text; see docs/pages/settings.md | - | - |
| `accretion_rate_msun_yr_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_msun_yr_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_msun_yr_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_msun_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_msun_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_msun_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_thin_disc_msun_yr_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_thin_disc_msun_yr_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_thin_disc_msun_yr_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_thin_disc_msun_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_thin_disc_msun_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `accretion_rate_thin_disc_msun_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_expected_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_expected_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_expected_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_expected_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_expected_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_expected_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `alpha_ox_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_lf_per_dex_mpc3_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_lf_per_dex_mpc3_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_lf_per_dex_mpc3_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_lf_per_dex_mpc3_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_lf_per_dex_mpc3_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_lf_per_dex_mpc3_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_constant_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_constant_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_constant_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_continuum_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_continuum_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_continuum_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_continuum_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_continuum_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_continuum_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_power_law_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_power_law_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_power_law_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_xray_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_xray_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `bolometric_luminosity_xray_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `combined_class_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `combined_class_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `combined_class_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `combined_class_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `combined_class_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `combined_class_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `demarcation_excess_dex_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `demarcation_excess_dex_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `demarcation_excess_dex_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `demarcation_log_ratio_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `demarcation_log_ratio_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `demarcation_log_ratio_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `dimensionless_accretion_rate_thin_disc_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `dimensionless_accretion_rate_thin_disc_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `dimensionless_accretion_rate_thin_disc_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `dimensionless_accretion_rate_thin_disc_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `dimensionless_accretion_rate_thin_disc_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `dimensionless_accretion_rate_thin_disc_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `double_power_law_per_dex_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `double_power_law_per_dex_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `double_power_law_per_dex_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `double_power_law_per_mag_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `double_power_law_per_mag_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `double_power_law_per_mag_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_accretion_rate_msun_yr_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_accretion_rate_msun_yr_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_accretion_rate_msun_yr_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_accretion_rate_msun_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_accretion_rate_msun_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_accretion_rate_msun_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_opacity_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_opacity_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_opacity_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_opacity_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_opacity_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_luminosity_opacity_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_ratio_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_ratio_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_ratio_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_ratio_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_ratio_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `eddington_ratio_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_density_cm3_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_density_cm3_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_density_cm3_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_density_cm3_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_density_cm3_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_density_cm3_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_scattering_opacity_cm2_g_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_scattering_opacity_cm2_g_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_scattering_opacity_cm2_g_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_scattering_opacity_cm2_g_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_scattering_opacity_cm2_g_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_scattering_opacity_cm2_g_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_temperature_oiii_k_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_temperature_oiii_k_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_temperature_oiii_k_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_temperature_oiii_k_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_temperature_oiii_k_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `electron_temperature_oiii_k_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `hbeta_log_radius_light_days_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `hbeta_log_radius_light_days_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `hbeta_log_radius_light_days_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `hbeta_log_radius_light_days_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `hbeta_log_radius_light_days_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `hbeta_log_radius_light_days_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `host_log_mass_msun_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `host_log_mass_msun_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `host_log_mass_msun_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_balmer_msun_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_balmer_msun_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_balmer_msun_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_balmer_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_balmer_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_balmer_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_oiii_msun_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_oiii_msun_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_oiii_msun_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_oiii_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_oiii_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `ionised_gas_mass_oiii_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `irac_agn_selected_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `irac_agn_selected_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `irac_agn_selected_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `irac_agn_selected_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `irac_agn_selected_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `irac_agn_selected_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_cavity_power_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_cavity_power_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_cavity_power_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_kev_erg_s_hz_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_kev_erg_s_hz_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_kev_erg_s_hz_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_kev_erg_s_hz_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_kev_erg_s_hz_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_luminosity_2_kev_erg_s_hz_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_luminosity_k_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_luminosity_k_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_luminosity_k_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_luminosity_v_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_luminosity_v_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_luminosity_v_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_mass_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_mass_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_bulge_mass_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_fundamental_plane_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_fundamental_plane_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_fundamental_plane_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_fundamental_plane_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_fundamental_plane_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_fundamental_plane_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_stellar_mass_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_stellar_mass_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_stellar_mass_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_velocity_dispersion_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_velocity_dispersion_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_mass_msun_from_velocity_dispersion_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_radio_core_luminosity_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_radio_core_luminosity_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_radio_core_luminosity_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_radio_core_luminosity_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_radio_core_luminosity_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `log_radio_core_luminosity_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_after_growth_msun_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_after_growth_msun_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_after_growth_msun_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_after_growth_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_after_growth_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_after_growth_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_outflow_rate_msun_yr_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_outflow_rate_msun_yr_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_outflow_rate_msun_yr_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_outflow_rate_msun_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_outflow_rate_msun_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `mass_outflow_rate_msun_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `nii_class_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `nii_class_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `nii_class_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `nii_class_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `nii_class_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `nii_class_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `oi_class_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `oi_class_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `oi_class_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `oi_class_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `oi_class_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `oi_class_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_kinetic_power_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_kinetic_power_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_kinetic_power_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_kinetic_power_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_kinetic_power_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_kinetic_power_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_max_velocity_km_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_max_velocity_km_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_max_velocity_km_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_max_velocity_km_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_max_velocity_km_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_max_velocity_km_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_momentum_rate_dyn_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_momentum_rate_dyn_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_momentum_rate_dyn_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_momentum_rate_dyn_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_momentum_rate_dyn_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `outflow_momentum_rate_dyn_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `power_law_band_ratio_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `power_law_band_ratio_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `power_law_band_ratio_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_loudness_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_loudness_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_loudness_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_loudness_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_loudness_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_loudness_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_luminosity_w_hz_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_luminosity_w_hz_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_luminosity_w_hz_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_luminosity_w_hz_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_luminosity_w_hz_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `radio_luminosity_w_hz_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `radius_luminosity_log_radius_light_days_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `radius_luminosity_log_radius_light_days_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `radius_luminosity_log_radius_light_days_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `rest_frame_lag_days_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `rest_frame_lag_days_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `rest_frame_lag_days_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `reverberation_log_mass_msun_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `reverberation_log_mass_msun_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `reverberation_log_mass_msun_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `reverberation_log_mass_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `reverberation_log_mass_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `reverberation_log_mass_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `salpeter_time_yr_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `salpeter_time_yr_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `salpeter_time_yr_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `salpeter_time_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `salpeter_time_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `salpeter_time_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `sii_class_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `sii_class_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `sii_class_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `sii_class_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `sii_class_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `sii_class_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `single_epoch_log_mass_msun_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `single_epoch_log_mass_msun_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `single_epoch_log_mass_msun_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `single_epoch_log_mass_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `single_epoch_log_mass_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `single_epoch_log_mass_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_angle_arcsec_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_angle_arcsec_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_angle_arcsec_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_angle_arcsec_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_angle_arcsec_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_angle_arcsec_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_radius_pc_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_radius_pc_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_radius_pc_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_radius_pc_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_radius_pc_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `sphere_of_influence_radius_pc_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_log_mass_msun_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_log_mass_msun_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_log_mass_msun_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_product_msun_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_product_msun_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_product_msun_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_product_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_product_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `virial_product_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_bolometric_correction_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_bolometric_correction_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_bolometric_correction_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_lf_per_dex_mpc3_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_lf_per_dex_mpc3_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_lf_per_dex_mpc3_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_lf_per_dex_mpc3_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_lf_per_dex_mpc3_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_lf_per_dex_mpc3_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_luminosity_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_luminosity_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_luminosity_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_luminosity_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_luminosity_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - | - |
| `xray_luminosity_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - | - |
<!-- functions:end -->

## Release notes

- 0.1.0: first version. The functions of the C library, the forms with uncertainty, the settings, the batch calls and
  the errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
