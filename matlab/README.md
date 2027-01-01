<!-- user-page -->
# ricemath.agn for MATLAB and GNU Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)


This package gives formulas for active galactic nuclei: Eddington quantities, black hole masses from line
widths, bolometric corrections, X-ray and radio relations, host scaling relations, emission-line diagnostics,
outflow energetics and luminosity functions. The mathematics is in the C library of ricemath-agn. This package
passes arrays to it and gives back the results with the same bits.

Each number that a paper measured is a setting with a citation. A name ends with its unit (`mass_msun`).

## Install from the source folder

1. Build the C library: `cargo build -p ricemath-agn-capi`. This makes `libricemath_agn_capi.a` in `target/debug`.
2. Start GNU Octave in the folder `matlab/` and run `build_mex('../target/debug', pwd)`. This makes the file
   `ricemath_agn_mex` in the folder that you name.
3. Add the folder `matlab/` and the folder of the file `ricemath_agn_mex` to the path with `addpath`.

The functions are in the package `ricemath.agn`: call `ricemath.agn.eddington_luminosity_erg_s(1e8)`.

## A complete example

```matlab
m = [1e7 1e8];
l = ricemath.agn.eddington_luminosity_erg_s(m);
printf('%.6e\n', l);
[v, sd] = ricemath.agn.eddington_luminosity_erg_s(ricemath.agn.measured(1e8, 1e7));
printf('%.6e %.6e\n', v, sd);
```

```output
1.257065e+45
1.257065e+46
1.257065e+46 1.257065e+45
```

A function works element by element on arrays. A scalar is repeated; all other arguments have the same size.

## How to read an error

An error has the identifier `ricemath:agn:<kind>` and a message that names the argument. The kinds are
`OutOfRange`, `NotFinite`, `BadArgument`, `Length`, `BadStdDev`, `BadCorrelation`, `Unavailable`, `UnknownKey`,
`UnknownSet`, `BadNumber`, `NegativeStdDev`, `BadSyntax`, `TooDeep`, `DuplicateKey`, `DuplicateSection` and
`NotSupported`. The program goes on after an error that you catch.

```matlab
try
  ricemath.agn.eddington_luminosity_erg_s(-1);
catch e
  disp(e.identifier);
  disp(e.message);
end
```

```output
ricemath:agn:OutOfRange
OutOfRange (mass_msun) [element 1]
```

## How to give an uncertainty

Give a number with a standard deviation as `ricemath.agn.measured(value, std_dev)`. With two or more outputs
a function gives `[value, std_dev, warning, warning_input]`: the result, its standard deviation, a note
(`none`, `near_limit` or `outside_calibration`) and the name of the input that caused the note. The rules are in
`spec/uncertainty.md`. To give the correlation of the inputs, use `'correlation', C` (a matrix with one row for
each numeric argument); a fifth output then gives the gradient.

## Settings

A function that uses a constant of a paper takes an optional settings argument: `f(x, 'settings', s)`.

| Call | Result |
|---|---|
| `ricemath.agn.settings()` | The default settings of the process: the library defaults, then the file of `RICEMATH_CONFIG` (section `agn`), then the variables `RICEMATH_AGN_*` |
| `ricemath.agn.settings_from_file(path)` | The defaults with a `.yml` file (section `agn`) applied |
| `ricemath.agn.settings_from_env()` | The defaults with the variables `RICEMATH_AGN_*` applied |
| `ricemath.agn.set_default_settings(s)` | Replaces the default settings; gives the old ones |
| `ricemath.agn.settings_yaml(s)` | The settings as YAML text |
| `ricemath.agn.describe_settings(s)` | Each setting with value, standard deviation, unit, citation and `source` (`default` or `changed`) |
| `ricemath.agn.settings_get(key, s)` | The value and the standard deviation of one key |
| `ricemath.agn.settings_set(s, key, value, std_dev)` | A copy of `s` with one key changed (a number, or a set name as text) |
| `ricemath.agn.settings_set_fraction(s, key, numerator, denominator)` | A copy of `s` with one key set to an exact ratio, with zero standard deviation; integer magnitudes are at most 2^53 and the denominator is positive |
| `ricemath.agn.settings_fingerprint(s)` | The settings fingerprint as `uint64`, with no conversion to double |
| `ricemath.agn.settings_validate(s)` | True when the settings are valid; raises a settings error otherwise |

## Functions

An argument with a name that has a unit is in that unit. Enumeration arguments (`line`, `width_kind`, `band`,
`doublet`) take a name, for example `'hbeta'`, or a code. A function that gives a class gives its name as text.

