<!-- user-page -->
# RICEMATH.AGN for Excel (Office.js)

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

This package gives the formulas of the ricemath AGN library as Excel custom functions in the namespace
`RICEMATH.AGN`. It uses the WebAssembly build of the library. The same names, settings and errors are in the
Python and JavaScript packages.

## Install

1. Build the WebAssembly file from the source folder: `sh wasm/build.sh`. It makes `wasm/ricemath_agn.wasm`.
2. Copy the folder `excel/` and the file `ricemath_agn.wasm` into your add-in project.
3. Load the manifest `excel/generated/manifest.xml` in Excel. The file `excel/generated/functions.json` names each function.
4. In the code of your add-in, call `await start(bytes)` once, then `register(CustomFunctions)`.

## Example

```js
import fs from "node:fs";
import { start, functions } from "@ricemath/agn-excel";

await start(fs.readFileSync("ricemath_agn.wasm"));
const f = (id, ...args) => functions.get(id)(...args);
console.log(f("EDDINGTON_RATIO", 1e45, 1e8));
console.log(f("EDDINGTON_RATIO_U", 1e45, 1e8, 1e44, 0));
try {
  f("EDDINGTON_RATIO", -1, 1e8);
} catch (e) {
  console.log(e.code, e.message);
}
```

```text
0.0795503694336722
[[0.0795503694336722,0.007955036943367222,""]]
#NUM! OutOfRange (luminosity_bol_erg_s)
```

## Read an error

A wrong input gives `#NUM!` (a number outside the range of the function, or not finite) or `#VALUE!` (a missing
argument, wrong type of argument, or wrong config text). The message names the error kind and the argument, for
example `OutOfRange (luminosity_bol_erg_s)`. The add-in does not stop: only that cell shows the error.

## Give an uncertainty

A function with the ending `_U` takes the plain inputs, then one standard deviation for each measured input in the
same order. It gives one row with three cells: `value`, `std_dev` and `note`. `note` is empty, or says
`nearLimit` or `outsideCalibration` with the name of the input. The rules are in `spec/uncertainty.md`. An input with
standard deviation 0 is exact. Give the result a range of 3 cells (a dynamic array).

## Settings

A function that uses a constant of a paper takes an optional last argument: config text. A text with a colon is YAML
(see `docs/pages/settings.md`), for example `agn:\n  constants.speed_of_light: 3e8`. A text of lines `NAME=value`
is the environment form with the names `RICEMATH_AGN_*`. The parser is the one of the C library.
Excel cannot read a file, so give the text of the file in a cell.

| Function | Result |
|---|---|
| `RICEMATH.AGN.SETTINGS_DEFAULT()` | the default settings as YAML text |
| `RICEMATH.AGN.SETTINGS_FROM_YAML(config_text)` | the settings after YAML text, as YAML text |
| `RICEMATH.AGN.SETTINGS_FROM_ENV(env_text)` | the settings after lines `NAME=value`, as YAML text |
| `RICEMATH.AGN.SETTINGS_SET_DEFAULT(config_text)` | sets the settings of each function that has no settings argument; an empty text goes back to the defaults |
| `RICEMATH.AGN.SETTINGS_YAML([config_text])` | writes the settings as YAML text |
| `RICEMATH.AGN.SETTINGS_DESCRIBE([config_text])` | rows of key, value and standard deviation |
| `RICEMATH.AGN.SETTINGS_FINGERPRINT([config_text])` | the 64-bit fingerprint as decimal text |
| `RICEMATH.AGN.SETTINGS_GET(key, [config_text])` | value and standard deviation in one row |
| `RICEMATH.AGN.SETTINGS_SET(key, value, [std_dev], [config_text])` | YAML text with the numeric setting changed |
| `RICEMATH.AGN.SETTINGS_SET_NAMED(key, set_key, [config_text])` | YAML text with the named calibration selected |

## Functions

Budget functions take the plain inputs, then their standard deviations, then optional settings text.
They return six cells: value, from_inputs, from_settings, scatter, total and note.
Batch functions take equal-length ranges and return a column, including an empty column for empty ranges.
A blank or invalid batch input gives a cell error; ranges keep every row in its original position.


Units are in the names of the inputs. A range of cells is a list of numbers.

