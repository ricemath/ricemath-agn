<!-- user-page -->
# ricemath-agn for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

The Kotlin package `com.ricemath.agn.kotlin` gives the formulas of the ricemath-agn library for active galactic
nuclei (black hole mass, Eddington ratio, bolometric luminosity, line diagnostics, luminosity functions and more).
It is a thin layer over the Java package `com.ricemath.agn`. It has named and default arguments. It does no
calculation: each function calls the Java class, and the Java class calls the C library of ricemath-agn.
Each function has a form that takes numbers with a standard deviation and gives a result with a standard deviation.

The package is for the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

You need Java 22 or later, the Kotlin compiler `kotlinc`, and the C library `libricemath_agn_capi` built from this
source folder. The package is not on a package index: build it from the source folder.

1. Build the C library: `cargo build --release -p ricemath-agn-capi`. The library is `target/release/libricemath_agn_capi.so`
   (`.dylib` on macOS, `ricemath_agn_capi.dll` on Windows).
2. Compile the Java classes: `javac --release 22 -d build/java java/src/com/ricemath/agn/*.java java/generated/com/ricemath/agn/*.java`
3. Compile the Kotlin layer:
   `kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin/com/ricemath/agn/kotlin/*.kt`
4. Compile your program with `-cp build/java:build/kotlin`. Run it with `java --enable-native-access=ALL-UNNAMED`
   and give the path of the C library with `-Dricemath.agn.library=PATH`. Put `kotlin-stdlib.jar` on the class path.

## A first call

Each function is a top-level function of the package. The names are the names of the C library, and the
arguments have the units in their names. You can give the arguments by name.

```kotlin
import com.ricemath.agn.kotlin.eddington_ratio

fun main() {
    val ratio = eddington_ratio(mass_msun = 1.0e8, luminosity_bol_erg_s = 1.0e45)
    println("Eddington ratio: $ratio")
}
```

```output
Eddington ratio: 0.0795503694336722
```

## The same call with an uncertainty

A function with an uncertainty form has `_u`. Each number is a `Measured` (value and standard deviation; a
standard deviation of 0 means an exact number). The result is an `Uncertain` with the fields `value`, `stdDev`
and `warning`. The warning is null, or a `Caution` with the kind `NEAR_LIMIT` or `OUTSIDE_CALIBRATION`. Read the
standard deviation together with the warning: a warning means that the result is near or outside the range of the
calibration, and the standard deviation is then not a full measure of the error. The `_propagate` form takes a
correlation matrix with one row for each number. The `_budget` form gives a `Budget`: the parts of the
uncertainty from the inputs, from the settings and from the scatter of the relation, and the total.

```kotlin
import com.ricemath.agn.Measured
import com.ricemath.agn.kotlin.eddington_ratio_propagate
import com.ricemath.agn.kotlin.eddington_ratio_u

fun main() {
    val l = Measured(1.0e45, 1.0e44)
    val m = Measured(1.0e8, 1.0e7)
    val u = eddington_ratio_u(luminosity_bol_erg_s = l, mass_msun = m)
    println("value: ${u.value}")
    println("standard deviation: ${u.stdDev}")
    println("warning: ${u.warning}")
    val correlation = arrayOf(doubleArrayOf(1.0, 0.5), doubleArrayOf(0.5, 1.0))
    val c = eddington_ratio_propagate(l, m, correlation)
    println("with correlation 0.5: ${c.stdDev}")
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

```kotlin
import com.ricemath.agn.AgnException
import com.ricemath.agn.kotlin.eddington_ratio

