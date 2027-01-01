<!-- user-page -->
# ricemath-agn for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)


The Java package `com.ricemath.agn` gives the formulas of the ricemath-agn library for active galactic nuclei
(black hole mass, Eddington ratio, bolometric luminosity, line diagnostics, luminosity functions and more). Each
formula has the cited constants of its papers as settings that you can change. Each function has a form that takes
numbers with a standard deviation and gives a result with a standard deviation. The package calls the C library of
ricemath-agn. It has no other dependency.

## Install

You need Java 22 or later. The Maven artifact bundles the native libraries, so no separate C library
installation is needed. Use `--enable-native-access=ALL-UNNAMED` when you run Java.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-agn</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-agn:0.1.0'
```

The jar holds Linux x86_64 and aarch64, macOS x86_64 and aarch64, and Windows x86_64.
It extracts the matching `native/<os>-<arch>/<file>` resource into a private temporary folder,
loads it, and removes it when the JVM exits. Windows aarch64 is not bundled.
An unsupported platform gives an error naming the platform and `ricemath.agn.library`.

To use your own native build, set `-Dricemath.agn.library=PATH`, or set `RMJ_LIBRARY`.
The property takes precedence over the variable; either overrides the bundled library.
For a source build, compile `java/src/com/ricemath/agn/*.java` and
`java/generated/com/ricemath/agn/*.java` with `javac --release 22` and supply that native path.

## A first call

Each function is a static method of the class `Agn`. The names are the names of the C library. The arguments
have the units in their names.

```java
import com.ricemath.agn.Agn;

public class Example {
    public static void main(String[] args) {
        double ratio = Agn.eddington_ratio(1.0e45, 1.0e8);
        System.out.println("Eddington ratio: " + ratio);
    }
}
```

```output
Eddington ratio: 0.0795503694336722
```

## The same call with an uncertainty

A function with an uncertainty form has `_u`. Each number is a `Measured` (value and standard deviation; a
standard deviation of 0 means an exact number). The result is an `Uncertain` with `value()`, `stdDev()` and
`warning()` (null, or a `Caution` with the kind `NEAR_LIMIT` or `OUTSIDE_CALIBRATION`). The last argument is the
settings; null means the settings of the process. The `_propagate` form takes a correlation matrix
with one row for each number. The `_budget` form gives a `Budget`: the parts of the uncertainty from the inputs,
from the settings and from the scatter of the relation, and the total.

```java
import com.ricemath.agn.Agn;
import com.ricemath.agn.Measured;
import com.ricemath.agn.Uncertain;

public class Example {
    public static void main(String[] args) {
        Uncertain u = Agn.eddington_ratio_u(new Measured(1.0e45, 1.0e44), new Measured(1.0e8, 1.0e7), null);
        System.out.println("value: " + u.value());
        System.out.println("standard deviation: " + u.stdDev());
        System.out.println("warning: " + u.warning());
        double[][] correlation = {{1.0, 0.5}, {0.5, 1.0}};
        Uncertain c = Agn.eddington_ratio_propagate(new Measured(1.0e45, 1.0e44), new Measured(1.0e8, 1.0e7),
                correlation, null);
        System.out.println("with correlation 0.5: " + c.stdDev());
    }
}
```

```output
value: 0.0795503694336722
standard deviation: 0.011250121134488936
warning: null
with correlation 0.5: 0.00795503694336722
```

## Errors

A call that the library refuses throws `AgnException`. It has `kind()` (for example `OutOfRange`, `NotFinite`,
`BadStdDev`, `BadCorrelation`, `UnknownKey`), `argument()` (the name of the argument or key), `reason()`, `line()`
(the line of a config error, or 0) and `status()` (the code of the C library). The process goes on after the
error.

```java
import com.ricemath.agn.Agn;
import com.ricemath.agn.AgnException;

public class Example {
    public static void main(String[] args) {
        try {
            Agn.eddington_ratio(-1.0, 1.0e8);
        } catch (AgnException e) {
            System.out.println("kind: " + e.kind());
            System.out.println("argument: " + e.argument());
            System.out.println("message: " + e.getMessage());
        }
    }
}
```

```output
kind: OutOfRange
argument: luminosity_bol_erg_s
message: OutOfRange (luminosity_bol_erg_s)
```

## Settings

A function that uses a constant of a paper has a second form with a `Settings` argument. The class `Settings`
has the defaults. It reads settings from a file (`Settings.fromFile(path)`, section `agn` of a YAML file), from the
variables `RICEMATH_AGN_*` (`Settings.fromEnv()`), from the text of a `.env` file (`Settings.fromEnvFile(path)`)
or from YAML text (`applyYaml`). The C library parses the text. `set(key, value, stdDev)`,
`setFraction(key, numerator, denominator)` and `setNamed(key, setName)` change one key. `get(key)` reads a
number. `Settings.setDefault(settings)` sets the settings that a call without a settings argument uses.
`yaml()` writes the settings as YAML. `describe()` lists each setting with value, unit, citation and where the
value came from. `copy()` makes an independent copy. Do not change one `Settings` object from two threads at the
same time; calls from many threads are safe.

```java
import com.ricemath.agn.Agn;
import com.ricemath.agn.Settings;

public class Example {
    public static void main(String[] args) {
        Settings settings = new Settings();
        settings.set("electron_mean_molecular_weight", 1.2);
        System.out.println("default: " + Agn.eddington_luminosity_erg_s(1.0e8));
        System.out.println("own settings: " + Agn.eddington_luminosity_erg_s(1.0e8, settings));
        settings.describe().lines().filter(l -> l.startsWith("electron_mean_molecular_weight =")).forEach(System.out::println);
    }
}
```

```output
default: 1.2570651866472896E46
own settings: 1.5084782239767472E46
electron_mean_molecular_weight = 1.2; eddington_pure_h (Section 2.2, Eq. 44); source: program set()
```

## Arrays and records

`AgnArrays` has the functions that take arrays or give a record: `profile_velocities`,
`gaussian_sum_velocities`, `double_power_law_mag_parameters`, `one_over_va_density` and `binned_density`.

## Functions and units

Each function has the plain call. A function with a settings form also has the same call with a last argument
`Settings settings`. A function with a calibration set takes the key of the set as first argument (a `String`).
The table is written by `tools/gen_java.py`. The column Forms lists the other forms: `u` (uncertain numbers),
`propagate` (correlation matrix), `budget`.

<!-- functions:start -->
| Call | Unit of the result | Result | Valid range | Forms |
|---|---|---|---|---|
| `eddington_luminosity_erg_s(mass_msun)` | erg/s | `4 pi G M m_p c mu_e / sigma_T` (double) | mass above 0 | settings, u, propagate |
| `eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g)` | erg/s | `4 pi G M c / kappa` (double) | both above 0 | settings, u, propagate |
| `electron_scattering_opacity_cm2_g(hydrogen_mass_fraction)` | cm^2/g | `sigma_T (1 + X) / (2 m_u)` (double) | X from 0 to 1 | settings, u, propagate |
| `eddington_ratio(luminosity_bol_erg_s, mass_msun)` | 1 | L divided by the Eddington luminosity (double) | both above 0 | settings, u, propagate |
| `accretion_rate_msun_yr(luminosity_bol_erg_s)` | Msun/yr | `L / (eta c^2)`; the hole grows by `(1 - eta)` times this (double) | L above 0 | settings, u, propagate |
| `eddington_accretion_rate_msun_yr(mass_msun)` | Msun/yr | Eddington luminosity `/ (k c^2)` (double) | mass above 0 | settings, u, propagate |
| `salpeter_time_yr(eddington_ratio)` | yr | e-folding time of the mass (double) | ratio above 0 | settings, u, propagate |
| `mass_after_growth_msun(mass_msun, eddington_ratio, time_yr)` | Msun | `M exp(t / t_Salpeter)` (double) | M and ratio above 0; t from 0 | settings, u, propagate |
| `accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination)` | Msun/yr | The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination (double) | - | settings, u, propagate, budget |
| `dimensionless_accretion_rate_thin_disc(luminosity_5100_erg_s, mass_msun, cos_inclination)` | - | The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s (double) | - | settings, u, propagate, budget |
| `rest_frame_lag_days(lag_observed_days, redshift)` | - | observed lag / (1 + z), days (double) | lag > 0, z >= 0 | u, propagate |
| `virial_product_msun(lag_days, line_width_km_s)` | - | `c tau W^2 / (G Msun)`, solar masses (double) | both > 0 | settings, u, propagate |
| `reverberation_log_mass_msun(width_kind, lag_days, line_width_km_s)` | - | log10 of the virial product plus the virial factor setting for the width kind (double) | both > 0 | settings, u, propagate |
| `single_epoch_log_mass_msun(line, line_width_km_s, luminosity_erg_s)` | - | the same with the default set of the line (double) | both > 0 | settings, u, propagate, budget |
| `hbeta_log_radius_light_days(luminosity_5100_erg_s)` | - | the same with `Settings::radius_luminosity_hbeta` (double) | L > 0 | settings, u, propagate, budget |
| `xray_bolometric_correction(luminosity_bol_erg_s)` | - | `K(L) = a (1 + (log10(L / L_sun) / b)^c)` (no unit) (double) | `L_bol` above `L_sun` (1 W = 1e7 erg/s) | settings, u, propagate, budget |
| `bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s)` | - | `K(L) L` (erg/s) (double) | `L` above `L_sun` | settings, u, propagate, budget |
| `alpha_ox(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz)` | - | `log10(L_2keV / L_2500) / log10(nu_2keV / nu_2500)` (double) | both above 0 | settings, u, propagate |
| `bolometric_luminosity_continuum_erg_s(band, luminosity_erg_s)` | - | `factor(band) * L` (erg/s); `band` is `ContinuumBand` (double) | `L` finite and above 0 | settings, u, propagate |
| `log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz)` | - | `y = ry + intercept + slope (x - rx)` of the field `lx_luv` (log10 of erg/s/Hz) (double) | argument finite | settings, u, propagate, budget |
| `alpha_ox_expected(log_luminosity_2500_erg_s_hz)` | - | the same form with the field `alpha_ox_luv` (the sign of `alpha_ox`) (double) | argument finite | settings, u, propagate |
| `power_law_band_ratio(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev)` | - | energy flux in band "to" over band "from" for `N(E) ~ E^-G`, no absorption; smooth at `G = 2` (double) | none | u, propagate |
| `xray_luminosity_erg_s(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index)` | - | `4 pi D^2 F (1+z)^(G-2)` (double) | erg/s | settings, u, propagate |
| `log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s)` | - | field `xray_mir` (`asmus15_x_from_mir`); log10 of nuclear `nu L_nu` at 12 um in, log10 of intrinsic 2-10 keV luminosity out (double) | log10 erg/s | settings, u, propagate |
| `radio_luminosity_w_hz(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index)` | - | `4 pi D^2 S (1+z)^-(1+alpha)` for `S_nu ~ nu^alpha` (double) | W/Hz | settings, u, propagate |
| `radio_loudness(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy)` | - | `R = f(6 cm) / f(2500 A)` of rest-frame flux densities, `S_R (nu_R / ((1+z) nu))^alpha / S_2500`, `nu_R = radio_loudness_frequency_ghz` (double) | none | settings, u, propagate |
| `log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s, log_mass_msun)` | - | field `fundamental_plane_radio` (`merloni03_fundamental_plane`); log10 `nu L_nu` of the core at 5 GHz (double) | log10 erg/s | settings, u, propagate, budget |
| `log_mass_msun_from_fundamental_plane(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s)` | - | field `fundamental_plane_mass` (`gultekin19_mass_predictor`); a fit with the mass as the dependent variable, not the inverse of the line above (double) | log10 Msun | settings, u, propagate, budget |
| `virial_log_mass_msun(setKey, line_width_km_s, luminosity_erg_s)` | - | log10 mass from the set of the caller (double) | both > 0 | u, propagate, budget |
| `radius_luminosity_log_radius_light_days(setKey, luminosity_erg_s)` | - | log10 radius in light-days from the set of the caller (double) | L > 0 | u, propagate, budget |
| `bolometric_luminosity_constant_erg_s(setKey, luminosity_erg_s)` | - | `factor * L` (erg/s) (double) | `L` finite and above 0 | u, propagate, budget |
| `bolometric_luminosity_power_law_erg_s(setKey, luminosity_erg_s)` | - | `coefficient (L / reference)^exponent L` (erg/s) (double) | `L` finite and above 0 | u, propagate |
| `log_cavity_power_erg_s(setKey, log_radio_luminosity_erg_s)` | - | mechanical power from a `LogLinearRelation`; reads no setting (no `_with`; the other forms take the set first) (double) | log10 erg/s | u, propagate, budget |
| `log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s)` | - | the same with `Settings::scaling_velocity_dispersion` (default `kh13_msigma`) (double) | velocity_dispersion_km_s > 0 | - |
| `log_mass_msun_from_bulge_mass(bulge_mass_msun)` | - | the same with `Settings::scaling_bulge_mass` (default `kh13_mbulge`) (double) | bulge_mass_msun > 0 | - |
| `log_mass_msun_from_bulge_luminosity_k(bulge_luminosity_k_lsun)` | - | the same with `Settings::scaling_bulge_luminosity_k` (default `kh13_mlk`) (double) | luminosity_k_lsun > 0 | - |
| `log_mass_msun_from_bulge_luminosity_v(bulge_luminosity_v_lsun)` | - | the same with `Settings::scaling_bulge_luminosity_v` (default `mm13_ml_early`) (double) | luminosity_v_lsun > 0 | - |
| `log_mass_msun_from_stellar_mass(stellar_mass_msun)` | - | the same with `Settings::scaling_stellar_mass` (default `rv15_mbh_mstar_agn`) (double) | stellar_mass_msun > 0 | - |
| `sphere_of_influence_radius_pc(mass_msun, velocity_dispersion_km_s)` | - | `G M / sigma^2` in parsec (the constants of the settings) (double) | both > 0 | settings, u, propagate |
| `sphere_of_influence_angle_arcsec(mass_msun, velocity_dispersion_km_s, distance_mpc)` | - | the radius over the distance, times 648000 / pi, arcsecond (double) | all > 0 | settings, u, propagate |
| `host_log_mass_msun(setKey, host_property)` | - | log10 mass from the set of the caller (`_u`, `_propagate`, `_budget`; no `_with`) (double) | x > 0 | u, propagate, budget |
| `demarcation_log_ratio(setKey, log_x)` | - | y of the curve (dex); error at or on the right of the pole (double) | plain, `_u`, `_propagate` | u, propagate |
| `demarcation_excess_dex(setKey, log_x, log_y)` | - | `log_y` minus the curve (dex); vertical distance, not the shortest one (double) | plain, `_u`, `_propagate` | u, propagate |
| `nii_class(log_nii_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [N II] diagram (`AgnClass`) | - | settings |
| `sii_class(log_sii_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [S II] diagram (`AgnClass`) | - | settings |
| `oi_class(log_oi_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [O I] diagram (`AgnClass`) | - | settings |
| `combined_class(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb)` | class | `EmissionLineClass` (also `Ambiguous`) (`AgnClass`) | plain, `_with` | settings |
| `electron_density_cm3(doublet, ratio)` | - | cm^-3; linear ratio 6716/6731 or 3729/3726 (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `electron_temperature_oiii_k(ratio)` | - | K; linear ratio (4959+5007)/4363 (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `outflow_max_velocity_km_s(velocity_shift_km_s, sigma_km_s)` | km/s | km/s; `\ (double) | shift\ | settings, u, propagate |
| `ionised_gas_mass_balmer_msun(line, luminosity_erg_s, density_cm3)` | Msun | Msun; `Hbeta` or `Halpha` (`Oiii5007` is an error: use the next function) (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `ionised_gas_mass_oiii_msun(luminosity_erg_s, density_cm3, log_oxygen_to_solar)` | Msun | Msun; `log_oxygen_to_solar` is log10 of the oxygen abundance in solar units (0: solar) (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `mass_outflow_rate_msun_yr(mass_msun, velocity_km_s, radius_kpc)` | Msun/yr | Msun/yr; `B M v / R` (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `outflow_kinetic_power_erg_s(mass_rate_msun_yr, velocity_km_s, sigma_km_s)` | erg/s | erg/s; `(Mdot / 2)(v^2 + 3 sigma^2)`, sigma along one axis (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `outflow_momentum_rate_dyn(mass_rate_msun_yr, velocity_km_s)` | dyn | dyn; divide by `L / c` (L in erg/s, c in cm/s) to compare with the radiation momentum (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `double_power_law_per_dex(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | - | `phi_star / (r^g1 + r^g2)`, `r = 10^(logL - logL*)`; `phi_star / 2` at the break (double) | plain, `_u`, `_propagate` | u, propagate |
| `double_power_law_per_mag(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | - | the form per magnitude (`0.4 (alpha+1) d` in the exponents) (double) | plain, `_u`, `_propagate` | u, propagate |
| `bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift)` | - | Mpc^-3 dex^-1; Hopkins et al. 2007; `bolometric_lf` (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift)` | - | Mpc^-3 dex^-1 (h70); Ueda et al. 2014 LDDE; `xray_lf` (double) | plain, `_with`, `_u`, `_propagate` | settings, u, propagate |
| `irac_agn_selected(flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4)` | class | `bool`: the wedge of Donley et al. 2012; `irac_wedge` (boolean) | plain, `_with` | settings |
| `profile_velocities(velocity_km_s, flux)` | km/s | `LineVelocities` (v05, v10, v50, v90, v95, w80, w90, offset, asymmetry) from samples; flux linear between samples; no continuum (noise with negative samples needs a model profile) (`LineVelocities`) | plain, `_u` (flux as `Measured`; velocities exact) | - |
| `gaussian_sum_velocities(components)` | km/s | the same from a sum of Gaussians (`flux`, `velocity_km_s`, `sigma_km_s`) (`LineVelocities`) | plain, `_u` | - |
| `double_power_law_mag_parameters(phi_star_per_dex, gamma_1, gamma_2)` | per mag | `MagParameters`: `0.4 phi_star`, `-(g1+1)`, `-(g2+1)` (`MagParameters`) | plain, `_u` | - |
| `one_over_va_density(accessible_volumes_mpc3, bin_width)` | Mpc^-3 | `Uncertain`: `sum(1/Va)/w` and `sqrt(sum (1/Va)^2)/w` (`Uncertain`) | only this form | - |
| `binned_density(count, nodes, accessible_volumes_mpc3)` | Mpc^-3 | `Uncertain`: `count / I` and `sqrt(count) / I`, `I` by the trapezoid rule (`Uncertain`) | only this form | - |
<!-- functions:end -->

## Left out

The batch methods of `Agn` call the C library once for whole arrays. Pass one input array per column and a caller-owned
output array of the same length. Shared parameters and enum arguments apply to every row. Settings overloads take
a final `Settings` argument; null uses the process defaults. Empty arrays succeed without reading other arguments.
Unequal lengths throw `IllegalArgumentException` before the call. Invalid rows receive NaN or `AgnClass.NONE`;
valid rows are still written. The call then throws `AgnException`, whose `failedIndex()` is the first failed row
(zero-based), or -1 for an error without a row index.

<!-- batch:start -->
| Call | Output array | Forms |
|---|---|---|
| `virial_log_mass_msun_batch(set_key, line_width_km_s, luminosity_erg_s, out_values)` | double[] | - |
| `single_epoch_log_mass_msun_batch(line, line_width_km_s, luminosity_erg_s, out_values)` | double[] | settings |
| `eddington_ratio_batch(luminosity_bol_erg_s, mass_msun, out_values)` | double[] | settings |
| `bolometric_luminosity_continuum_erg_s_batch(band, luminosity_erg_s, out_values)` | double[] | settings |
| `nii_class_batch(log_nii_ha, log_oiii_hb, out_values)` | AgnClass[] | settings |
| `sii_class_batch(log_sii_ha, log_oiii_hb, out_values)` | AgnClass[] | settings |
| `oi_class_batch(log_oi_ha, log_oiii_hb, out_values)` | AgnClass[] | settings |
| `double_power_law_per_dex_batch(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2, out_values)` | double[] | - |
| `double_power_law_per_mag_batch(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta, out_values)` | double[] | - |
| `bolometric_lf_per_dex_mpc3_batch(log_luminosity_bol_erg_s, redshift, out_values)` | double[] | settings |
<!-- batch:end -->

## Number forms of the C library

The forms `_f32`, `_ratio` and `_i64` are not in this package. Each line names one function with its reason.

- `eddington_ratio_with` reason: the forms of this language come with its own task
- `bolometric_luminosity_constant_erg_s_f32` reason: the forms of this language come with its own task
- `bolometric_luminosity_constant_erg_s_ratio` reason: the forms of this language come with its own task
- `bolometric_luminosity_constant_erg_s_i64` reason: the forms of this language come with its own task
- `bolometric_luminosity_power_law_erg_s_f32` reason: the forms of this language come with its own task
- `bolometric_luminosity_power_law_erg_s_ratio` reason: the forms of this language come with its own task
- `bolometric_luminosity_power_law_erg_s_i64` reason: the forms of this language come with its own task
- `xray_bolometric_correction_with_f32` reason: the forms of this language come with its own task
- `xray_bolometric_correction_with_ratio` reason: the forms of this language come with its own task
- `xray_bolometric_correction_with_i64` reason: the forms of this language come with its own task
- `bolometric_luminosity_xray_erg_s_with_f32` reason: the forms of this language come with its own task
- `bolometric_luminosity_xray_erg_s_with_ratio` reason: the forms of this language come with its own task
- `bolometric_luminosity_xray_erg_s_with_i64` reason: the forms of this language come with its own task
- `alpha_ox_f32` reason: the forms of this language come with its own task
- `alpha_ox_ratio` reason: the forms of this language come with its own task
- `alpha_ox_i64` reason: the forms of this language come with its own task
- `alpha_ox_with_f32` reason: the forms of this language come with its own task
- `alpha_ox_with_ratio` reason: the forms of this language come with its own task
- `alpha_ox_with_i64` reason: the forms of this language come with its own task
- `bolometric_luminosity_continuum_erg_s_f32` reason: the forms of this language come with its own task
- `bolometric_luminosity_continuum_erg_s_ratio` reason: the forms of this language come with its own task
- `bolometric_luminosity_continuum_erg_s_i64` reason: the forms of this language come with its own task
- `bolometric_luminosity_continuum_erg_s_with_f32` reason: the forms of this language come with its own task
- `bolometric_luminosity_continuum_erg_s_with_ratio` reason: the forms of this language come with its own task
- `bolometric_luminosity_continuum_erg_s_with_i64` reason: the forms of this language come with its own task
- `log_luminosity_2_kev_erg_s_hz_f32` reason: the forms of this language come with its own task
- `log_luminosity_2_kev_erg_s_hz_ratio` reason: the forms of this language come with its own task
- `log_luminosity_2_kev_erg_s_hz_i64` reason: the forms of this language come with its own task
- `log_luminosity_2_kev_erg_s_hz_with_f32` reason: the forms of this language come with its own task
- `log_luminosity_2_kev_erg_s_hz_with_ratio` reason: the forms of this language come with its own task
- `log_luminosity_2_kev_erg_s_hz_with_i64` reason: the forms of this language come with its own task
- `alpha_ox_expected_f32` reason: the forms of this language come with its own task
- `alpha_ox_expected_ratio` reason: the forms of this language come with its own task
- `alpha_ox_expected_i64` reason: the forms of this language come with its own task
- `alpha_ox_expected_with_f32` reason: the forms of this language come with its own task
- `alpha_ox_expected_with_ratio` reason: the forms of this language come with its own task
- `alpha_ox_expected_with_i64` reason: the forms of this language come with its own task
- `demarcation_log_ratio_f32` reason: the forms of this language come with its own task
- `demarcation_log_ratio_ratio` reason: the forms of this language come with its own task
- `demarcation_log_ratio_i64` reason: the forms of this language come with its own task
- `demarcation_excess_dex_f32` reason: the forms of this language come with its own task
- `demarcation_excess_dex_ratio` reason: the forms of this language come with its own task
- `demarcation_excess_dex_i64` reason: the forms of this language come with its own task
- `nii_class_f32` reason: the forms of this language come with its own task
- `nii_class_ratio` reason: the forms of this language come with its own task
- `nii_class_i64` reason: the forms of this language come with its own task
- `nii_class_with_f32` reason: the forms of this language come with its own task
- `nii_class_with_ratio` reason: the forms of this language come with its own task
- `nii_class_with_i64` reason: the forms of this language come with its own task
- `sii_class_f32` reason: the forms of this language come with its own task
- `sii_class_ratio` reason: the forms of this language come with its own task
- `sii_class_i64` reason: the forms of this language come with its own task
- `sii_class_with_f32` reason: the forms of this language come with its own task
- `sii_class_with_ratio` reason: the forms of this language come with its own task
- `sii_class_with_i64` reason: the forms of this language come with its own task
- `oi_class_f32` reason: the forms of this language come with its own task
- `oi_class_ratio` reason: the forms of this language come with its own task
- `oi_class_i64` reason: the forms of this language come with its own task
- `oi_class_with_f32` reason: the forms of this language come with its own task
- `oi_class_with_ratio` reason: the forms of this language come with its own task
- `oi_class_with_i64` reason: the forms of this language come with its own task
- `combined_class_f32` reason: the forms of this language come with its own task
- `combined_class_ratio` reason: the forms of this language come with its own task
- `combined_class_i64` reason: the forms of this language come with its own task
- `combined_class_with_f32` reason: the forms of this language come with its own task
- `combined_class_with_ratio` reason: the forms of this language come with its own task
- `combined_class_with_i64` reason: the forms of this language come with its own task
- `electron_density_cm3_f32` reason: the forms of this language come with its own task
- `electron_density_cm3_ratio` reason: the forms of this language come with its own task
- `electron_density_cm3_i64` reason: the forms of this language come with its own task
- `electron_density_cm3_with_f32` reason: the forms of this language come with its own task
- `electron_density_cm3_with_ratio` reason: the forms of this language come with its own task
- `electron_density_cm3_with_i64` reason: the forms of this language come with its own task
- `electron_temperature_oiii_k_f32` reason: the forms of this language come with its own task
- `electron_temperature_oiii_k_ratio` reason: the forms of this language come with its own task
- `electron_temperature_oiii_k_i64` reason: the forms of this language come with its own task
- `electron_temperature_oiii_k_with_f32` reason: the forms of this language come with its own task
- `electron_temperature_oiii_k_with_ratio` reason: the forms of this language come with its own task
- `electron_temperature_oiii_k_with_i64` reason: the forms of this language come with its own task
- `eddington_luminosity_erg_s_f32` reason: the forms of this language come with its own task
- `eddington_luminosity_erg_s_ratio` reason: the forms of this language come with its own task
- `eddington_luminosity_erg_s_i64` reason: the forms of this language come with its own task
- `eddington_luminosity_erg_s_with_f32` reason: the forms of this language come with its own task
- `eddington_luminosity_erg_s_with_ratio` reason: the forms of this language come with its own task
- `eddington_luminosity_erg_s_with_i64` reason: the forms of this language come with its own task
- `eddington_luminosity_opacity_erg_s_f32` reason: the forms of this language come with its own task
- `eddington_luminosity_opacity_erg_s_ratio` reason: the forms of this language come with its own task
- `eddington_luminosity_opacity_erg_s_i64` reason: the forms of this language come with its own task
- `eddington_luminosity_opacity_erg_s_with_f32` reason: the forms of this language come with its own task
- `eddington_luminosity_opacity_erg_s_with_ratio` reason: the forms of this language come with its own task
- `eddington_luminosity_opacity_erg_s_with_i64` reason: the forms of this language come with its own task
- `electron_scattering_opacity_cm2_g_f32` reason: the forms of this language come with its own task
- `electron_scattering_opacity_cm2_g_ratio` reason: the forms of this language come with its own task
- `electron_scattering_opacity_cm2_g_i64` reason: the forms of this language come with its own task
- `electron_scattering_opacity_cm2_g_with_f32` reason: the forms of this language come with its own task
- `electron_scattering_opacity_cm2_g_with_ratio` reason: the forms of this language come with its own task
- `electron_scattering_opacity_cm2_g_with_i64` reason: the forms of this language come with its own task
- `eddington_ratio_f32` reason: the forms of this language come with its own task
- `eddington_ratio_ratio` reason: the forms of this language come with its own task
- `eddington_ratio_i64` reason: the forms of this language come with its own task
- `eddington_ratio_with_f32` reason: the forms of this language come with its own task
- `eddington_ratio_with_ratio` reason: the forms of this language come with its own task
- `eddington_ratio_with_i64` reason: the forms of this language come with its own task
- `accretion_rate_msun_yr_f32` reason: the forms of this language come with its own task
- `accretion_rate_msun_yr_ratio` reason: the forms of this language come with its own task
- `accretion_rate_msun_yr_i64` reason: the forms of this language come with its own task
- `accretion_rate_msun_yr_with_f32` reason: the forms of this language come with its own task
- `accretion_rate_msun_yr_with_ratio` reason: the forms of this language come with its own task
- `accretion_rate_msun_yr_with_i64` reason: the forms of this language come with its own task
- `eddington_accretion_rate_msun_yr_f32` reason: the forms of this language come with its own task
- `eddington_accretion_rate_msun_yr_ratio` reason: the forms of this language come with its own task
- `eddington_accretion_rate_msun_yr_i64` reason: the forms of this language come with its own task
- `eddington_accretion_rate_msun_yr_with_f32` reason: the forms of this language come with its own task
- `eddington_accretion_rate_msun_yr_with_ratio` reason: the forms of this language come with its own task
- `eddington_accretion_rate_msun_yr_with_i64` reason: the forms of this language come with its own task
- `salpeter_time_yr_f32` reason: the forms of this language come with its own task
- `salpeter_time_yr_ratio` reason: the forms of this language come with its own task
- `salpeter_time_yr_i64` reason: the forms of this language come with its own task
- `salpeter_time_yr_with_f32` reason: the forms of this language come with its own task
- `salpeter_time_yr_with_ratio` reason: the forms of this language come with its own task
- `salpeter_time_yr_with_i64` reason: the forms of this language come with its own task
- `mass_after_growth_msun_f32` reason: the forms of this language come with its own task
- `mass_after_growth_msun_ratio` reason: the forms of this language come with its own task
- `mass_after_growth_msun_i64` reason: the forms of this language come with its own task
- `mass_after_growth_msun_with_f32` reason: the forms of this language come with its own task
- `mass_after_growth_msun_with_ratio` reason: the forms of this language come with its own task
- `mass_after_growth_msun_with_i64` reason: the forms of this language come with its own task
- `accretion_rate_thin_disc_msun_yr_f32` reason: the forms of this language come with its own task
- `accretion_rate_thin_disc_msun_yr_ratio` reason: the forms of this language come with its own task
- `accretion_rate_thin_disc_msun_yr_i64` reason: the forms of this language come with its own task
- `accretion_rate_thin_disc_msun_yr_with_f32` reason: the forms of this language come with its own task
- `accretion_rate_thin_disc_msun_yr_with_ratio` reason: the forms of this language come with its own task
- `accretion_rate_thin_disc_msun_yr_with_i64` reason: the forms of this language come with its own task
- `dimensionless_accretion_rate_thin_disc_f32` reason: the forms of this language come with its own task
- `dimensionless_accretion_rate_thin_disc_ratio` reason: the forms of this language come with its own task
- `dimensionless_accretion_rate_thin_disc_i64` reason: the forms of this language come with its own task
- `dimensionless_accretion_rate_thin_disc_with_f32` reason: the forms of this language come with its own task
- `dimensionless_accretion_rate_thin_disc_with_ratio` reason: the forms of this language come with its own task
- `dimensionless_accretion_rate_thin_disc_with_i64` reason: the forms of this language come with its own task
- `double_power_law_per_dex_f32` reason: the forms of this language come with its own task
- `double_power_law_per_dex_ratio` reason: the forms of this language come with its own task
- `double_power_law_per_dex_i64` reason: the forms of this language come with its own task
- `double_power_law_per_mag_f32` reason: the forms of this language come with its own task
- `double_power_law_per_mag_ratio` reason: the forms of this language come with its own task
- `double_power_law_per_mag_i64` reason: the forms of this language come with its own task
- `bolometric_lf_per_dex_mpc3_f32` reason: the forms of this language come with its own task
- `bolometric_lf_per_dex_mpc3_ratio` reason: the forms of this language come with its own task
- `bolometric_lf_per_dex_mpc3_i64` reason: the forms of this language come with its own task
- `bolometric_lf_per_dex_mpc3_with_f32` reason: the forms of this language come with its own task
- `bolometric_lf_per_dex_mpc3_with_ratio` reason: the forms of this language come with its own task
- `bolometric_lf_per_dex_mpc3_with_i64` reason: the forms of this language come with its own task
- `xray_lf_per_dex_mpc3_f32` reason: the forms of this language come with its own task
- `xray_lf_per_dex_mpc3_ratio` reason: the forms of this language come with its own task
- `xray_lf_per_dex_mpc3_i64` reason: the forms of this language come with its own task
- `xray_lf_per_dex_mpc3_with_f32` reason: the forms of this language come with its own task
- `xray_lf_per_dex_mpc3_with_ratio` reason: the forms of this language come with its own task
- `xray_lf_per_dex_mpc3_with_i64` reason: the forms of this language come with its own task
- `irac_agn_selected_f32` reason: the forms of this language come with its own task
- `irac_agn_selected_ratio` reason: the forms of this language come with its own task
- `irac_agn_selected_i64` reason: the forms of this language come with its own task
- `irac_agn_selected_with_f32` reason: the forms of this language come with its own task
- `irac_agn_selected_with_ratio` reason: the forms of this language come with its own task
- `irac_agn_selected_with_i64` reason: the forms of this language come with its own task
- `outflow_max_velocity_km_s_f32` reason: the forms of this language come with its own task
- `outflow_max_velocity_km_s_ratio` reason: the forms of this language come with its own task
- `outflow_max_velocity_km_s_i64` reason: the forms of this language come with its own task
- `outflow_max_velocity_km_s_with_f32` reason: the forms of this language come with its own task
- `outflow_max_velocity_km_s_with_ratio` reason: the forms of this language come with its own task
- `outflow_max_velocity_km_s_with_i64` reason: the forms of this language come with its own task
- `ionised_gas_mass_balmer_msun_f32` reason: the forms of this language come with its own task
- `ionised_gas_mass_balmer_msun_ratio` reason: the forms of this language come with its own task
- `ionised_gas_mass_balmer_msun_i64` reason: the forms of this language come with its own task
- `ionised_gas_mass_balmer_msun_with_f32` reason: the forms of this language come with its own task
- `ionised_gas_mass_balmer_msun_with_ratio` reason: the forms of this language come with its own task
- `ionised_gas_mass_balmer_msun_with_i64` reason: the forms of this language come with its own task
- `ionised_gas_mass_oiii_msun_f32` reason: the forms of this language come with its own task
- `ionised_gas_mass_oiii_msun_ratio` reason: the forms of this language come with its own task
- `ionised_gas_mass_oiii_msun_i64` reason: the forms of this language come with its own task
- `ionised_gas_mass_oiii_msun_with_f32` reason: the forms of this language come with its own task
- `ionised_gas_mass_oiii_msun_with_ratio` reason: the forms of this language come with its own task
- `ionised_gas_mass_oiii_msun_with_i64` reason: the forms of this language come with its own task
- `mass_outflow_rate_msun_yr_f32` reason: the forms of this language come with its own task
- `mass_outflow_rate_msun_yr_ratio` reason: the forms of this language come with its own task
- `mass_outflow_rate_msun_yr_i64` reason: the forms of this language come with its own task
- `mass_outflow_rate_msun_yr_with_f32` reason: the forms of this language come with its own task
- `mass_outflow_rate_msun_yr_with_ratio` reason: the forms of this language come with its own task
- `mass_outflow_rate_msun_yr_with_i64` reason: the forms of this language come with its own task
- `outflow_kinetic_power_erg_s_f32` reason: the forms of this language come with its own task
- `outflow_kinetic_power_erg_s_ratio` reason: the forms of this language come with its own task
- `outflow_kinetic_power_erg_s_i64` reason: the forms of this language come with its own task
- `outflow_kinetic_power_erg_s_with_f32` reason: the forms of this language come with its own task
- `outflow_kinetic_power_erg_s_with_ratio` reason: the forms of this language come with its own task
- `outflow_kinetic_power_erg_s_with_i64` reason: the forms of this language come with its own task
- `outflow_momentum_rate_dyn_f32` reason: the forms of this language come with its own task
- `outflow_momentum_rate_dyn_ratio` reason: the forms of this language come with its own task
- `outflow_momentum_rate_dyn_i64` reason: the forms of this language come with its own task
- `outflow_momentum_rate_dyn_with_f32` reason: the forms of this language come with its own task
- `outflow_momentum_rate_dyn_with_ratio` reason: the forms of this language come with its own task
- `outflow_momentum_rate_dyn_with_i64` reason: the forms of this language come with its own task
- `radio_luminosity_w_hz_f32` reason: the forms of this language come with its own task
- `radio_luminosity_w_hz_ratio` reason: the forms of this language come with its own task
- `radio_luminosity_w_hz_i64` reason: the forms of this language come with its own task
- `radio_luminosity_w_hz_with_f32` reason: the forms of this language come with its own task
- `radio_luminosity_w_hz_with_ratio` reason: the forms of this language come with its own task
- `radio_luminosity_w_hz_with_i64` reason: the forms of this language come with its own task
- `radio_loudness_f32` reason: the forms of this language come with its own task
- `radio_loudness_ratio` reason: the forms of this language come with its own task
- `radio_loudness_i64` reason: the forms of this language come with its own task
- `radio_loudness_with_f32` reason: the forms of this language come with its own task
- `radio_loudness_with_ratio` reason: the forms of this language come with its own task
- `radio_loudness_with_i64` reason: the forms of this language come with its own task
- `log_radio_core_luminosity_erg_s_f32` reason: the forms of this language come with its own task
- `log_radio_core_luminosity_erg_s_ratio` reason: the forms of this language come with its own task
- `log_radio_core_luminosity_erg_s_i64` reason: the forms of this language come with its own task
- `log_radio_core_luminosity_erg_s_with_f32` reason: the forms of this language come with its own task
- `log_radio_core_luminosity_erg_s_with_ratio` reason: the forms of this language come with its own task
- `log_radio_core_luminosity_erg_s_with_i64` reason: the forms of this language come with its own task
- `log_mass_msun_from_fundamental_plane_f32` reason: the forms of this language come with its own task
- `log_mass_msun_from_fundamental_plane_ratio` reason: the forms of this language come with its own task
- `log_mass_msun_from_fundamental_plane_i64` reason: the forms of this language come with its own task
- `log_mass_msun_from_fundamental_plane_with_f32` reason: the forms of this language come with its own task
- `log_mass_msun_from_fundamental_plane_with_ratio` reason: the forms of this language come with its own task
- `log_mass_msun_from_fundamental_plane_with_i64` reason: the forms of this language come with its own task
- `log_cavity_power_erg_s_f32` reason: the forms of this language come with its own task
- `log_cavity_power_erg_s_ratio` reason: the forms of this language come with its own task
- `log_cavity_power_erg_s_i64` reason: the forms of this language come with its own task
- `host_log_mass_msun_f32` reason: the forms of this language come with its own task
- `host_log_mass_msun_ratio` reason: the forms of this language come with its own task
- `host_log_mass_msun_i64` reason: the forms of this language come with its own task
- `log_mass_msun_from_velocity_dispersion_f32` reason: the forms of this language come with its own task
- `log_mass_msun_from_velocity_dispersion_ratio` reason: the forms of this language come with its own task
- `log_mass_msun_from_velocity_dispersion_i64` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_mass_f32` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_mass_ratio` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_mass_i64` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_luminosity_k_f32` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_luminosity_k_ratio` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_luminosity_k_i64` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_luminosity_v_f32` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_luminosity_v_ratio` reason: the forms of this language come with its own task
- `log_mass_msun_from_bulge_luminosity_v_i64` reason: the forms of this language come with its own task
- `log_mass_msun_from_stellar_mass_f32` reason: the forms of this language come with its own task
- `log_mass_msun_from_stellar_mass_ratio` reason: the forms of this language come with its own task
- `log_mass_msun_from_stellar_mass_i64` reason: the forms of this language come with its own task
- `sphere_of_influence_radius_pc_f32` reason: the forms of this language come with its own task
- `sphere_of_influence_radius_pc_ratio` reason: the forms of this language come with its own task
- `sphere_of_influence_radius_pc_i64` reason: the forms of this language come with its own task
- `sphere_of_influence_radius_pc_with_f32` reason: the forms of this language come with its own task
- `sphere_of_influence_radius_pc_with_ratio` reason: the forms of this language come with its own task
- `sphere_of_influence_radius_pc_with_i64` reason: the forms of this language come with its own task
- `sphere_of_influence_angle_arcsec_f32` reason: the forms of this language come with its own task
- `sphere_of_influence_angle_arcsec_ratio` reason: the forms of this language come with its own task
- `sphere_of_influence_angle_arcsec_i64` reason: the forms of this language come with its own task
- `sphere_of_influence_angle_arcsec_with_f32` reason: the forms of this language come with its own task
- `sphere_of_influence_angle_arcsec_with_ratio` reason: the forms of this language come with its own task
- `sphere_of_influence_angle_arcsec_with_i64` reason: the forms of this language come with its own task
- `rest_frame_lag_days_f32` reason: the forms of this language come with its own task
- `rest_frame_lag_days_ratio` reason: the forms of this language come with its own task
- `rest_frame_lag_days_i64` reason: the forms of this language come with its own task
- `virial_product_msun_f32` reason: the forms of this language come with its own task
- `virial_product_msun_ratio` reason: the forms of this language come with its own task
- `virial_product_msun_i64` reason: the forms of this language come with its own task
- `virial_product_msun_with_f32` reason: the forms of this language come with its own task
- `virial_product_msun_with_ratio` reason: the forms of this language come with its own task
- `virial_product_msun_with_i64` reason: the forms of this language come with its own task
- `reverberation_log_mass_msun_f32` reason: the forms of this language come with its own task
- `reverberation_log_mass_msun_ratio` reason: the forms of this language come with its own task
- `reverberation_log_mass_msun_i64` reason: the forms of this language come with its own task
- `reverberation_log_mass_msun_with_f32` reason: the forms of this language come with its own task
- `reverberation_log_mass_msun_with_ratio` reason: the forms of this language come with its own task
- `reverberation_log_mass_msun_with_i64` reason: the forms of this language come with its own task
- `virial_log_mass_msun_f32` reason: the forms of this language come with its own task
- `virial_log_mass_msun_ratio` reason: the forms of this language come with its own task
- `virial_log_mass_msun_i64` reason: the forms of this language come with its own task
- `single_epoch_log_mass_msun_f32` reason: the forms of this language come with its own task
- `single_epoch_log_mass_msun_ratio` reason: the forms of this language come with its own task
- `single_epoch_log_mass_msun_i64` reason: the forms of this language come with its own task
- `single_epoch_log_mass_msun_with_f32` reason: the forms of this language come with its own task
- `single_epoch_log_mass_msun_with_ratio` reason: the forms of this language come with its own task
- `single_epoch_log_mass_msun_with_i64` reason: the forms of this language come with its own task
- `radius_luminosity_log_radius_light_days_f32` reason: the forms of this language come with its own task
- `radius_luminosity_log_radius_light_days_ratio` reason: the forms of this language come with its own task
- `radius_luminosity_log_radius_light_days_i64` reason: the forms of this language come with its own task
- `hbeta_log_radius_light_days_f32` reason: the forms of this language come with its own task
- `hbeta_log_radius_light_days_ratio` reason: the forms of this language come with its own task
- `hbeta_log_radius_light_days_i64` reason: the forms of this language come with its own task
- `hbeta_log_radius_light_days_with_f32` reason: the forms of this language come with its own task
- `hbeta_log_radius_light_days_with_ratio` reason: the forms of this language come with its own task
- `hbeta_log_radius_light_days_with_i64` reason: the forms of this language come with its own task
- `power_law_band_ratio_f32` reason: the forms of this language come with its own task
- `power_law_band_ratio_ratio` reason: the forms of this language come with its own task
- `power_law_band_ratio_i64` reason: the forms of this language come with its own task
- `xray_luminosity_erg_s_f32` reason: the forms of this language come with its own task
- `xray_luminosity_erg_s_ratio` reason: the forms of this language come with its own task
- `xray_luminosity_erg_s_i64` reason: the forms of this language come with its own task
- `xray_luminosity_erg_s_with_f32` reason: the forms of this language come with its own task
- `xray_luminosity_erg_s_with_ratio` reason: the forms of this language come with its own task
- `xray_luminosity_erg_s_with_i64` reason: the forms of this language come with its own task
- `log_luminosity_2_10_kev_from_mir_erg_s_f32` reason: the forms of this language come with its own task
- `log_luminosity_2_10_kev_from_mir_erg_s_ratio` reason: the forms of this language come with its own task
- `log_luminosity_2_10_kev_from_mir_erg_s_i64` reason: the forms of this language come with its own task
- `log_luminosity_2_10_kev_from_mir_erg_s_with_f32` reason: the forms of this language come with its own task
- `log_luminosity_2_10_kev_from_mir_erg_s_with_ratio` reason: the forms of this language come with its own task
- `log_luminosity_2_10_kev_from_mir_erg_s_with_i64` reason: the forms of this language come with its own task

## Release notes

- 0.1.0: first version. All functions of the C library, the forms with uncertainty, the settings, and the errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