<!-- functions:start -->
| Call | What it does | Result unit |
|---|---|---|
| `ricemath.agn.eddington_luminosity_erg_s(mass_msun)` | The Eddington luminosity in erg/s of a mass in solar masses (default settings). | erg/s |
| `ricemath.agn.eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g)` | The Eddington luminosity in erg/s for a given opacity in cm^2/g. | erg/s |
| `ricemath.agn.electron_scattering_opacity_cm2_g(hydrogen_mass_fraction)` | The electron scattering opacity in cm^2/g of a hydrogen mass fraction. | cm^2/g |
| `ricemath.agn.eddington_ratio(luminosity_bol_erg_s, mass_msun)` | The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses. | 1 |
| `ricemath.agn.accretion_rate_msun_yr(luminosity_bol_erg_s)` | The accretion rate in Msun/yr of a bolometric luminosity in erg/s. | Msun/yr |
| `ricemath.agn.eddington_accretion_rate_msun_yr(mass_msun)` | The Eddington accretion rate in Msun/yr of a mass in solar masses. | Msun/yr |
| `ricemath.agn.salpeter_time_yr(eddington_ratio)` | The Salpeter time in years of an Eddington ratio. | yr |
| `ricemath.agn.mass_after_growth_msun(mass_msun, eddington_ratio, time_yr)` | The mass in solar masses after growth at a constant Eddington ratio for a time in years. | Msun |
| `ricemath.agn.accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination)` | The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination. | Msun/yr |
| `ricemath.agn.dimensionless_accretion_rate_thin_disc(luminosity_5100_erg_s, mass_msun, cos_inclination)` | The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s. | 1 |
| `ricemath.agn.rest_frame_lag_days(lag_observed_days, redshift)` | The rest frame lag in days of an observed lag in days at a redshift. | 1 |
| `ricemath.agn.virial_product_msun(lag_days, line_width_km_s)` | The virial product in solar masses of a lag in days and a line width in km/s. | 1 |
| `ricemath.agn.reverberation_log_mass_msun(width_kind, lag_days, line_width_km_s)` | The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*'. | 1 |
| `ricemath.agn.single_epoch_log_mass_msun(line, line_width_km_s, luminosity_erg_s)` | The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s. | 1 |
| `ricemath.agn.hbeta_log_radius_light_days(luminosity_5100_erg_s)` | The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s. | 1 |
| `ricemath.agn.xray_bolometric_correction(luminosity_bol_erg_s)` | The X-ray bolometric correction of a bolometric luminosity in erg/s. | 1 |
| `ricemath.agn.bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s)` | The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s. | 1 |
| `ricemath.agn.alpha_ox(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz)` | The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz. | 1 |
| `ricemath.agn.bolometric_luminosity_continuum_erg_s(band, luminosity_erg_s)` | The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*'). | 1 |
| `ricemath.agn.log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz)` | The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom. | 1 |
| `ricemath.agn.alpha_ox_expected(log_luminosity_2500_erg_s_hz)` | The expected optical to X-ray index from the log luminosity at 2500 Angstrom. | 1 |
| `ricemath.agn.power_law_band_ratio(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev)` | The ratio of the power law flux in a target band to that in a source band (energies in keV). | 1 |
| `ricemath.agn.xray_luminosity_erg_s(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index)` | The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index. | 1 |
| `ricemath.agn.log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s)` | The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s. | 1 |
| `ricemath.agn.radio_luminosity_w_hz(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index)` | The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index. | 1 |
| `ricemath.agn.radio_loudness(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy)` | The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy. | 1 |
| `ricemath.agn.log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s, log_mass_msun)` | The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses. | 1 |
| `ricemath.agn.log_mass_msun_from_fundamental_plane(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s)` | The log mass in solar masses from the fundamental plane. | 1 |
| `ricemath.agn.virial_log_mass_msun(set_key, line_width_km_s, luminosity_erg_s)` | The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s. | 1 |
| `ricemath.agn.radius_luminosity_log_radius_light_days(set_key, luminosity_erg_s)` | The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s. | 1 |
| `ricemath.agn.bolometric_luminosity_constant_erg_s(set_key, luminosity_erg_s)` | The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii'). | 1 |
| `ricemath.agn.bolometric_luminosity_power_law_erg_s(set_key, luminosity_erg_s)` | The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100'). | 1 |
| `ricemath.agn.log_cavity_power_erg_s(set_key, log_radio_luminosity_erg_s)` | The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s. | 1 |
| `ricemath.agn.log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s)` | The log mass in solar masses from the velocity dispersion in km/s (default relation). | 1 |
| `ricemath.agn.log_mass_msun_from_bulge_mass(bulge_mass_msun)` | The log mass in solar masses from the bulge mass in solar masses (default relation). | 1 |
| `ricemath.agn.log_mass_msun_from_bulge_luminosity_k(bulge_luminosity_k_lsun)` | The log mass in solar masses from the K band bulge luminosity in solar luminosities (default relation). | 1 |
| `ricemath.agn.log_mass_msun_from_bulge_luminosity_v(bulge_luminosity_v_lsun)` | The log mass in solar masses from the V band bulge luminosity in solar luminosities (default relation). | 1 |
| `ricemath.agn.log_mass_msun_from_stellar_mass(stellar_mass_msun)` | The log mass in solar masses from the stellar mass in solar masses (default relation). | 1 |
| `ricemath.agn.sphere_of_influence_radius_pc(mass_msun, velocity_dispersion_km_s)` | The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s. | 1 |
| `ricemath.agn.sphere_of_influence_angle_arcsec(mass_msun, velocity_dispersion_km_s, distance_mpc)` | The angle in arcsec of the sphere of influence at a distance in Mpc. | 1 |
| `ricemath.agn.host_log_mass_msun(set_key, host_property)` | The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set. | 1 |
| `ricemath.agn.demarcation_log_ratio(set_key, log_x)` | The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x'. | 1 |
| `ricemath.agn.demarcation_excess_dex(set_key, log_x, log_y)` | The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii'). | 1 |
| `ricemath.agn.nii_class(log_nii_ha, log_oiii_hb)` | The class ('RM_AGN_CLASS_*') in the [N II] diagram. | 1 |
| `ricemath.agn.sii_class(log_sii_ha, log_oiii_hb)` | The class ('RM_AGN_CLASS_*') in the [S II] diagram. | 1 |
| `ricemath.agn.oi_class(log_oi_ha, log_oiii_hb)` | The class ('RM_AGN_CLASS_*') in the [O I] diagram. | 1 |
| `ricemath.agn.combined_class(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb)` | The class ('RM_AGN_CLASS_*') of the three diagrams together. | 1 |
| `ricemath.agn.electron_density_cm3(doublet, ratio)` | The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio. | 1 |
| `ricemath.agn.electron_temperature_oiii_k(ratio)` | The [O III] electron temperature in K of the line ratio. | 1 |
| `ricemath.agn.outflow_max_velocity_km_s(velocity_shift_km_s, sigma_km_s)` | The maximum outflow velocity in km/s of a shift and a width in km/s. | km/s |
| `ricemath.agn.ionised_gas_mass_balmer_msun(line, luminosity_erg_s, density_cm3)` | The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a density in cm^-3. | Msun |
| `ricemath.agn.ionised_gas_mass_oiii_msun(luminosity_erg_s, density_cm3, log_oxygen_to_solar)` | The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar. | Msun |
| `ricemath.agn.mass_outflow_rate_msun_yr(mass_msun, velocity_km_s, radius_kpc)` | The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc. | Msun/yr |
| `ricemath.agn.outflow_kinetic_power_erg_s(mass_rate_msun_yr, velocity_km_s, sigma_km_s)` | The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s. | erg/s |
| `ricemath.agn.outflow_momentum_rate_dyn(mass_rate_msun_yr, velocity_km_s)` | The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s. | dyn |
| `ricemath.agn.double_power_law_per_dex(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | The double power law per dex of the log luminosity. | 1 |
| `ricemath.agn.double_power_law_per_mag(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | The double power law per magnitude of the absolute magnitude. | 1 |
| `ricemath.agn.bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift)` | The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift. | 1 |
| `ricemath.agn.xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift)` | The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift. | 1 |
| `ricemath.agn.irac_agn_selected(flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4)` | 1 when the four IRAC flux densities pass the AGN selection, else 0. | 1 |
<!-- functions:end -->

## Not in this package

The array calls use the plain function names; a scalar is broadcast and other arguments must have the same size. A bad element raises an exception at its index. The budget calls and record calls below have no MEX marshaller; each row gives its technical reason. See also `docs/language-coverage.md`.

<!-- missing:start -->
| C function | Reason |
|---|---|
| `profile_velocities` | The MEX scalar dispatcher has no marshaller for the two profile slices and the line-velocity result record; call the C library for this aggregate operation. |
| `gaussian_sum_velocities` | The MEX scalar dispatcher has no marshaller for an array of Gaussian-component records or the line-velocity result record; call the C library for this aggregate operation. |
| `double_power_law_mag_parameters` | The MEX scalar dispatcher returns one value, not the three-field magnitude-parameter record; call the C library for this conversion. |
| `one_over_va_density` | The MEX element-wise dispatcher cannot reduce a volume slice to one uncertain density result; call the C library for this aggregate operation. |
| `binned_density` | The MEX element-wise dispatcher cannot reduce a count and the node and volume slices to one uncertain density result; call the C library for this aggregate operation. |
| `bolometric_luminosity_constant_erg_s_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `xray_bolometric_correction_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `bolometric_luminosity_xray_erg_s_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `log_luminosity_2_kev_erg_s_hz_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `accretion_rate_thin_disc_msun_yr_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `dimensionless_accretion_rate_thin_disc_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `log_radio_core_luminosity_erg_s_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `log_mass_msun_from_fundamental_plane_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `log_cavity_power_erg_s_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `host_log_mass_msun_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `virial_log_mass_msun_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `single_epoch_log_mass_msun_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `radius_luminosity_log_radius_light_days_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `hbeta_log_radius_light_days_budget` | The result is a record with three parts; use the uncertain form (two outputs) for the total. |
| `virial_log_mass_msun_batch` | the name is ricemath.agn.virial_log_mass_msun with array arguments; scalar arguments are broadcast. |
| `single_epoch_log_mass_msun_batch` | the name is ricemath.agn.single_epoch_log_mass_msun with array arguments; scalar arguments are broadcast. |
| `eddington_ratio_batch` | the name is ricemath.agn.eddington_ratio with array arguments; scalar arguments are broadcast. |
| `bolometric_luminosity_continuum_erg_s_batch` | the name is ricemath.agn.bolometric_luminosity_continuum_erg_s with array arguments; scalar arguments are broadcast. |
| `nii_class_batch` | the name is ricemath.agn.nii_class with array arguments; scalar arguments are broadcast. |
| `sii_class_batch` | the name is ricemath.agn.sii_class with array arguments; scalar arguments are broadcast. |
| `oi_class_batch` | the name is ricemath.agn.oi_class with array arguments; scalar arguments are broadcast. |
| `double_power_law_per_dex_batch` | the name is ricemath.agn.double_power_law_per_dex with array arguments; scalar arguments are broadcast. |
| `double_power_law_per_mag_batch` | the name is ricemath.agn.double_power_law_per_mag with array arguments; scalar arguments are broadcast. |
| `bolometric_lf_per_dex_mpc3_batch` | the name is ricemath.agn.bolometric_lf_per_dex_mpc3 with array arguments; scalar arguments are broadcast. |
| `bolometric_luminosity_constant_erg_s_f32` | the forms of this language come with its own task |
| `bolometric_luminosity_constant_erg_s_ratio` | the forms of this language come with its own task |
| `bolometric_luminosity_constant_erg_s_i64` | the forms of this language come with its own task |
| `bolometric_luminosity_power_law_erg_s_f32` | the forms of this language come with its own task |
| `bolometric_luminosity_power_law_erg_s_ratio` | the forms of this language come with its own task |
| `bolometric_luminosity_power_law_erg_s_i64` | the forms of this language come with its own task |
| `xray_bolometric_correction_with_f32` | the forms of this language come with its own task |
| `xray_bolometric_correction_with_ratio` | the forms of this language come with its own task |
| `xray_bolometric_correction_with_i64` | the forms of this language come with its own task |
| `bolometric_luminosity_xray_erg_s_with_f32` | the forms of this language come with its own task |
| `bolometric_luminosity_xray_erg_s_with_ratio` | the forms of this language come with its own task |
| `bolometric_luminosity_xray_erg_s_with_i64` | the forms of this language come with its own task |
| `alpha_ox_f32` | the forms of this language come with its own task |
| `alpha_ox_ratio` | the forms of this language come with its own task |
| `alpha_ox_i64` | the forms of this language come with its own task |
| `alpha_ox_with_f32` | the forms of this language come with its own task |
| `alpha_ox_with_ratio` | the forms of this language come with its own task |
| `alpha_ox_with_i64` | the forms of this language come with its own task |
| `bolometric_luminosity_continuum_erg_s_f32` | the forms of this language come with its own task |
| `bolometric_luminosity_continuum_erg_s_ratio` | the forms of this language come with its own task |
| `bolometric_luminosity_continuum_erg_s_i64` | the forms of this language come with its own task |
| `bolometric_luminosity_continuum_erg_s_with_f32` | the forms of this language come with its own task |
| `bolometric_luminosity_continuum_erg_s_with_ratio` | the forms of this language come with its own task |
| `bolometric_luminosity_continuum_erg_s_with_i64` | the forms of this language come with its own task |
| `log_luminosity_2_kev_erg_s_hz_f32` | the forms of this language come with its own task |
| `log_luminosity_2_kev_erg_s_hz_ratio` | the forms of this language come with its own task |
| `log_luminosity_2_kev_erg_s_hz_i64` | the forms of this language come with its own task |
| `log_luminosity_2_kev_erg_s_hz_with_f32` | the forms of this language come with its own task |
| `log_luminosity_2_kev_erg_s_hz_with_ratio` | the forms of this language come with its own task |
| `log_luminosity_2_kev_erg_s_hz_with_i64` | the forms of this language come with its own task |
| `alpha_ox_expected_f32` | the forms of this language come with its own task |
| `alpha_ox_expected_ratio` | the forms of this language come with its own task |
| `alpha_ox_expected_i64` | the forms of this language come with its own task |
| `alpha_ox_expected_with_f32` | the forms of this language come with its own task |
| `alpha_ox_expected_with_ratio` | the forms of this language come with its own task |
| `alpha_ox_expected_with_i64` | the forms of this language come with its own task |
| `demarcation_log_ratio_f32` | the forms of this language come with its own task |
| `demarcation_log_ratio_ratio` | the forms of this language come with its own task |
| `demarcation_log_ratio_i64` | the forms of this language come with its own task |
| `demarcation_excess_dex_f32` | the forms of this language come with its own task |
| `demarcation_excess_dex_ratio` | the forms of this language come with its own task |
| `demarcation_excess_dex_i64` | the forms of this language come with its own task |
| `nii_class_f32` | the forms of this language come with its own task |
| `nii_class_ratio` | the forms of this language come with its own task |
| `nii_class_i64` | the forms of this language come with its own task |
| `nii_class_with_f32` | the forms of this language come with its own task |
| `nii_class_with_ratio` | the forms of this language come with its own task |
| `nii_class_with_i64` | the forms of this language come with its own task |
| `sii_class_f32` | the forms of this language come with its own task |
| `sii_class_ratio` | the forms of this language come with its own task |
| `sii_class_i64` | the forms of this language come with its own task |
| `sii_class_with_f32` | the forms of this language come with its own task |
| `sii_class_with_ratio` | the forms of this language come with its own task |
| `sii_class_with_i64` | the forms of this language come with its own task |
| `oi_class_f32` | the forms of this language come with its own task |
| `oi_class_ratio` | the forms of this language come with its own task |
| `oi_class_i64` | the forms of this language come with its own task |
| `oi_class_with_f32` | the forms of this language come with its own task |
| `oi_class_with_ratio` | the forms of this language come with its own task |
| `oi_class_with_i64` | the forms of this language come with its own task |
| `combined_class_f32` | the forms of this language come with its own task |
| `combined_class_ratio` | the forms of this language come with its own task |
| `combined_class_i64` | the forms of this language come with its own task |
| `combined_class_with_f32` | the forms of this language come with its own task |
| `combined_class_with_ratio` | the forms of this language come with its own task |
| `combined_class_with_i64` | the forms of this language come with its own task |
| `electron_density_cm3_f32` | the forms of this language come with its own task |
| `electron_density_cm3_ratio` | the forms of this language come with its own task |
| `electron_density_cm3_i64` | the forms of this language come with its own task |
| `electron_density_cm3_with_f32` | the forms of this language come with its own task |
| `electron_density_cm3_with_ratio` | the forms of this language come with its own task |
| `electron_density_cm3_with_i64` | the forms of this language come with its own task |
| `electron_temperature_oiii_k_f32` | the forms of this language come with its own task |
| `electron_temperature_oiii_k_ratio` | the forms of this language come with its own task |
| `electron_temperature_oiii_k_i64` | the forms of this language come with its own task |
| `electron_temperature_oiii_k_with_f32` | the forms of this language come with its own task |
| `electron_temperature_oiii_k_with_ratio` | the forms of this language come with its own task |
| `electron_temperature_oiii_k_with_i64` | the forms of this language come with its own task |
| `eddington_luminosity_erg_s_f32` | the forms of this language come with its own task |
| `eddington_luminosity_erg_s_ratio` | the forms of this language come with its own task |
| `eddington_luminosity_erg_s_i64` | the forms of this language come with its own task |
| `eddington_luminosity_erg_s_with_f32` | the forms of this language come with its own task |
| `eddington_luminosity_erg_s_with_ratio` | the forms of this language come with its own task |
| `eddington_luminosity_erg_s_with_i64` | the forms of this language come with its own task |
| `eddington_luminosity_opacity_erg_s_f32` | the forms of this language come with its own task |
| `eddington_luminosity_opacity_erg_s_ratio` | the forms of this language come with its own task |
| `eddington_luminosity_opacity_erg_s_i64` | the forms of this language come with its own task |
| `eddington_luminosity_opacity_erg_s_with_f32` | the forms of this language come with its own task |
| `eddington_luminosity_opacity_erg_s_with_ratio` | the forms of this language come with its own task |
| `eddington_luminosity_opacity_erg_s_with_i64` | the forms of this language come with its own task |
| `electron_scattering_opacity_cm2_g_f32` | the forms of this language come with its own task |
| `electron_scattering_opacity_cm2_g_ratio` | the forms of this language come with its own task |
| `electron_scattering_opacity_cm2_g_i64` | the forms of this language come with its own task |
| `electron_scattering_opacity_cm2_g_with_f32` | the forms of this language come with its own task |
| `electron_scattering_opacity_cm2_g_with_ratio` | the forms of this language come with its own task |
| `electron_scattering_opacity_cm2_g_with_i64` | the forms of this language come with its own task |
| `eddington_ratio_f32` | the forms of this language come with its own task |
| `eddington_ratio_ratio` | the forms of this language come with its own task |
| `eddington_ratio_i64` | the forms of this language come with its own task |
| `eddington_ratio_with_f32` | the forms of this language come with its own task |
| `eddington_ratio_with_ratio` | the forms of this language come with its own task |
| `eddington_ratio_with_i64` | the forms of this language come with its own task |
| `accretion_rate_msun_yr_f32` | the forms of this language come with its own task |
| `accretion_rate_msun_yr_ratio` | the forms of this language come with its own task |
| `accretion_rate_msun_yr_i64` | the forms of this language come with its own task |
| `accretion_rate_msun_yr_with_f32` | the forms of this language come with its own task |
| `accretion_rate_msun_yr_with_ratio` | the forms of this language come with its own task |
| `accretion_rate_msun_yr_with_i64` | the forms of this language come with its own task |
| `eddington_accretion_rate_msun_yr_f32` | the forms of this language come with its own task |
| `eddington_accretion_rate_msun_yr_ratio` | the forms of this language come with its own task |
| `eddington_accretion_rate_msun_yr_i64` | the forms of this language come with its own task |
| `eddington_accretion_rate_msun_yr_with_f32` | the forms of this language come with its own task |
| `eddington_accretion_rate_msun_yr_with_ratio` | the forms of this language come with its own task |
| `eddington_accretion_rate_msun_yr_with_i64` | the forms of this language come with its own task |
| `salpeter_time_yr_f32` | the forms of this language come with its own task |
| `salpeter_time_yr_ratio` | the forms of this language come with its own task |
| `salpeter_time_yr_i64` | the forms of this language come with its own task |
| `salpeter_time_yr_with_f32` | the forms of this language come with its own task |
| `salpeter_time_yr_with_ratio` | the forms of this language come with its own task |
| `salpeter_time_yr_with_i64` | the forms of this language come with its own task |
| `mass_after_growth_msun_f32` | the forms of this language come with its own task |
| `mass_after_growth_msun_ratio` | the forms of this language come with its own task |
| `mass_after_growth_msun_i64` | the forms of this language come with its own task |
| `mass_after_growth_msun_with_f32` | the forms of this language come with its own task |
| `mass_after_growth_msun_with_ratio` | the forms of this language come with its own task |
| `mass_after_growth_msun_with_i64` | the forms of this language come with its own task |
| `accretion_rate_thin_disc_msun_yr_f32` | the forms of this language come with its own task |
| `accretion_rate_thin_disc_msun_yr_ratio` | the forms of this language come with its own task |
| `accretion_rate_thin_disc_msun_yr_i64` | the forms of this language come with its own task |
| `accretion_rate_thin_disc_msun_yr_with_f32` | the forms of this language come with its own task |
| `accretion_rate_thin_disc_msun_yr_with_ratio` | the forms of this language come with its own task |
| `accretion_rate_thin_disc_msun_yr_with_i64` | the forms of this language come with its own task |
| `dimensionless_accretion_rate_thin_disc_f32` | the forms of this language come with its own task |
| `dimensionless_accretion_rate_thin_disc_ratio` | the forms of this language come with its own task |
| `dimensionless_accretion_rate_thin_disc_i64` | the forms of this language come with its own task |
| `dimensionless_accretion_rate_thin_disc_with_f32` | the forms of this language come with its own task |
| `dimensionless_accretion_rate_thin_disc_with_ratio` | the forms of this language come with its own task |
| `dimensionless_accretion_rate_thin_disc_with_i64` | the forms of this language come with its own task |
| `double_power_law_per_dex_f32` | the forms of this language come with its own task |
| `double_power_law_per_dex_ratio` | the forms of this language come with its own task |
| `double_power_law_per_dex_i64` | the forms of this language come with its own task |
| `double_power_law_per_mag_f32` | the forms of this language come with its own task |
| `double_power_law_per_mag_ratio` | the forms of this language come with its own task |
| `double_power_law_per_mag_i64` | the forms of this language come with its own task |
| `bolometric_lf_per_dex_mpc3_f32` | the forms of this language come with its own task |
| `bolometric_lf_per_dex_mpc3_ratio` | the forms of this language come with its own task |
| `bolometric_lf_per_dex_mpc3_i64` | the forms of this language come with its own task |
| `bolometric_lf_per_dex_mpc3_with_f32` | the forms of this language come with its own task |
| `bolometric_lf_per_dex_mpc3_with_ratio` | the forms of this language come with its own task |
| `bolometric_lf_per_dex_mpc3_with_i64` | the forms of this language come with its own task |
| `xray_lf_per_dex_mpc3_f32` | the forms of this language come with its own task |
| `xray_lf_per_dex_mpc3_ratio` | the forms of this language come with its own task |
| `xray_lf_per_dex_mpc3_i64` | the forms of this language come with its own task |
| `xray_lf_per_dex_mpc3_with_f32` | the forms of this language come with its own task |
| `xray_lf_per_dex_mpc3_with_ratio` | the forms of this language come with its own task |
| `xray_lf_per_dex_mpc3_with_i64` | the forms of this language come with its own task |
| `irac_agn_selected_f32` | the forms of this language come with its own task |
| `irac_agn_selected_ratio` | the forms of this language come with its own task |
| `irac_agn_selected_i64` | the forms of this language come with its own task |
| `irac_agn_selected_with_f32` | the forms of this language come with its own task |
| `irac_agn_selected_with_ratio` | the forms of this language come with its own task |
| `irac_agn_selected_with_i64` | the forms of this language come with its own task |
| `outflow_max_velocity_km_s_f32` | the forms of this language come with its own task |
| `outflow_max_velocity_km_s_ratio` | the forms of this language come with its own task |
| `outflow_max_velocity_km_s_i64` | the forms of this language come with its own task |
| `outflow_max_velocity_km_s_with_f32` | the forms of this language come with its own task |
| `outflow_max_velocity_km_s_with_ratio` | the forms of this language come with its own task |
| `outflow_max_velocity_km_s_with_i64` | the forms of this language come with its own task |
| `ionised_gas_mass_balmer_msun_f32` | the forms of this language come with its own task |
| `ionised_gas_mass_balmer_msun_ratio` | the forms of this language come with its own task |
| `ionised_gas_mass_balmer_msun_i64` | the forms of this language come with its own task |
| `ionised_gas_mass_balmer_msun_with_f32` | the forms of this language come with its own task |
| `ionised_gas_mass_balmer_msun_with_ratio` | the forms of this language come with its own task |
| `ionised_gas_mass_balmer_msun_with_i64` | the forms of this language come with its own task |
| `ionised_gas_mass_oiii_msun_f32` | the forms of this language come with its own task |
| `ionised_gas_mass_oiii_msun_ratio` | the forms of this language come with its own task |
| `ionised_gas_mass_oiii_msun_i64` | the forms of this language come with its own task |
| `ionised_gas_mass_oiii_msun_with_f32` | the forms of this language come with its own task |
| `ionised_gas_mass_oiii_msun_with_ratio` | the forms of this language come with its own task |
| `ionised_gas_mass_oiii_msun_with_i64` | the forms of this language come with its own task |
| `mass_outflow_rate_msun_yr_f32` | the forms of this language come with its own task |
| `mass_outflow_rate_msun_yr_ratio` | the forms of this language come with its own task |
| `mass_outflow_rate_msun_yr_i64` | the forms of this language come with its own task |
| `mass_outflow_rate_msun_yr_with_f32` | the forms of this language come with its own task |
| `mass_outflow_rate_msun_yr_with_ratio` | the forms of this language come with its own task |
| `mass_outflow_rate_msun_yr_with_i64` | the forms of this language come with its own task |
| `outflow_kinetic_power_erg_s_f32` | the forms of this language come with its own task |
| `outflow_kinetic_power_erg_s_ratio` | the forms of this language come with its own task |
| `outflow_kinetic_power_erg_s_i64` | the forms of this language come with its own task |
| `outflow_kinetic_power_erg_s_with_f32` | the forms of this language come with its own task |
| `outflow_kinetic_power_erg_s_with_ratio` | the forms of this language come with its own task |
| `outflow_kinetic_power_erg_s_with_i64` | the forms of this language come with its own task |
| `outflow_momentum_rate_dyn_f32` | the forms of this language come with its own task |
| `outflow_momentum_rate_dyn_ratio` | the forms of this language come with its own task |
| `outflow_momentum_rate_dyn_i64` | the forms of this language come with its own task |
| `outflow_momentum_rate_dyn_with_f32` | the forms of this language come with its own task |
| `outflow_momentum_rate_dyn_with_ratio` | the forms of this language come with its own task |
| `outflow_momentum_rate_dyn_with_i64` | the forms of this language come with its own task |
| `radio_luminosity_w_hz_f32` | the forms of this language come with its own task |
| `radio_luminosity_w_hz_ratio` | the forms of this language come with its own task |
| `radio_luminosity_w_hz_i64` | the forms of this language come with its own task |
| `radio_luminosity_w_hz_with_f32` | the forms of this language come with its own task |
| `radio_luminosity_w_hz_with_ratio` | the forms of this language come with its own task |
| `radio_luminosity_w_hz_with_i64` | the forms of this language come with its own task |
| `radio_loudness_f32` | the forms of this language come with its own task |
| `radio_loudness_ratio` | the forms of this language come with its own task |
| `radio_loudness_i64` | the forms of this language come with its own task |
| `radio_loudness_with_f32` | the forms of this language come with its own task |
| `radio_loudness_with_ratio` | the forms of this language come with its own task |
| `radio_loudness_with_i64` | the forms of this language come with its own task |
| `log_radio_core_luminosity_erg_s_f32` | the forms of this language come with its own task |
| `log_radio_core_luminosity_erg_s_ratio` | the forms of this language come with its own task |
| `log_radio_core_luminosity_erg_s_i64` | the forms of this language come with its own task |
| `log_radio_core_luminosity_erg_s_with_f32` | the forms of this language come with its own task |
| `log_radio_core_luminosity_erg_s_with_ratio` | the forms of this language come with its own task |
| `log_radio_core_luminosity_erg_s_with_i64` | the forms of this language come with its own task |
| `log_mass_msun_from_fundamental_plane_f32` | the forms of this language come with its own task |
| `log_mass_msun_from_fundamental_plane_ratio` | the forms of this language come with its own task |
| `log_mass_msun_from_fundamental_plane_i64` | the forms of this language come with its own task |
| `log_mass_msun_from_fundamental_plane_with_f32` | the forms of this language come with its own task |
| `log_mass_msun_from_fundamental_plane_with_ratio` | the forms of this language come with its own task |
| `log_mass_msun_from_fundamental_plane_with_i64` | the forms of this language come with its own task |
| `log_cavity_power_erg_s_f32` | the forms of this language come with its own task |
| `log_cavity_power_erg_s_ratio` | the forms of this language come with its own task |
| `log_cavity_power_erg_s_i64` | the forms of this language come with its own task |
| `host_log_mass_msun_f32` | the forms of this language come with its own task |
| `host_log_mass_msun_ratio` | the forms of this language come with its own task |
| `host_log_mass_msun_i64` | the forms of this language come with its own task |
| `log_mass_msun_from_velocity_dispersion_f32` | the forms of this language come with its own task |
| `log_mass_msun_from_velocity_dispersion_ratio` | the forms of this language come with its own task |
| `log_mass_msun_from_velocity_dispersion_i64` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_mass_f32` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_mass_ratio` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_mass_i64` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_luminosity_k_f32` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_luminosity_k_ratio` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_luminosity_k_i64` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_luminosity_v_f32` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_luminosity_v_ratio` | the forms of this language come with its own task |
| `log_mass_msun_from_bulge_luminosity_v_i64` | the forms of this language come with its own task |
| `log_mass_msun_from_stellar_mass_f32` | the forms of this language come with its own task |
| `log_mass_msun_from_stellar_mass_ratio` | the forms of this language come with its own task |
| `log_mass_msun_from_stellar_mass_i64` | the forms of this language come with its own task |
| `sphere_of_influence_radius_pc_f32` | the forms of this language come with its own task |
| `sphere_of_influence_radius_pc_ratio` | the forms of this language come with its own task |
| `sphere_of_influence_radius_pc_i64` | the forms of this language come with its own task |
| `sphere_of_influence_radius_pc_with_f32` | the forms of this language come with its own task |
| `sphere_of_influence_radius_pc_with_ratio` | the forms of this language come with its own task |
| `sphere_of_influence_radius_pc_with_i64` | the forms of this language come with its own task |
| `sphere_of_influence_angle_arcsec_f32` | the forms of this language come with its own task |
| `sphere_of_influence_angle_arcsec_ratio` | the forms of this language come with its own task |
| `sphere_of_influence_angle_arcsec_i64` | the forms of this language come with its own task |
| `sphere_of_influence_angle_arcsec_with_f32` | the forms of this language come with its own task |
| `sphere_of_influence_angle_arcsec_with_ratio` | the forms of this language come with its own task |
| `sphere_of_influence_angle_arcsec_with_i64` | the forms of this language come with its own task |
| `rest_frame_lag_days_f32` | the forms of this language come with its own task |
| `rest_frame_lag_days_ratio` | the forms of this language come with its own task |
| `rest_frame_lag_days_i64` | the forms of this language come with its own task |
| `virial_product_msun_f32` | the forms of this language come with its own task |
| `virial_product_msun_ratio` | the forms of this language come with its own task |
| `virial_product_msun_i64` | the forms of this language come with its own task |
| `virial_product_msun_with_f32` | the forms of this language come with its own task |
| `virial_product_msun_with_ratio` | the forms of this language come with its own task |
| `virial_product_msun_with_i64` | the forms of this language come with its own task |
| `reverberation_log_mass_msun_f32` | the forms of this language come with its own task |
| `reverberation_log_mass_msun_ratio` | the forms of this language come with its own task |
| `reverberation_log_mass_msun_i64` | the forms of this language come with its own task |
| `reverberation_log_mass_msun_with_f32` | the forms of this language come with its own task |
| `reverberation_log_mass_msun_with_ratio` | the forms of this language come with its own task |
| `reverberation_log_mass_msun_with_i64` | the forms of this language come with its own task |
| `virial_log_mass_msun_f32` | the forms of this language come with its own task |
| `virial_log_mass_msun_ratio` | the forms of this language come with its own task |
| `virial_log_mass_msun_i64` | the forms of this language come with its own task |
| `single_epoch_log_mass_msun_f32` | the forms of this language come with its own task |
| `single_epoch_log_mass_msun_ratio` | the forms of this language come with its own task |
| `single_epoch_log_mass_msun_i64` | the forms of this language come with its own task |
| `single_epoch_log_mass_msun_with_f32` | the forms of this language come with its own task |
| `single_epoch_log_mass_msun_with_ratio` | the forms of this language come with its own task |
| `single_epoch_log_mass_msun_with_i64` | the forms of this language come with its own task |
| `radius_luminosity_log_radius_light_days_f32` | the forms of this language come with its own task |
| `radius_luminosity_log_radius_light_days_ratio` | the forms of this language come with its own task |
| `radius_luminosity_log_radius_light_days_i64` | the forms of this language come with its own task |
| `hbeta_log_radius_light_days_f32` | the forms of this language come with its own task |
| `hbeta_log_radius_light_days_ratio` | the forms of this language come with its own task |
| `hbeta_log_radius_light_days_i64` | the forms of this language come with its own task |
| `hbeta_log_radius_light_days_with_f32` | the forms of this language come with its own task |
| `hbeta_log_radius_light_days_with_ratio` | the forms of this language come with its own task |
| `hbeta_log_radius_light_days_with_i64` | the forms of this language come with its own task |
| `power_law_band_ratio_f32` | the forms of this language come with its own task |
| `power_law_band_ratio_ratio` | the forms of this language come with its own task |
| `power_law_band_ratio_i64` | the forms of this language come with its own task |
| `xray_luminosity_erg_s_f32` | the forms of this language come with its own task |
| `xray_luminosity_erg_s_ratio` | the forms of this language come with its own task |
| `xray_luminosity_erg_s_i64` | the forms of this language come with its own task |
| `xray_luminosity_erg_s_with_f32` | the forms of this language come with its own task |
| `xray_luminosity_erg_s_with_ratio` | the forms of this language come with its own task |
| `xray_luminosity_erg_s_with_i64` | the forms of this language come with its own task |
| `log_luminosity_2_10_kev_from_mir_erg_s_f32` | the forms of this language come with its own task |
| `log_luminosity_2_10_kev_from_mir_erg_s_ratio` | the forms of this language come with its own task |
| `log_luminosity_2_10_kev_from_mir_erg_s_i64` | the forms of this language come with its own task |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_f32` | the forms of this language come with its own task |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_ratio` | the forms of this language come with its own task |
| `log_luminosity_2_10_kev_from_mir_erg_s_with_i64` | the forms of this language come with its own task |
<!-- missing:end -->

## Release notes

- First version: the functions above, the settings, the uncertain forms and the correlation option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