fun main() {
    try {
        eddington_ratio(luminosity_bol_erg_s = -1.0, mass_msun = 1.0e8)
    } catch (e: AgnException) {
        println("kind: ${e.kind()}")
        println("argument: ${e.argument()}")
        println("message: ${e.message}")
    }
}
```

```output
kind: OutOfRange
argument: luminosity_bol_erg_s
message: OutOfRange (luminosity_bol_erg_s)
```

## Settings

A function that uses a constant of a paper has the argument `settings`. Its default is `Settings.defaults()`. Use
the Java class `com.ricemath.agn.Settings` to read, change and write settings: `set(key, value, stdDev)`,
`Settings.fromFile(path)`, `Settings.fromEnv()`, `yaml()` and `describe()`. See the page of Java.

## Arrays and records

The functions `profile_velocities`, `gaussian_sum_velocities`, `double_power_law_mag_parameters`,
`one_over_va_density` and `binned_density` take arrays or give a record (`AgnArrays.LineVelocities`,
`AgnArrays.MagParameters`).

## Functions and units

The table has one line for each function of the C library. The arguments have the units in their names. The
column Forms lists the other forms: `settings` (the argument `settings`), `u` (numbers with a standard deviation;
the result is an `Uncertain`), `propagate` (correlation matrix), `budget`. The `float` form of a function is the
same call: the C library works in `double`, and a Kotlin `Float` is widened by you. A line that starts with
"not in this package" gives the reason; the `batch` calls fill arrays in one call, so call the plain function in
a loop. The table is written by `tools/gen_kotlin.py`.

<!-- functions:start -->
| Call | Unit of the result | Result | Forms |
|---|---|---|---|
| `eddington_luminosity_erg_s(mass_msun)` | erg/s | `4 pi G M m_p c mu_e / sigma_T` (Double) | settings, u, propagate |
| `eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g)` | erg/s | `4 pi G M c / kappa` (Double) | settings, u, propagate |
| `electron_scattering_opacity_cm2_g(hydrogen_mass_fraction)` | cm^2/g | `sigma_T (1 + X) / (2 m_u)` (Double) | settings, u, propagate |
| `eddington_ratio(luminosity_bol_erg_s, mass_msun)` | 1 | L divided by the Eddington luminosity (Double) | settings, u, propagate |
| `accretion_rate_msun_yr(luminosity_bol_erg_s)` | Msun/yr | `L / (eta c^2)`; the hole grows by `(1 - eta)` times this (Double) | settings, u, propagate |
| `eddington_accretion_rate_msun_yr(mass_msun)` | Msun/yr | Eddington luminosity `/ (k c^2)` (Double) | settings, u, propagate |
| `salpeter_time_yr(eddington_ratio)` | yr | e-folding time of the mass (Double) | settings, u, propagate |
| `mass_after_growth_msun(mass_msun, eddington_ratio, time_yr)` | Msun | `M exp(t / t_Salpeter)` (Double) | settings, u, propagate |
| `accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination)` | Msun/yr | The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination (Double) | settings, u, propagate, budget |
| `dimensionless_accretion_rate_thin_disc(luminosity_5100_erg_s, mass_msun, cos_inclination)` | - | The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s (Double) | settings, u, propagate, budget |
| `rest_frame_lag_days(lag_observed_days, redshift)` | - | observed lag / (1 + z), days (Double) | u, propagate |
| `virial_product_msun(lag_days, line_width_km_s)` | - | `c tau W^2 / (G Msun)`, solar masses (Double) | settings, u, propagate |
| `reverberation_log_mass_msun(width_kind, lag_days, line_width_km_s)` | - | log10 of the virial product plus the virial factor setting for the width kind (Double) | settings, u, propagate |
| `single_epoch_log_mass_msun(line, line_width_km_s, luminosity_erg_s)` | - | the same with the default set of the line (Double) | settings, u, propagate, budget |
| `hbeta_log_radius_light_days(luminosity_5100_erg_s)` | - | the same with `Settings::radius_luminosity_hbeta` (Double) | settings, u, propagate, budget |
| `xray_bolometric_correction(luminosity_bol_erg_s)` | - | `K(L) = a (1 + (log10(L / L_sun) / b)^c)` (no unit) (Double) | settings, u, propagate, budget |
| `bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s)` | - | `K(L) L` (erg/s) (Double) | settings, u, propagate, budget |
| `alpha_ox(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz)` | - | `log10(L_2keV / L_2500) / log10(nu_2keV / nu_2500)` (Double) | settings, u, propagate |
| `bolometric_luminosity_continuum_erg_s(band, luminosity_erg_s)` | - | `factor(band) * L` (erg/s); `band` is `ContinuumBand` (Double) | settings, u, propagate |
| `log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz)` | - | `y = ry + intercept + slope (x - rx)` of the field `lx_luv` (log10 of erg/s/Hz) (Double) | settings, u, propagate, budget |
| `alpha_ox_expected(log_luminosity_2500_erg_s_hz)` | - | the same form with the field `alpha_ox_luv` (the sign of `alpha_ox`) (Double) | settings, u, propagate |
| `power_law_band_ratio(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev)` | - | energy flux in band "to" over band "from" for `N(E) ~ E^-G`, no absorption; smooth at `G = 2` (Double) | u, propagate |
| `xray_luminosity_erg_s(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index)` | - | `4 pi D^2 F (1+z)^(G-2)` (Double) | settings, u, propagate |
| `log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s)` | - | field `xray_mir` (`asmus15_x_from_mir`); log10 of nuclear `nu L_nu` at 12 um in, log10 of intrinsic 2-10 keV luminosity out (Double) | settings, u, propagate |
| `radio_luminosity_w_hz(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index)` | - | `4 pi D^2 S (1+z)^-(1+alpha)` for `S_nu ~ nu^alpha` (Double) | settings, u, propagate |
| `radio_loudness(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy)` | - | `R = f(6 cm) / f(2500 A)` of rest-frame flux densities, `S_R (nu_R / ((1+z) nu))^alpha / S_2500`, `nu_R = radio_loudness_frequency_ghz` (Double) | settings, u, propagate |
| `log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s, log_mass_msun)` | - | field `fundamental_plane_radio` (`merloni03_fundamental_plane`); log10 `nu L_nu` of the core at 5 GHz (Double) | settings, u, propagate, budget |
| `log_mass_msun_from_fundamental_plane(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s)` | - | field `fundamental_plane_mass` (`gultekin19_mass_predictor`); a fit with the mass as the dependent variable, not the inverse of the line above (Double) | settings, u, propagate, budget |
| `virial_log_mass_msun(setKey, line_width_km_s, luminosity_erg_s)` | - | log10 mass from the set of the caller (Double) | u, propagate, budget |
| `radius_luminosity_log_radius_light_days(setKey, luminosity_erg_s)` | - | log10 radius in light-days from the set of the caller (Double) | u, propagate, budget |
| `bolometric_luminosity_constant_erg_s(setKey, luminosity_erg_s)` | - | `factor * L` (erg/s) (Double) | u, propagate, budget |
| `bolometric_luminosity_power_law_erg_s(setKey, luminosity_erg_s)` | - | `coefficient (L / reference)^exponent L` (erg/s) (Double) | u, propagate |
| `log_cavity_power_erg_s(setKey, log_radio_luminosity_erg_s)` | - | mechanical power from a `LogLinearRelation`; reads no setting (no `_with`; the other forms take the set first) (Double) | u, propagate, budget |
| `log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s)` | - | the same with `Settings::scaling_velocity_dispersion` (default `kh13_msigma`) (Double) | - |
| `log_mass_msun_from_bulge_mass(bulge_mass_msun)` | - | the same with `Settings::scaling_bulge_mass` (default `kh13_mbulge`) (Double) | - |
| `log_mass_msun_from_bulge_luminosity_k(bulge_luminosity_k_lsun)` | - | the same with `Settings::scaling_bulge_luminosity_k` (default `kh13_mlk`) (Double) | - |
| `log_mass_msun_from_bulge_luminosity_v(bulge_luminosity_v_lsun)` | - | the same with `Settings::scaling_bulge_luminosity_v` (default `mm13_ml_early`) (Double) | - |
| `log_mass_msun_from_stellar_mass(stellar_mass_msun)` | - | the same with `Settings::scaling_stellar_mass` (default `rv15_mbh_mstar_agn`) (Double) | - |
| `sphere_of_influence_radius_pc(mass_msun, velocity_dispersion_km_s)` | - | `G M / sigma^2` in parsec (the constants of the settings) (Double) | settings, u, propagate |
| `sphere_of_influence_angle_arcsec(mass_msun, velocity_dispersion_km_s, distance_mpc)` | - | the radius over the distance, times 648000 / pi, arcsecond (Double) | settings, u, propagate |
| `host_log_mass_msun(setKey, host_property)` | - | log10 mass from the set of the caller (`_u`, `_propagate`, `_budget`; no `_with`) (Double) | u, propagate, budget |
| `demarcation_log_ratio(setKey, log_x)` | - | y of the curve (dex); error at or on the right of the pole (Double) | u, propagate |
| `demarcation_excess_dex(setKey, log_x, log_y)` | - | `log_y` minus the curve (dex); vertical distance, not the shortest one (Double) | u, propagate |
| `nii_class(log_nii_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [N II] diagram (AgnClass) | settings |
| `sii_class(log_sii_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [S II] diagram (AgnClass) | settings |
| `oi_class(log_oi_ha, log_oiii_hb)` | class | The class ('RM_AGN_CLASS_*') in the [O I] diagram (AgnClass) | settings |
| `combined_class(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb)` | class | `EmissionLineClass` (also `Ambiguous`) (AgnClass) | settings |
| `electron_density_cm3(doublet, ratio)` | - | cm^-3; linear ratio 6716/6731 or 3729/3726 (Double) | settings, u, propagate |
| `electron_temperature_oiii_k(ratio)` | - | K; linear ratio (4959+5007)/4363 (Double) | settings, u, propagate |
| `outflow_max_velocity_km_s(velocity_shift_km_s, sigma_km_s)` | km/s | km/s; `\ (Double) | settings, u, propagate |
| `ionised_gas_mass_balmer_msun(line, luminosity_erg_s, density_cm3)` | Msun | Msun; `Hbeta` or `Halpha` (`Oiii5007` is an error: use the next function) (Double) | settings, u, propagate |
| `ionised_gas_mass_oiii_msun(luminosity_erg_s, density_cm3, log_oxygen_to_solar)` | Msun | Msun; `log_oxygen_to_solar` is log10 of the oxygen abundance in solar units (0: solar) (Double) | settings, u, propagate |
| `mass_outflow_rate_msun_yr(mass_msun, velocity_km_s, radius_kpc)` | Msun/yr | Msun/yr; `B M v / R` (Double) | settings, u, propagate |
| `outflow_kinetic_power_erg_s(mass_rate_msun_yr, velocity_km_s, sigma_km_s)` | erg/s | erg/s; `(Mdot / 2)(v^2 + 3 sigma^2)`, sigma along one axis (Double) | settings, u, propagate |
| `outflow_momentum_rate_dyn(mass_rate_msun_yr, velocity_km_s)` | dyn | dyn; divide by `L / c` (L in erg/s, c in cm/s) to compare with the radiation momentum (Double) | settings, u, propagate |
| `double_power_law_per_dex(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | - | `phi_star / (r^g1 + r^g2)`, `r = 10^(logL - logL*)`; `phi_star / 2` at the break (Double) | u, propagate |
| `double_power_law_per_mag(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | - | the form per magnitude (`0.4 (alpha+1) d` in the exponents) (Double) | u, propagate |
| `bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift)` | - | Mpc^-3 dex^-1; Hopkins et al. 2007; `bolometric_lf` (Double) | settings, u, propagate |
| `xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift)` | - | Mpc^-3 dex^-1 (h70); Ueda et al. 2014 LDDE; `xray_lf` (Double) | settings, u, propagate |
| `irac_agn_selected(flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4)` | - | `bool`: the wedge of Donley et al. 2012; `irac_wedge` (Boolean) | settings |
| `profile_velocities(velocityKmS, flux)` | - | `LineVelocities` (v05, v10, v50, v90, v95, w80, w90, offset, asymmetry) from samples; flux linear between samples; no continuum (noise with negative samples needs a model profile) (LineVelocities) | - |
| `gaussian_sum_velocities(components)` | - | the same from a sum of Gaussians (`flux`, `velocity_km_s`, `sigma_km_s`) (LineVelocities) | - |
| `double_power_law_mag_parameters(phiStarPerDex, gamma1, gamma2)` | - | `MagParameters`: `0.4 phi_star`, `-(g1+1)`, `-(g2+1)` (MagParameters) | - |
| `one_over_va_density(accessibleVolumesMpc3, binWidth)` | - | `Uncertain`: `sum(1/Va)/w` and `sqrt(sum (1/Va)^2)/w` (Uncertain) | - |
| `binned_density(count, nodes, accessibleVolumesMpc3)` | - | `Uncertain`: `count / I` and `sqrt(count) / I`, `I` by the trapezoid rule (Uncertain) | - |
| `virial_log_mass_msun_batch` | - | not in this package: the batch form fills arrays in one call; call `virial_log_mass_msun` in a loop, the numbers are the same | - |
| `single_epoch_log_mass_msun_batch` | - | not in this package: the batch form fills arrays in one call; call `single_epoch_log_mass_msun` in a loop, the numbers are the same | - |
| `eddington_ratio_batch` | - | not in this package: the batch form fills arrays in one call; call `eddington_ratio` in a loop, the numbers are the same | - |
| `bolometric_luminosity_continuum_erg_s_batch` | - | not in this package: the batch form fills arrays in one call; call `bolometric_luminosity_continuum_erg_s` in a loop, the numbers are the same | - |
| `nii_class_batch` | - | not in this package: the batch form fills arrays in one call; call `nii_class` in a loop, the numbers are the same | - |
| `sii_class_batch` | - | not in this package: the batch form fills arrays in one call; call `sii_class` in a loop, the numbers are the same | - |
| `oi_class_batch` | - | not in this package: the batch form fills arrays in one call; call `oi_class` in a loop, the numbers are the same | - |
| `double_power_law_per_dex_batch` | - | not in this package: the batch form fills arrays in one call; call `double_power_law_per_dex` in a loop, the numbers are the same | - |
| `double_power_law_per_mag_batch` | - | not in this package: the batch form fills arrays in one call; call `double_power_law_per_mag` in a loop, the numbers are the same | - |
| `bolometric_lf_per_dex_mpc3_batch` | - | not in this package: the batch form fills arrays in one call; call `bolometric_lf_per_dex_mpc3` in a loop, the numbers are the same | - |
| `bolometric_luminosity_constant_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_constant_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_constant_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_power_law_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_power_law_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_power_law_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `xray_bolometric_correction_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `xray_bolometric_correction_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `xray_bolometric_correction_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_xray_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_xray_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_xray_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_f32` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_i64` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_continuum_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_continuum_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_continuum_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_continuum_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_continuum_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_luminosity_continuum_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_kev_erg_s_hz_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_kev_erg_s_hz_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_kev_erg_s_hz_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_kev_erg_s_hz_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_kev_erg_s_hz_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_kev_erg_s_hz_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_expected_f32` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_expected_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_expected_i64` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_expected_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_expected_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `alpha_ox_expected_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `demarcation_log_ratio_f32` | - | not in this package: the forms of this language come with its own task | - |
| `demarcation_log_ratio_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `demarcation_log_ratio_i64` | - | not in this package: the forms of this language come with its own task | - |
| `demarcation_excess_dex_f32` | - | not in this package: the forms of this language come with its own task | - |
| `demarcation_excess_dex_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `demarcation_excess_dex_i64` | - | not in this package: the forms of this language come with its own task | - |
| `nii_class_f32` | - | not in this package: the forms of this language come with its own task | - |
| `nii_class_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `nii_class_i64` | - | not in this package: the forms of this language come with its own task | - |
| `nii_class_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `nii_class_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `nii_class_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `sii_class_f32` | - | not in this package: the forms of this language come with its own task | - |
| `sii_class_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `sii_class_i64` | - | not in this package: the forms of this language come with its own task | - |
| `sii_class_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `sii_class_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `sii_class_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `oi_class_f32` | - | not in this package: the forms of this language come with its own task | - |
| `oi_class_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `oi_class_i64` | - | not in this package: the forms of this language come with its own task | - |
| `oi_class_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `oi_class_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `oi_class_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `combined_class_f32` | - | not in this package: the forms of this language come with its own task | - |
| `combined_class_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `combined_class_i64` | - | not in this package: the forms of this language come with its own task | - |
| `combined_class_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `combined_class_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `combined_class_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `electron_density_cm3_f32` | - | not in this package: the forms of this language come with its own task | - |
| `electron_density_cm3_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `electron_density_cm3_i64` | - | not in this package: the forms of this language come with its own task | - |
| `electron_density_cm3_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `electron_density_cm3_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `electron_density_cm3_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `electron_temperature_oiii_k_f32` | - | not in this package: the forms of this language come with its own task | - |
| `electron_temperature_oiii_k_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `electron_temperature_oiii_k_i64` | - | not in this package: the forms of this language come with its own task | - |
| `electron_temperature_oiii_k_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `electron_temperature_oiii_k_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `electron_temperature_oiii_k_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_opacity_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_opacity_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_opacity_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_opacity_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_opacity_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_luminosity_opacity_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `electron_scattering_opacity_cm2_g_f32` | - | not in this package: the forms of this language come with its own task | - |
| `electron_scattering_opacity_cm2_g_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `electron_scattering_opacity_cm2_g_i64` | - | not in this package: the forms of this language come with its own task | - |
| `electron_scattering_opacity_cm2_g_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `electron_scattering_opacity_cm2_g_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `electron_scattering_opacity_cm2_g_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_ratio_f32` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_ratio_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_ratio_i64` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_ratio_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_ratio_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_ratio_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_msun_yr_f32` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_msun_yr_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_msun_yr_i64` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_msun_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_msun_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_msun_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_accretion_rate_msun_yr_f32` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_accretion_rate_msun_yr_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_accretion_rate_msun_yr_i64` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_accretion_rate_msun_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_accretion_rate_msun_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `eddington_accretion_rate_msun_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `salpeter_time_yr_f32` | - | not in this package: the forms of this language come with its own task | - |
| `salpeter_time_yr_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `salpeter_time_yr_i64` | - | not in this package: the forms of this language come with its own task | - |
| `salpeter_time_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `salpeter_time_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `salpeter_time_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `mass_after_growth_msun_f32` | - | not in this package: the forms of this language come with its own task | - |
| `mass_after_growth_msun_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `mass_after_growth_msun_i64` | - | not in this package: the forms of this language come with its own task | - |
| `mass_after_growth_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `mass_after_growth_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `mass_after_growth_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_thin_disc_msun_yr_f32` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_thin_disc_msun_yr_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_thin_disc_msun_yr_i64` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_thin_disc_msun_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_thin_disc_msun_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `accretion_rate_thin_disc_msun_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `dimensionless_accretion_rate_thin_disc_f32` | - | not in this package: the forms of this language come with its own task | - |
| `dimensionless_accretion_rate_thin_disc_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `dimensionless_accretion_rate_thin_disc_i64` | - | not in this package: the forms of this language come with its own task | - |
| `dimensionless_accretion_rate_thin_disc_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `dimensionless_accretion_rate_thin_disc_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `dimensionless_accretion_rate_thin_disc_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `double_power_law_per_dex_f32` | - | not in this package: the forms of this language come with its own task | - |
| `double_power_law_per_dex_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `double_power_law_per_dex_i64` | - | not in this package: the forms of this language come with its own task | - |
| `double_power_law_per_mag_f32` | - | not in this package: the forms of this language come with its own task | - |
| `double_power_law_per_mag_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `double_power_law_per_mag_i64` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_lf_per_dex_mpc3_f32` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_lf_per_dex_mpc3_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_lf_per_dex_mpc3_i64` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_lf_per_dex_mpc3_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_lf_per_dex_mpc3_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `bolometric_lf_per_dex_mpc3_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `xray_lf_per_dex_mpc3_f32` | - | not in this package: the forms of this language come with its own task | - |
| `xray_lf_per_dex_mpc3_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `xray_lf_per_dex_mpc3_i64` | - | not in this package: the forms of this language come with its own task | - |
| `xray_lf_per_dex_mpc3_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `xray_lf_per_dex_mpc3_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `xray_lf_per_dex_mpc3_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `irac_agn_selected_f32` | - | not in this package: the forms of this language come with its own task | - |
| `irac_agn_selected_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `irac_agn_selected_i64` | - | not in this package: the forms of this language come with its own task | - |
| `irac_agn_selected_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `irac_agn_selected_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `irac_agn_selected_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_max_velocity_km_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_max_velocity_km_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_max_velocity_km_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_max_velocity_km_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_max_velocity_km_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_max_velocity_km_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_balmer_msun_f32` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_balmer_msun_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_balmer_msun_i64` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_balmer_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_balmer_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_balmer_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_oiii_msun_f32` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_oiii_msun_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_oiii_msun_i64` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_oiii_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_oiii_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `ionised_gas_mass_oiii_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `mass_outflow_rate_msun_yr_f32` | - | not in this package: the forms of this language come with its own task | - |
| `mass_outflow_rate_msun_yr_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `mass_outflow_rate_msun_yr_i64` | - | not in this package: the forms of this language come with its own task | - |
| `mass_outflow_rate_msun_yr_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `mass_outflow_rate_msun_yr_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `mass_outflow_rate_msun_yr_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_kinetic_power_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_kinetic_power_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_kinetic_power_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_kinetic_power_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_kinetic_power_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_kinetic_power_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_momentum_rate_dyn_f32` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_momentum_rate_dyn_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_momentum_rate_dyn_i64` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_momentum_rate_dyn_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_momentum_rate_dyn_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `outflow_momentum_rate_dyn_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `radio_luminosity_w_hz_f32` | - | not in this package: the forms of this language come with its own task | - |
| `radio_luminosity_w_hz_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `radio_luminosity_w_hz_i64` | - | not in this package: the forms of this language come with its own task | - |
| `radio_luminosity_w_hz_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `radio_luminosity_w_hz_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `radio_luminosity_w_hz_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `radio_loudness_f32` | - | not in this package: the forms of this language come with its own task | - |
| `radio_loudness_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `radio_loudness_i64` | - | not in this package: the forms of this language come with its own task | - |
| `radio_loudness_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `radio_loudness_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `radio_loudness_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_radio_core_luminosity_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_radio_core_luminosity_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_radio_core_luminosity_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_radio_core_luminosity_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_radio_core_luminosity_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_radio_core_luminosity_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_fundamental_plane_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_fundamental_plane_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_fundamental_plane_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_fundamental_plane_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_fundamental_plane_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_fundamental_plane_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_cavity_power_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_cavity_power_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_cavity_power_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `host_log_mass_msun_f32` | - | not in this package: the forms of this language come with its own task | - |
| `host_log_mass_msun_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `host_log_mass_msun_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_velocity_dispersion_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_velocity_dispersion_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_velocity_dispersion_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_mass_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_mass_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_mass_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_luminosity_k_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_luminosity_k_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_luminosity_k_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_luminosity_v_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_luminosity_v_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_bulge_luminosity_v_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_stellar_mass_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_stellar_mass_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_mass_msun_from_stellar_mass_i64` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_radius_pc_f32` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_radius_pc_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_radius_pc_i64` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_radius_pc_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_radius_pc_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_radius_pc_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_angle_arcsec_f32` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_angle_arcsec_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_angle_arcsec_i64` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_angle_arcsec_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_angle_arcsec_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `sphere_of_influence_angle_arcsec_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `rest_frame_lag_days_f32` | - | not in this package: the forms of this language come with its own task | - |
| `rest_frame_lag_days_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `rest_frame_lag_days_i64` | - | not in this package: the forms of this language come with its own task | - |
| `virial_product_msun_f32` | - | not in this package: the forms of this language come with its own task | - |
| `virial_product_msun_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `virial_product_msun_i64` | - | not in this package: the forms of this language come with its own task | - |
| `virial_product_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `virial_product_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `virial_product_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `reverberation_log_mass_msun_f32` | - | not in this package: the forms of this language come with its own task | - |
| `reverberation_log_mass_msun_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `reverberation_log_mass_msun_i64` | - | not in this package: the forms of this language come with its own task | - |
| `reverberation_log_mass_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `reverberation_log_mass_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `reverberation_log_mass_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `virial_log_mass_msun_f32` | - | not in this package: the forms of this language come with its own task | - |
| `virial_log_mass_msun_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `virial_log_mass_msun_i64` | - | not in this package: the forms of this language come with its own task | - |
| `single_epoch_log_mass_msun_f32` | - | not in this package: the forms of this language come with its own task | - |
| `single_epoch_log_mass_msun_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `single_epoch_log_mass_msun_i64` | - | not in this package: the forms of this language come with its own task | - |
| `single_epoch_log_mass_msun_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `single_epoch_log_mass_msun_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `single_epoch_log_mass_msun_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `radius_luminosity_log_radius_light_days_f32` | - | not in this package: the forms of this language come with its own task | - |
| `radius_luminosity_log_radius_light_days_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `radius_luminosity_log_radius_light_days_i64` | - | not in this package: the forms of this language come with its own task | - |
| `hbeta_log_radius_light_days_f32` | - | not in this package: the forms of this language come with its own task | - |
| `hbeta_log_radius_light_days_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `hbeta_log_radius_light_days_i64` | - | not in this package: the forms of this language come with its own task | - |
| `hbeta_log_radius_light_days_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `hbeta_log_radius_light_days_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `hbeta_log_radius_light_days_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `power_law_band_ratio_f32` | - | not in this package: the forms of this language come with its own task | - |
| `power_law_band_ratio_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `power_law_band_ratio_i64` | - | not in this package: the forms of this language come with its own task | - |
| `xray_luminosity_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `xray_luminosity_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `xray_luminosity_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `xray_luminosity_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `xray_luminosity_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `xray_luminosity_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_i64` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_f32` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_ratio` | - | not in this package: the forms of this language come with its own task | - |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_i64` | - | not in this package: the forms of this language come with its own task | - |
| `settings_size` | - | use the Java class `Settings`, see the Java page | - |
| `settings_align` | - | use the Java class `Settings`, see the Java page | - |
| `settings_default` | - | use the Java class `Settings`, see the Java page | - |
| `settings_get` | - | use the Java class `Settings`, see the Java page | - |
| `settings_set` | - | use the Java class `Settings`, see the Java page | - |
| `settings_set_fraction` | - | use the Java class `Settings`, see the Java page | - |
| `settings_set_named` | - | use the Java class `Settings`, see the Java page | - |
| `settings_apply_yaml` | - | use the Java class `Settings`, see the Java page | - |
| `settings_apply_env_text` | - | use the Java class `Settings`, see the Java page | - |
| `settings_apply_env_var` | - | use the Java class `Settings`, see the Java page | - |
| `settings_yaml` | - | use the Java class `Settings`, see the Java page | - |
| `settings_fingerprint` | - | use the Java class `Settings`, see the Java page | - |
| `settings_validate` | - | use the Java class `Settings`, see the Java page | - |
| `settings_info_count` | - | use the Java class `Settings`, see the Java page | - |
| `settings_info` | - | use the Java class `Settings`, see the Java page | - |
<!-- functions:end -->

## Release notes

- 0.1.0: first version. The Kotlin layer over the Java package: named and default arguments, the forms with uncertainty, and the errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