| Function | Result | Valid range |
|---|---|---|
| `RICEMATH.AGN.ACCRETION_RATE_MSUN_YR(luminosity_bol_erg_s)` | `L / (eta c^2)`; the hole grows by `(1 - eta)` times this | L above 0 |
| `RICEMATH.AGN.ACCRETION_RATE_MSUN_YR_U(luminosity_bol_erg_s, luminosity_bol_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.ACCRETION_RATE_THIN_DISC_MSUN_YR(luminosity_opt_erg_s, mass_msun, cos_inclination)` | The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination. |  |
| `RICEMATH.AGN.ACCRETION_RATE_THIN_DISC_MSUN_YR_U(luminosity_opt_erg_s, mass_msun, cos_inclination, luminosity_opt_erg_s_sd, mass_msun_sd, cos_inclination_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.ALPHA_OX(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz)` | `log10(L_2keV / L_2500) / log10(nu_2keV / nu_2500)` | both above 0 |
| `RICEMATH.AGN.ALPHA_OX_U(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz, luminosity_2500_erg_s_hz_sd, luminosity_2_kev_erg_s_hz_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.ALPHA_OX_EXPECTED(log_luminosity_2500_erg_s_hz)` | the same form with the field `alpha_ox_luv` (the sign of `alpha_ox`) | argument finite |
| `RICEMATH.AGN.ALPHA_OX_EXPECTED_U(log_luminosity_2500_erg_s_hz, log_luminosity_2500_erg_s_hz_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.BINNED_DENSITY(count, nodes, accessible_volumes_mpc3)` | `Uncertain`: `count / I` and `sqrt(count) / I`, `I` by the trapezoid rule | only this form |
| `RICEMATH.AGN.BOLOMETRIC_LF_PER_DEX_MPC3(log_luminosity_bol_erg_s, redshift)` | Mpc^-3 dex^-1; Hopkins et al. 2007; `bolometric_lf` | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.BOLOMETRIC_LF_PER_DEX_MPC3_U(log_luminosity_bol_erg_s, redshift, log_luminosity_bol_erg_s_sd, redshift_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_CONSTANT_ERG_S(set_key, luminosity_erg_s)` | `factor * L` (erg/s) | `L` finite and above 0 |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_CONSTANT_ERG_S_U(set_key, luminosity_erg_s, luminosity_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_CONTINUUM_ERG_S(band, luminosity_erg_s)` | `factor(band) * L` (erg/s); `band` is `ContinuumBand` | `L` finite and above 0 |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_CONTINUUM_ERG_S_U(band, luminosity_erg_s, luminosity_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_POWER_LAW_ERG_S(set_key, luminosity_erg_s)` | `coefficient (L / reference)^exponent L` (erg/s) | `L` finite and above 0 |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_POWER_LAW_ERG_S_U(set_key, luminosity_erg_s, luminosity_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_XRAY_ERG_S(luminosity_2_10_kev_erg_s)` | `K(L) L` (erg/s) | `L` above `L_sun` |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_XRAY_ERG_S_U(luminosity_2_10_kev_erg_s, luminosity_2_10_kev_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.COMBINED_CLASS(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb)` | `EmissionLineClass` (also `Ambiguous`) | plain, `_with` |
| `RICEMATH.AGN.DEMARCATION_EXCESS_DEX(curve_key, log_x, log_y)` | `log_y` minus the curve (dex); vertical distance, not the shortest one | plain, `_u`, `_propagate` |
| `RICEMATH.AGN.DEMARCATION_EXCESS_DEX_U(curve_key, log_x, log_y, log_x_sd, log_y_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.DEMARCATION_LOG_RATIO(curve_key, log_x)` | y of the curve (dex); error at or on the right of the pole | plain, `_u`, `_propagate` |
| `RICEMATH.AGN.DEMARCATION_LOG_RATIO_U(curve_key, log_x, log_x_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.DIMENSIONLESS_ACCRETION_RATE_THIN_DISC(luminosity_5100_erg_s, mass_msun, cos_inclination)` | The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s. |  |
| `RICEMATH.AGN.DIMENSIONLESS_ACCRETION_RATE_THIN_DISC_U(luminosity_5100_erg_s, mass_msun, cos_inclination, luminosity_5100_erg_s_sd, mass_msun_sd, cos_inclination_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.DOUBLE_POWER_LAW_MAG_PARAMETERS(phi_star_per_dex, gamma_1, gamma_2)` | `MagParameters`: `0.4 phi_star`, `-(g1+1)`, `-(g2+1)` | plain, `_u` |
| `RICEMATH.AGN.DOUBLE_POWER_LAW_PER_DEX(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | `phi_star / (r^g1 + r^g2)`, `r = 10^(logL - logL*)`; `phi_star / 2` at the break | plain, `_u`, `_propagate` |
| `RICEMATH.AGN.DOUBLE_POWER_LAW_PER_DEX_U(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2, log_luminosity_sd, log_luminosity_star_sd, phi_star_sd, gamma_1_sd, gamma_2_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.DOUBLE_POWER_LAW_PER_MAG(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | the form per magnitude (`0.4 (alpha+1) d` in the exponents) | plain, `_u`, `_propagate` |
| `RICEMATH.AGN.DOUBLE_POWER_LAW_PER_MAG_U(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta, absolute_magnitude_sd, magnitude_star_sd, phi_star_per_mag_sd, alpha_sd, beta_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.EDDINGTON_ACCRETION_RATE_MSUN_YR(mass_msun)` | Eddington luminosity `/ (k c^2)` | mass above 0 |
| `RICEMATH.AGN.EDDINGTON_ACCRETION_RATE_MSUN_YR_U(mass_msun, mass_msun_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.EDDINGTON_LUMINOSITY_ERG_S(mass_msun)` | `4 pi G M m_p c mu_e / sigma_T` | mass above 0 |
| `RICEMATH.AGN.EDDINGTON_LUMINOSITY_ERG_S_U(mass_msun, mass_msun_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.EDDINGTON_LUMINOSITY_OPACITY_ERG_S(mass_msun, opacity_cm2_g)` | `4 pi G M c / kappa` | both above 0 |
| `RICEMATH.AGN.EDDINGTON_LUMINOSITY_OPACITY_ERG_S_U(mass_msun, opacity_cm2_g, mass_msun_sd, opacity_cm2_g_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.EDDINGTON_RATIO(luminosity_bol_erg_s, mass_msun)` | L divided by the Eddington luminosity | both above 0 |
| `RICEMATH.AGN.EDDINGTON_RATIO_U(luminosity_bol_erg_s, mass_msun, luminosity_bol_erg_s_sd, mass_msun_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.ELECTRON_DENSITY_CM3(doublet, ratio)` | cm^-3; linear ratio 6716/6731 or 3729/3726 | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.ELECTRON_DENSITY_CM3_U(doublet, ratio, ratio_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.ELECTRON_SCATTERING_OPACITY_CM2_G(hydrogen_mass_fraction)` | `sigma_T (1 + X) / (2 m_u)` | X from 0 to 1 |
| `RICEMATH.AGN.ELECTRON_SCATTERING_OPACITY_CM2_G_U(hydrogen_mass_fraction, hydrogen_mass_fraction_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.ELECTRON_TEMPERATURE_OIII_K(ratio)` | K; linear ratio (4959+5007)/4363 | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.ELECTRON_TEMPERATURE_OIII_K_U(ratio, ratio_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.HBETA_LOG_RADIUS_LIGHT_DAYS(luminosity_5100_erg_s)` | the same with `Settings::radius_luminosity_hbeta` | L > 0 |
| `RICEMATH.AGN.HBETA_LOG_RADIUS_LIGHT_DAYS_U(luminosity_5100_erg_s, luminosity_5100_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.HOST_LOG_MASS_MSUN(set_key, host_property)` | log10 mass from the set of the caller (`_u`, `_propagate`, `_budget`; no `_with`) | x > 0 |
| `RICEMATH.AGN.HOST_LOG_MASS_MSUN_U(set_key, host_property, host_property_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.IONISED_GAS_MASS_BALMER_MSUN(line, luminosity_erg_s, density_cm3)` | Msun; `Hbeta` or `Halpha` (`Oiii5007` is an error: use the next function) | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.IONISED_GAS_MASS_BALMER_MSUN_U(line, luminosity_erg_s, density_cm3, luminosity_erg_s_sd, density_cm3_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.IONISED_GAS_MASS_OIII_MSUN(luminosity_erg_s, density_cm3, log_oxygen_to_solar)` | Msun; `log_oxygen_to_solar` is log10 of the oxygen abundance in solar units (0: solar) | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.IONISED_GAS_MASS_OIII_MSUN_U(luminosity_erg_s, density_cm3, log_oxygen_to_solar, luminosity_erg_s_sd, density_cm3_sd, log_oxygen_to_solar_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.IRAC_AGN_SELECTED(flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4)` | `bool`: the wedge of Donley et al. 2012; `irac_wedge` | plain, `_with` |
| `RICEMATH.AGN.LOG_CAVITY_POWER_ERG_S(set_key, log_radio_luminosity_erg_s)` | mechanical power from a `LogLinearRelation`; reads no setting (no `_with`; the other forms take the set first) | log10 erg/s |
| `RICEMATH.AGN.LOG_CAVITY_POWER_ERG_S_U(set_key, log_radio_luminosity_erg_s, log_radio_luminosity_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.LOG_LUMINOSITY_2_10_KEV_FROM_MIR_ERG_S(log_luminosity_12um_erg_s)` | field `xray_mir` (`asmus15_x_from_mir`); log10 of nuclear `nu L_nu` at 12 um in, log10 of intrinsic 2-10 keV luminosity out | log10 erg/s |
| `RICEMATH.AGN.LOG_LUMINOSITY_2_10_KEV_FROM_MIR_ERG_S_U(log_luminosity_12um_erg_s, log_luminosity_12um_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.LOG_LUMINOSITY_2_KEV_ERG_S_HZ(log_luminosity_2500_erg_s_hz)` | `y = ry + intercept + slope (x - rx)` of the field `lx_luv` (log10 of erg/s/Hz) | argument finite |
| `RICEMATH.AGN.LOG_LUMINOSITY_2_KEV_ERG_S_HZ_U(log_luminosity_2500_erg_s_hz, log_luminosity_2500_erg_s_hz_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.LOG_MASS_MSUN_FROM_BULGE_LUMINOSITY_K(bulge_luminosity_k_lsun)` | the same with `Settings::scaling_bulge_luminosity_k` (default `kh13_mlk`) | luminosity_k_lsun > 0 |
| `RICEMATH.AGN.LOG_MASS_MSUN_FROM_BULGE_LUMINOSITY_V(bulge_luminosity_v_lsun)` | the same with `Settings::scaling_bulge_luminosity_v` (default `mm13_ml_early`) | luminosity_v_lsun > 0 |
| `RICEMATH.AGN.LOG_MASS_MSUN_FROM_BULGE_MASS(bulge_mass_msun)` | the same with `Settings::scaling_bulge_mass` (default `kh13_mbulge`) | bulge_mass_msun > 0 |
| `RICEMATH.AGN.LOG_MASS_MSUN_FROM_FUNDAMENTAL_PLANE(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s)` | field `fundamental_plane_mass` (`gultekin19_mass_predictor`); a fit with the mass as the dependent variable, not the inverse of the line above | log10 Msun |
| `RICEMATH.AGN.LOG_MASS_MSUN_FROM_FUNDAMENTAL_PLANE_U(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s, log_radio_core_luminosity_erg_s_sd, log_luminosity_2_10_kev_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.LOG_MASS_MSUN_FROM_STELLAR_MASS(stellar_mass_msun)` | the same with `Settings::scaling_stellar_mass` (default `rv15_mbh_mstar_agn`) | stellar_mass_msun > 0 |
| `RICEMATH.AGN.LOG_MASS_MSUN_FROM_VELOCITY_DISPERSION(velocity_dispersion_km_s)` | the same with `Settings::scaling_velocity_dispersion` (default `kh13_msigma`) | velocity_dispersion_km_s > 0 |
| `RICEMATH.AGN.LOG_RADIO_CORE_LUMINOSITY_ERG_S(log_luminosity_2_10_kev_erg_s, log_mass_msun)` | field `fundamental_plane_radio` (`merloni03_fundamental_plane`); log10 `nu L_nu` of the core at 5 GHz | log10 erg/s |
| `RICEMATH.AGN.LOG_RADIO_CORE_LUMINOSITY_ERG_S_U(log_luminosity_2_10_kev_erg_s, log_mass_msun, log_luminosity_2_10_kev_erg_s_sd, log_mass_msun_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.MASS_AFTER_GROWTH_MSUN(mass_msun, eddington_ratio, time_yr)` | `M exp(t / t_Salpeter)` | M and ratio above 0; t from 0 |
| `RICEMATH.AGN.MASS_AFTER_GROWTH_MSUN_U(mass_msun, eddington_ratio, time_yr, mass_msun_sd, eddington_ratio_sd, time_yr_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.MASS_OUTFLOW_RATE_MSUN_YR(mass_msun, velocity_km_s, radius_kpc)` | Msun/yr; `B M v / R` | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.MASS_OUTFLOW_RATE_MSUN_YR_U(mass_msun, velocity_km_s, radius_kpc, mass_msun_sd, velocity_km_s_sd, radius_kpc_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.NII_CLASS(log_nii_ha, log_oiii_hb)` | The class ('RM_AGN_CLASS_*') in the [N II] diagram. |  |
| `RICEMATH.AGN.OI_CLASS(log_oi_ha, log_oiii_hb)` | The class ('RM_AGN_CLASS_*') in the [O I] diagram. |  |
| `RICEMATH.AGN.ONE_OVER_VA_DENSITY(accessible_volumes_mpc3, bin_width)` | `Uncertain`: `sum(1/Va)/w` and `sqrt(sum (1/Va)^2)/w` | only this form |
| `RICEMATH.AGN.OUTFLOW_KINETIC_POWER_ERG_S(mass_rate_msun_yr, velocity_km_s, sigma_km_s)` | erg/s; `(Mdot / 2)(v^2 + 3 sigma^2)`, sigma along one axis | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.OUTFLOW_KINETIC_POWER_ERG_S_U(mass_rate_msun_yr, velocity_km_s, sigma_km_s, mass_rate_msun_yr_sd, velocity_km_s_sd, sigma_km_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.OUTFLOW_MAX_VELOCITY_KM_S(velocity_shift_km_s, sigma_km_s)` | km/s; `\|shift\| + outflow_velocity_sigma_factor sigma` | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.OUTFLOW_MAX_VELOCITY_KM_S_U(velocity_shift_km_s, sigma_km_s, velocity_shift_km_s_sd, sigma_km_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.OUTFLOW_MOMENTUM_RATE_DYN(mass_rate_msun_yr, velocity_km_s)` | dyn; divide by `L / c` (L in erg/s, c in cm/s) to compare with the radiation momentum | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.OUTFLOW_MOMENTUM_RATE_DYN_U(mass_rate_msun_yr, velocity_km_s, mass_rate_msun_yr_sd, velocity_km_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.POWER_LAW_BAND_RATIO(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev)` | energy flux in band "to" over band "from" for `N(E) ~ E^-G`, no absorption; smooth at `G = 2` | none |
| `RICEMATH.AGN.POWER_LAW_BAND_RATIO_U(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev, photon_index_sd, from_low_kev_sd, from_high_kev_sd, to_low_kev_sd, to_high_kev_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.PROFILE_VELOCITIES(velocity_km_s, flux)` | `LineVelocities` (v05, v10, v50, v90, v95, w80, w90, offset, asymmetry) from samples; flux linear between samples; no continuum (noise with negative samples needs a model profile) | plain, `_u` (flux as `Measured`; velocities exact) |
| `RICEMATH.AGN.RADIO_LOUDNESS(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy)` | `R = f(6 cm) / f(2500 A)` of rest-frame flux densities, `S_R (nu_R / ((1+z) nu))^alpha / S_2500`, `nu_R = radio_loudness_frequency_ghz` | none |
| `RICEMATH.AGN.RADIO_LOUDNESS_U(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy, flux_density_radio_jy_sd, frequency_ghz_sd, redshift_sd, spectral_index_sd, flux_density_2500_jy_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.RADIO_LUMINOSITY_W_HZ(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index)` | `4 pi D^2 S (1+z)^-(1+alpha)` for `S_nu ~ nu^alpha` | W/Hz |
| `RICEMATH.AGN.RADIO_LUMINOSITY_W_HZ_U(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index, flux_density_jy_sd, luminosity_distance_mpc_sd, redshift_sd, spectral_index_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.RADIUS_LUMINOSITY_LOG_RADIUS_LIGHT_DAYS(set_key, luminosity_erg_s)` | log10 radius in light-days from the set of the caller | L > 0 |
| `RICEMATH.AGN.RADIUS_LUMINOSITY_LOG_RADIUS_LIGHT_DAYS_U(set_key, luminosity_erg_s, luminosity_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.REST_FRAME_LAG_DAYS(lag_observed_days, redshift)` | observed lag / (1 + z), days | lag > 0, z >= 0 |
| `RICEMATH.AGN.REST_FRAME_LAG_DAYS_U(lag_observed_days, redshift, lag_observed_days_sd, redshift_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.REVERBERATION_LOG_MASS_MSUN(width_kind, lag_days, line_width_km_s)` | log10 of the virial product plus the virial factor setting for the width kind | both > 0 |
| `RICEMATH.AGN.REVERBERATION_LOG_MASS_MSUN_U(width_kind, lag_days, line_width_km_s, lag_days_sd, line_width_km_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.SALPETER_TIME_YR(eddington_ratio)` | e-folding time of the mass | ratio above 0 |
| `RICEMATH.AGN.SALPETER_TIME_YR_U(eddington_ratio, eddington_ratio_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.SII_CLASS(log_sii_ha, log_oiii_hb)` | The class ('RM_AGN_CLASS_*') in the [S II] diagram. |  |
| `RICEMATH.AGN.SINGLE_EPOCH_LOG_MASS_MSUN(line, line_width_km_s, luminosity_erg_s)` | the same with the default set of the line | both > 0 |
| `RICEMATH.AGN.SINGLE_EPOCH_LOG_MASS_MSUN_U(line, line_width_km_s, luminosity_erg_s, line_width_km_s_sd, luminosity_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.SPHERE_OF_INFLUENCE_ANGLE_ARCSEC(mass_msun, velocity_dispersion_km_s, distance_mpc)` | the radius over the distance, times 648000 / pi, arcsecond | all > 0 |
| `RICEMATH.AGN.SPHERE_OF_INFLUENCE_ANGLE_ARCSEC_U(mass_msun, velocity_dispersion_km_s, distance_mpc, mass_msun_sd, velocity_dispersion_km_s_sd, distance_mpc_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.SPHERE_OF_INFLUENCE_RADIUS_PC(mass_msun, velocity_dispersion_km_s)` | `G M / sigma^2` in parsec (the constants of the settings) | both > 0 |
| `RICEMATH.AGN.SPHERE_OF_INFLUENCE_RADIUS_PC_U(mass_msun, velocity_dispersion_km_s, mass_msun_sd, velocity_dispersion_km_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.VIRIAL_LOG_MASS_MSUN(set_key, line_width_km_s, luminosity_erg_s)` | log10 mass from the set of the caller | both > 0 |
| `RICEMATH.AGN.VIRIAL_LOG_MASS_MSUN_U(set_key, line_width_km_s, luminosity_erg_s, line_width_km_s_sd, luminosity_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.VIRIAL_PRODUCT_MSUN(lag_days, line_width_km_s)` | `c tau W^2 / (G Msun)`, solar masses | both > 0 |
| `RICEMATH.AGN.VIRIAL_PRODUCT_MSUN_U(lag_days, line_width_km_s, lag_days_sd, line_width_km_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.XRAY_BOLOMETRIC_CORRECTION(luminosity_bol_erg_s)` | `K(L) = a (1 + (log10(L / L_sun) / b)^c)` (no unit) | `L_bol` above `L_sun` (1 W = 1e7 erg/s) |
| `RICEMATH.AGN.XRAY_BOLOMETRIC_CORRECTION_U(luminosity_bol_erg_s, luminosity_bol_erg_s_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.XRAY_LF_PER_DEX_MPC3(log_luminosity_2_10_kev_erg_s, redshift)` | Mpc^-3 dex^-1 (h70); Ueda et al. 2014 LDDE; `xray_lf` | plain, `_with`, `_u`, `_propagate` |
| `RICEMATH.AGN.XRAY_LF_PER_DEX_MPC3_U(log_luminosity_2_10_kev_erg_s, redshift, log_luminosity_2_10_kev_erg_s_sd, redshift_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.XRAY_LUMINOSITY_ERG_S(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index)` | `4 pi D^2 F (1+z)^(G-2)` | erg/s |
| `RICEMATH.AGN.XRAY_LUMINOSITY_ERG_S_U(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index, flux_erg_s_cm2_sd, luminosity_distance_mpc_sd, redshift_sd, photon_index_sd)` | value, std_dev, note in one row | as the plain function |
| `RICEMATH.AGN.ACCRETION_RATE_THIN_DISC_MSUN_YR_BUDGET(luminosity_opt_erg_s, mass_msun, cos_inclination, luminosity_opt_erg_s_sd, mass_msun_sd, cos_inclination_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.BOLOMETRIC_LF_PER_DEX_MPC3_BATCH(log_luminosity_bol_erg_s, redshift)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_CONSTANT_ERG_S_BUDGET(set_key, luminosity_erg_s, luminosity_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_CONTINUUM_ERG_S_BATCH(band, luminosity_erg_s)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_XRAY_ERG_S_BUDGET(luminosity_2_10_kev_erg_s, luminosity_2_10_kev_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.DIMENSIONLESS_ACCRETION_RATE_THIN_DISC_BUDGET(luminosity_5100_erg_s, mass_msun, cos_inclination, luminosity_5100_erg_s_sd, mass_msun_sd, cos_inclination_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.DOUBLE_POWER_LAW_PER_DEX_BATCH(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.DOUBLE_POWER_LAW_PER_MAG_BATCH(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.EDDINGTON_RATIO_BATCH(luminosity_bol_erg_s, mass_msun)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.HBETA_LOG_RADIUS_LIGHT_DAYS_BUDGET(luminosity_5100_erg_s, luminosity_5100_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.HOST_LOG_MASS_MSUN_BUDGET(set_key, host_property, host_property_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.LOG_CAVITY_POWER_ERG_S_BUDGET(set_key, log_radio_luminosity_erg_s, log_radio_luminosity_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.LOG_LUMINOSITY_2_KEV_ERG_S_HZ_BUDGET(log_luminosity_2500_erg_s_hz, log_luminosity_2500_erg_s_hz_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.LOG_MASS_MSUN_FROM_FUNDAMENTAL_PLANE_BUDGET(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s, log_radio_core_luminosity_erg_s_sd, log_luminosity_2_10_kev_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.LOG_RADIO_CORE_LUMINOSITY_ERG_S_BUDGET(log_luminosity_2_10_kev_erg_s, log_mass_msun, log_luminosity_2_10_kev_erg_s_sd, log_mass_msun_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.NII_CLASS_BATCH(log_nii_ha, log_oiii_hb)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.OI_CLASS_BATCH(log_oi_ha, log_oiii_hb)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.RADIUS_LUMINOSITY_LOG_RADIUS_LIGHT_DAYS_BUDGET(set_key, luminosity_erg_s, luminosity_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.SII_CLASS_BATCH(log_sii_ha, log_oiii_hb)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.SINGLE_EPOCH_LOG_MASS_MSUN_BUDGET(line, line_width_km_s, luminosity_erg_s, line_width_km_s_sd, luminosity_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.SINGLE_EPOCH_LOG_MASS_MSUN_BATCH(line, line_width_km_s, luminosity_erg_s)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.VIRIAL_LOG_MASS_MSUN_BUDGET(set_key, line_width_km_s, luminosity_erg_s, line_width_km_s_sd, luminosity_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |
| `RICEMATH.AGN.VIRIAL_LOG_MASS_MSUN_BATCH(set_key, line_width_km_s, luminosity_erg_s)` | one result per row from equal-length input ranges | as the plain function |
| `RICEMATH.AGN.XRAY_BOLOMETRIC_CORRECTION_BUDGET(luminosity_bol_erg_s, luminosity_bol_erg_s_sd)` | value, from_inputs, from_settings, scatter, total, note in one row | as the plain function |

## Functions that are not in Excel

- `gaussian_sum_velocities`: its input is a table of Gaussian line components, which a cell cannot hold; use the JavaScript package.
- `settings_apply_yaml`: the name is `RICEMATH.AGN.SETTINGS_FROM_YAML` for applying YAML to default settings; worksheets pass settings as YAML text rather than mutable C handles.
- `settings_info`: the WebAssembly JavaScript bridge exposes setting values, but has no binding for the C metadata records (unit, citation, locator and exact flag); `SETTINGS_DESCRIBE` lists values and standard deviations only.
- `settings_info_count`: the WebAssembly JavaScript bridge has no binding for the C metadata record list or its count; the row count of `SETTINGS_DESCRIBE` counts values rather than metadata records.
- `settings_set_fraction`: the JavaScript Settings bridge has no exact integer fraction setter; Excel numeric cells cannot preserve the C setter's full integer range. Pass exact fraction text through `SETTINGS_FROM_YAML` instead.
- `settings_validate`: the JavaScript Settings bridge has no binding for the standalone C validator; settings text is checked by `SETTINGS_FROM_YAML` and individual changes by the worksheet setters.
- `accretion_rate_msun_yr_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.ACCRETION_RATE_MSUN_YR_U`.
- `accretion_rate_thin_disc_msun_yr_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.ACCRETION_RATE_THIN_DISC_MSUN_YR_U`.
- `alpha_ox_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.ALPHA_OX_U`.
- `alpha_ox_expected_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.ALPHA_OX_EXPECTED_U`.
- `bolometric_lf_per_dex_mpc3_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.BOLOMETRIC_LF_PER_DEX_MPC3_U`.
- `bolometric_luminosity_constant_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_CONSTANT_ERG_S_U`.
- `bolometric_luminosity_continuum_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_CONTINUUM_ERG_S_U`.
- `bolometric_luminosity_power_law_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_POWER_LAW_ERG_S_U`.
- `bolometric_luminosity_xray_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_XRAY_ERG_S_U`.
- `demarcation_excess_dex_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.DEMARCATION_EXCESS_DEX_U`.
- `demarcation_log_ratio_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.DEMARCATION_LOG_RATIO_U`.
- `dimensionless_accretion_rate_thin_disc_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.DIMENSIONLESS_ACCRETION_RATE_THIN_DISC_U`.
- `double_power_law_per_dex_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.DOUBLE_POWER_LAW_PER_DEX_U`.
- `double_power_law_per_mag_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.DOUBLE_POWER_LAW_PER_MAG_U`.
- `eddington_accretion_rate_msun_yr_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.EDDINGTON_ACCRETION_RATE_MSUN_YR_U`.
- `eddington_luminosity_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.EDDINGTON_LUMINOSITY_ERG_S_U`.
- `eddington_luminosity_opacity_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.EDDINGTON_LUMINOSITY_OPACITY_ERG_S_U`.
- `eddington_ratio_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.EDDINGTON_RATIO_U`.
- `electron_density_cm3_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.ELECTRON_DENSITY_CM3_U`.
- `electron_scattering_opacity_cm2_g_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.ELECTRON_SCATTERING_OPACITY_CM2_G_U`.
- `electron_temperature_oiii_k_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.ELECTRON_TEMPERATURE_OIII_K_U`.
- `hbeta_log_radius_light_days_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.HBETA_LOG_RADIUS_LIGHT_DAYS_U`.
- `host_log_mass_msun_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.HOST_LOG_MASS_MSUN_U`.
- `ionised_gas_mass_balmer_msun_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.IONISED_GAS_MASS_BALMER_MSUN_U`.
- `ionised_gas_mass_oiii_msun_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.IONISED_GAS_MASS_OIII_MSUN_U`.
- `log_cavity_power_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.LOG_CAVITY_POWER_ERG_S_U`.
- `log_luminosity_2_10_kev_from_mir_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.LOG_LUMINOSITY_2_10_KEV_FROM_MIR_ERG_S_U`.
- `log_luminosity_2_kev_erg_s_hz_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.LOG_LUMINOSITY_2_KEV_ERG_S_HZ_U`.
- `log_mass_msun_from_fundamental_plane_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.LOG_MASS_MSUN_FROM_FUNDAMENTAL_PLANE_U`.
- `log_radio_core_luminosity_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.LOG_RADIO_CORE_LUMINOSITY_ERG_S_U`.
- `mass_after_growth_msun_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.MASS_AFTER_GROWTH_MSUN_U`.
- `mass_outflow_rate_msun_yr_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.MASS_OUTFLOW_RATE_MSUN_YR_U`.
- `outflow_kinetic_power_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.OUTFLOW_KINETIC_POWER_ERG_S_U`.
- `outflow_max_velocity_km_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.OUTFLOW_MAX_VELOCITY_KM_S_U`.
- `outflow_momentum_rate_dyn_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.OUTFLOW_MOMENTUM_RATE_DYN_U`.
- `power_law_band_ratio_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.POWER_LAW_BAND_RATIO_U`.
- `radio_loudness_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.RADIO_LOUDNESS_U`.
- `radio_luminosity_w_hz_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.RADIO_LUMINOSITY_W_HZ_U`.
- `radius_luminosity_log_radius_light_days_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.RADIUS_LUMINOSITY_LOG_RADIUS_LIGHT_DAYS_U`.
- `rest_frame_lag_days_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.REST_FRAME_LAG_DAYS_U`.
- `reverberation_log_mass_msun_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.REVERBERATION_LOG_MASS_MSUN_U`.
- `salpeter_time_yr_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.SALPETER_TIME_YR_U`.
- `single_epoch_log_mass_msun_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.SINGLE_EPOCH_LOG_MASS_MSUN_U`.
- `sphere_of_influence_angle_arcsec_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.SPHERE_OF_INFLUENCE_ANGLE_ARCSEC_U`.
- `sphere_of_influence_radius_pc_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.SPHERE_OF_INFLUENCE_RADIUS_PC_U`.
- `virial_log_mass_msun_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.VIRIAL_LOG_MASS_MSUN_U`.
- `virial_product_msun_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.VIRIAL_PRODUCT_MSUN_U`.
- `xray_bolometric_correction_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.XRAY_BOLOMETRIC_CORRECTION_U`.
- `xray_lf_per_dex_mpc3_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.XRAY_LF_PER_DEX_MPC3_U`.
- `xray_luminosity_erg_s_propagate`: the JavaScript package of wasm/js/ has no call for the form with correlated inputs. For independent errors use `RICEMATH.AGN.XRAY_LUMINOSITY_ERG_S_U`.

## Release notes

- 0.1.0: first version. Plain and `_U` functions, settings from YAML and from environment text.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
