<!-- user-page -->
# ricemath_agn for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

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
program example
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_agn
  implicit none
  real(c_double) :: ratio
  type(uncertain) :: spread
  integer :: stat
  character(len=120) :: message

  ! The plain call: Eddington ratio of 1e45 erg/s and 1e8 solar masses.
  ratio = eddington_ratio(1.0e45_c_double, 1.0e8_c_double)
  print '(a, es12.5)', 'eddington_ratio = ', ratio

  ! The same call with a mass of 1e8 +/- 1e7 solar masses.
  spread = eddington_ratio(measured(1.0e45_c_double, 0.0_c_double), measured(1.0e8_c_double, 1.0e7_c_double))
  print '(a, f6.3)', 'relative spread = ', spread%std_dev / spread%value

  ! An input that the library refuses: the process goes on and stat tells the reason.
  ratio = eddington_ratio(-1.0e45_c_double, 1.0e8_c_double, stat=stat, errmsg=message)
  print '(a, i0)', 'stat = ', stat
  print '(a)', trim(message)
end program example
```

The output is:

```text
eddington_ratio =  7.95504E-02
relative spread =  0.100
stat = 10
out_of_range: luminosity_bol_erg_s ()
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

### eddington_luminosity_erg_s

The Eddington luminosity in erg/s of a mass in solar masses (default settings).

Inputs: mass_msun (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### eddington_luminosity_opacity_erg_s

The Eddington luminosity in erg/s for a given opacity in cm^2/g.

Inputs: mass_msun (a `measured` value for the uncertain form), opacity_cm2_g (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### electron_scattering_opacity_cm2_g

The electron scattering opacity in cm^2/g of a hydrogen mass fraction.

Inputs: hydrogen_mass_fraction (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### eddington_ratio

The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.

Inputs: luminosity_bol_erg_s (a `measured` value for the uncertain form), mass_msun (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### accretion_rate_msun_yr

The accretion rate in Msun/yr of a bolometric luminosity in erg/s.

Inputs: luminosity_bol_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### eddington_accretion_rate_msun_yr

The Eddington accretion rate in Msun/yr of a mass in solar masses.

Inputs: mass_msun (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### salpeter_time_yr

The Salpeter time in years of an Eddington ratio.

Inputs: eddington_ratio (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### mass_after_growth_msun

The mass in solar masses after growth at a constant Eddington ratio for a time in years.

Inputs: mass_msun (a `measured` value for the uncertain form), eddington_ratio (a `measured` value for the uncertain form), time_yr (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### accretion_rate_thin_disc_msun_yr

The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination.

Inputs: luminosity_opt_erg_s (a `measured` value for the uncertain form), mass_msun (a `measured` value for the uncertain form), cos_inclination (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `accretion_rate_thin_disc_msun_yr_budget` gives the parts of the uncertainty.

### dimensionless_accretion_rate_thin_disc

The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s.

Inputs: luminosity_5100_erg_s (a `measured` value for the uncertain form), mass_msun (a `measured` value for the uncertain form), cos_inclination (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `dimensionless_accretion_rate_thin_disc_budget` gives the parts of the uncertainty.

### rest_frame_lag_days

The rest frame lag in days of an observed lag in days at a redshift.

Inputs: lag_observed_days (a `measured` value for the uncertain form), redshift (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### virial_product_msun

The virial product in solar masses of a lag in days and a line width in km/s.

Inputs: lag_days (a `measured` value for the uncertain form), line_width_km_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### reverberation_log_mass_msun

The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*'.

Inputs: width_kind, lag_days (a `measured` value for the uncertain form), line_width_km_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### single_epoch_log_mass_msun

The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s.

Inputs: line, line_width_km_s (a `measured` value for the uncertain form), luminosity_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `single_epoch_log_mass_msun_budget` gives the parts of the uncertainty.

### hbeta_log_radius_light_days

The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s.

Inputs: luminosity_5100_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `hbeta_log_radius_light_days_budget` gives the parts of the uncertainty.

### xray_bolometric_correction

The X-ray bolometric correction of a bolometric luminosity in erg/s.

Inputs: luminosity_bol_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `xray_bolometric_correction_budget` gives the parts of the uncertainty.

### bolometric_luminosity_xray_erg_s

The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s.

Inputs: luminosity_2_10_kev_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `bolometric_luminosity_xray_erg_s_budget` gives the parts of the uncertainty.

### alpha_ox

The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz.

Inputs: luminosity_2500_erg_s_hz (a `measured` value for the uncertain form), luminosity_2_kev_erg_s_hz (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### bolometric_luminosity_continuum_erg_s

The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*').

Inputs: band, luminosity_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### log_luminosity_2_kev_erg_s_hz

The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom.

Inputs: log_luminosity_2500_erg_s_hz (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `log_luminosity_2_kev_erg_s_hz_budget` gives the parts of the uncertainty.

### alpha_ox_expected

The expected optical to X-ray index from the log luminosity at 2500 Angstrom.

Inputs: log_luminosity_2500_erg_s_hz (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### power_law_band_ratio

The ratio of the power law flux in a target band to that in a source band (energies in keV).

Inputs: photon_index (a `measured` value for the uncertain form), from_low_kev (a `measured` value for the uncertain form), from_high_kev (a `measured` value for the uncertain form), to_low_kev (a `measured` value for the uncertain form), to_high_kev (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### xray_luminosity_erg_s

The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index.

Inputs: flux_erg_s_cm2 (a `measured` value for the uncertain form), luminosity_distance_mpc (a `measured` value for the uncertain form), redshift (a `measured` value for the uncertain form), photon_index (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### log_luminosity_2_10_kev_from_mir_erg_s

The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s.

Inputs: log_luminosity_12um_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### radio_luminosity_w_hz

The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index.

Inputs: flux_density_jy (a `measured` value for the uncertain form), luminosity_distance_mpc (a `measured` value for the uncertain form), redshift (a `measured` value for the uncertain form), spectral_index (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### radio_loudness

The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy.

Inputs: flux_density_radio_jy (a `measured` value for the uncertain form), frequency_ghz (a `measured` value for the uncertain form), redshift (a `measured` value for the uncertain form), spectral_index (a `measured` value for the uncertain form), flux_density_2500_jy (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### log_radio_core_luminosity_erg_s

The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses.

Inputs: log_luminosity_2_10_kev_erg_s (a `measured` value for the uncertain form), log_mass_msun (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `log_radio_core_luminosity_erg_s_budget` gives the parts of the uncertainty.

### log_mass_msun_from_fundamental_plane

The log mass in solar masses from the fundamental plane.

Inputs: log_radio_core_luminosity_erg_s (a `measured` value for the uncertain form), log_luminosity_2_10_kev_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `log_mass_msun_from_fundamental_plane_budget` gives the parts of the uncertainty.

### virial_log_mass_msun

The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s.

Inputs: set_key (text, the key of a calibration set), line_width_km_s (a `measured` value for the uncertain form), luminosity_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `virial_log_mass_msun_budget` gives the parts of the uncertainty.

### radius_luminosity_log_radius_light_days

The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s.

Inputs: set_key (text, the key of a calibration set), luminosity_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `radius_luminosity_log_radius_light_days_budget` gives the parts of the uncertainty.

### bolometric_luminosity_constant_erg_s

The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii').

Inputs: set_key (text, the key of a calibration set), luminosity_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `bolometric_luminosity_constant_erg_s_budget` gives the parts of the uncertainty.

### bolometric_luminosity_power_law_erg_s

The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100').

Inputs: set_key (text, the key of a calibration set), luminosity_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### log_cavity_power_erg_s

The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s.

Inputs: set_key (text, the key of a calibration set), log_radio_luminosity_erg_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `log_cavity_power_erg_s_budget` gives the parts of the uncertainty.

### log_mass_msun_from_velocity_dispersion

The log mass in solar masses from the velocity dispersion in km/s (default relation).

Inputs: velocity_dispersion_km_s.  
Result: a real number.

### log_mass_msun_from_bulge_mass

The log mass in solar masses from the bulge mass in solar masses (default relation).

Inputs: bulge_mass_msun.  
Result: a real number.

### log_mass_msun_from_bulge_luminosity_k

The log mass in solar masses from the K band bulge luminosity in solar luminosities (default relation).

Inputs: bulge_luminosity_k_lsun.  
Result: a real number.

### log_mass_msun_from_bulge_luminosity_v

The log mass in solar masses from the V band bulge luminosity in solar luminosities (default relation).

Inputs: bulge_luminosity_v_lsun.  
Result: a real number.

### log_mass_msun_from_stellar_mass

The log mass in solar masses from the stellar mass in solar masses (default relation).

Inputs: stellar_mass_msun.  
Result: a real number.

### sphere_of_influence_radius_pc

The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s.

Inputs: mass_msun (a `measured` value for the uncertain form), velocity_dispersion_km_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### sphere_of_influence_angle_arcsec

The angle in arcsec of the sphere of influence at a distance in Mpc.

Inputs: mass_msun (a `measured` value for the uncertain form), velocity_dispersion_km_s (a `measured` value for the uncertain form), distance_mpc (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### host_log_mass_msun

The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set.

Inputs: set_key (text, the key of a calibration set), host_property (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value; `host_log_mass_msun_budget` gives the parts of the uncertainty.

### demarcation_log_ratio

The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x'.

Inputs: curve_key (text, the key of a calibration set), log_x (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### demarcation_excess_dex

The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii').

Inputs: curve_key (text, the key of a calibration set), log_x (a `measured` value for the uncertain form), log_y (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### nii_class

The class ('RM_AGN_CLASS_*') in the [N II] diagram.

Inputs: log_nii_ha, log_oiii_hb.  
Result: a whole number (class code).

### sii_class

The class ('RM_AGN_CLASS_*') in the [S II] diagram.

Inputs: log_sii_ha, log_oiii_hb.  
Result: a whole number (class code).

### oi_class

The class ('RM_AGN_CLASS_*') in the [O I] diagram.

Inputs: log_oi_ha, log_oiii_hb.  
Result: a whole number (class code).

### combined_class

The class ('RM_AGN_CLASS_*') of the three diagrams together.

Inputs: log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb.  
Result: a whole number (class code).

### electron_density_cm3

The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio.

Inputs: doublet, ratio (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### electron_temperature_oiii_k

The [O III] electron temperature in K of the line ratio.

Inputs: ratio (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### outflow_max_velocity_km_s

The maximum outflow velocity in km/s of a shift and a width in km/s.

Inputs: velocity_shift_km_s (a `measured` value for the uncertain form), sigma_km_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### ionised_gas_mass_balmer_msun

The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a density in cm^-3.

Inputs: line, luminosity_erg_s (a `measured` value for the uncertain form), density_cm3 (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### ionised_gas_mass_oiii_msun

The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar.

Inputs: luminosity_erg_s (a `measured` value for the uncertain form), density_cm3 (a `measured` value for the uncertain form), log_oxygen_to_solar (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### mass_outflow_rate_msun_yr

The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc.

Inputs: mass_msun (a `measured` value for the uncertain form), velocity_km_s (a `measured` value for the uncertain form), radius_kpc (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### outflow_kinetic_power_erg_s

The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s.

Inputs: mass_rate_msun_yr (a `measured` value for the uncertain form), velocity_km_s (a `measured` value for the uncertain form), sigma_km_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### outflow_momentum_rate_dyn

The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s.

Inputs: mass_rate_msun_yr (a `measured` value for the uncertain form), velocity_km_s (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### double_power_law_per_dex

The double power law per dex of the log luminosity.

Inputs: log_luminosity (a `measured` value for the uncertain form), log_luminosity_star (a `measured` value for the uncertain form), phi_star (a `measured` value for the uncertain form), gamma_1 (a `measured` value for the uncertain form), gamma_2 (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### double_power_law_per_mag

The double power law per magnitude of the absolute magnitude.

Inputs: absolute_magnitude (a `measured` value for the uncertain form), magnitude_star (a `measured` value for the uncertain form), phi_star_per_mag (a `measured` value for the uncertain form), alpha (a `measured` value for the uncertain form), beta (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### bolometric_lf_per_dex_mpc3

The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift.

Inputs: log_luminosity_bol_erg_s (a `measured` value for the uncertain form), redshift (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### xray_lf_per_dex_mpc3

The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift.

Inputs: log_luminosity_2_10_kev_erg_s (a `measured` value for the uncertain form), redshift (a `measured` value for the uncertain form).  
Result: a real number; with `measured` arguments, an `uncertain` value.

### irac_agn_selected

1 when the four IRAC flux densities pass the AGN selection, else 0.

Inputs: flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4.  
Result: a whole number (class code).

## Functions of the C interface only

These functions have arrays or structures as arguments. Use them through the module `ricemath_agn_c`.

- `accretion_rate_msun_yr_f32`: the forms of this language come with its own task.
- `accretion_rate_msun_yr_i64`: the forms of this language come with its own task.
- `accretion_rate_msun_yr_ratio`: the forms of this language come with its own task.
- `accretion_rate_msun_yr_with_f32`: the forms of this language come with its own task.
- `accretion_rate_msun_yr_with_i64`: the forms of this language come with its own task.
- `accretion_rate_msun_yr_with_ratio`: the forms of this language come with its own task.
- `accretion_rate_thin_disc_msun_yr_f32`: the forms of this language come with its own task.
- `accretion_rate_thin_disc_msun_yr_i64`: the forms of this language come with its own task.
- `accretion_rate_thin_disc_msun_yr_ratio`: the forms of this language come with its own task.
- `accretion_rate_thin_disc_msun_yr_with_f32`: the forms of this language come with its own task.
- `accretion_rate_thin_disc_msun_yr_with_i64`: the forms of this language come with its own task.
- `accretion_rate_thin_disc_msun_yr_with_ratio`: the forms of this language come with its own task.
- `alpha_ox_expected_f32`: the forms of this language come with its own task.
- `alpha_ox_expected_i64`: the forms of this language come with its own task.
- `alpha_ox_expected_ratio`: the forms of this language come with its own task.
- `alpha_ox_expected_with_f32`: the forms of this language come with its own task.
- `alpha_ox_expected_with_i64`: the forms of this language come with its own task.
- `alpha_ox_expected_with_ratio`: the forms of this language come with its own task.
- `alpha_ox_f32`: the forms of this language come with its own task.
- `alpha_ox_i64`: the forms of this language come with its own task.
- `alpha_ox_ratio`: the forms of this language come with its own task.
- `alpha_ox_with_f32`: the forms of this language come with its own task.
- `alpha_ox_with_i64`: the forms of this language come with its own task.
- `alpha_ox_with_ratio`: the forms of this language come with its own task.
- `binned_density`: arrays or structures as arguments: call `rm_agn_binned_density` from the module `ricemath_agn_c` with `c_loc` pointers.
- `bolometric_lf_per_dex_mpc3_batch`: arrays or structures as arguments: call `rm_agn_bolometric_lf_per_dex_mpc3_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `bolometric_lf_per_dex_mpc3_f32`: the forms of this language come with its own task.
- `bolometric_lf_per_dex_mpc3_i64`: the forms of this language come with its own task.
- `bolometric_lf_per_dex_mpc3_ratio`: the forms of this language come with its own task.
- `bolometric_lf_per_dex_mpc3_with_f32`: the forms of this language come with its own task.
- `bolometric_lf_per_dex_mpc3_with_i64`: the forms of this language come with its own task.
- `bolometric_lf_per_dex_mpc3_with_ratio`: the forms of this language come with its own task.
- `bolometric_luminosity_constant_erg_s_f32`: the forms of this language come with its own task.
- `bolometric_luminosity_constant_erg_s_i64`: the forms of this language come with its own task.
- `bolometric_luminosity_constant_erg_s_ratio`: the forms of this language come with its own task.
- `bolometric_luminosity_continuum_erg_s_batch`: arrays or structures as arguments: call `rm_agn_bolometric_luminosity_continuum_erg_s_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `bolometric_luminosity_continuum_erg_s_f32`: the forms of this language come with its own task.
- `bolometric_luminosity_continuum_erg_s_i64`: the forms of this language come with its own task.
- `bolometric_luminosity_continuum_erg_s_ratio`: the forms of this language come with its own task.
- `bolometric_luminosity_continuum_erg_s_with_f32`: the forms of this language come with its own task.
- `bolometric_luminosity_continuum_erg_s_with_i64`: the forms of this language come with its own task.
- `bolometric_luminosity_continuum_erg_s_with_ratio`: the forms of this language come with its own task.
- `bolometric_luminosity_power_law_erg_s_f32`: the forms of this language come with its own task.
- `bolometric_luminosity_power_law_erg_s_i64`: the forms of this language come with its own task.
- `bolometric_luminosity_power_law_erg_s_ratio`: the forms of this language come with its own task.
- `bolometric_luminosity_xray_erg_s_with_f32`: the forms of this language come with its own task.
- `bolometric_luminosity_xray_erg_s_with_i64`: the forms of this language come with its own task.
- `bolometric_luminosity_xray_erg_s_with_ratio`: the forms of this language come with its own task.
- `combined_class_f32`: the forms of this language come with its own task.
- `combined_class_i64`: the forms of this language come with its own task.
- `combined_class_ratio`: the forms of this language come with its own task.
- `combined_class_with_f32`: the forms of this language come with its own task.
- `combined_class_with_i64`: the forms of this language come with its own task.
- `combined_class_with_ratio`: the forms of this language come with its own task.
- `demarcation_excess_dex_f32`: the forms of this language come with its own task.
- `demarcation_excess_dex_i64`: the forms of this language come with its own task.
- `demarcation_excess_dex_ratio`: the forms of this language come with its own task.
- `demarcation_log_ratio_f32`: the forms of this language come with its own task.
- `demarcation_log_ratio_i64`: the forms of this language come with its own task.
- `demarcation_log_ratio_ratio`: the forms of this language come with its own task.
- `dimensionless_accretion_rate_thin_disc_f32`: the forms of this language come with its own task.
- `dimensionless_accretion_rate_thin_disc_i64`: the forms of this language come with its own task.
- `dimensionless_accretion_rate_thin_disc_ratio`: the forms of this language come with its own task.
- `dimensionless_accretion_rate_thin_disc_with_f32`: the forms of this language come with its own task.
- `dimensionless_accretion_rate_thin_disc_with_i64`: the forms of this language come with its own task.
- `dimensionless_accretion_rate_thin_disc_with_ratio`: the forms of this language come with its own task.
- `double_power_law_mag_parameters`: arrays or structures as arguments: call `rm_agn_double_power_law_mag_parameters` from the module `ricemath_agn_c` with `c_loc` pointers.
- `double_power_law_per_dex_batch`: arrays or structures as arguments: call `rm_agn_double_power_law_per_dex_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `double_power_law_per_dex_f32`: the forms of this language come with its own task.
- `double_power_law_per_dex_i64`: the forms of this language come with its own task.
- `double_power_law_per_dex_ratio`: the forms of this language come with its own task.
- `double_power_law_per_mag_batch`: arrays or structures as arguments: call `rm_agn_double_power_law_per_mag_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `double_power_law_per_mag_f32`: the forms of this language come with its own task.
- `double_power_law_per_mag_i64`: the forms of this language come with its own task.
- `double_power_law_per_mag_ratio`: the forms of this language come with its own task.
- `eddington_accretion_rate_msun_yr_f32`: the forms of this language come with its own task.
- `eddington_accretion_rate_msun_yr_i64`: the forms of this language come with its own task.
- `eddington_accretion_rate_msun_yr_ratio`: the forms of this language come with its own task.
- `eddington_accretion_rate_msun_yr_with_f32`: the forms of this language come with its own task.
- `eddington_accretion_rate_msun_yr_with_i64`: the forms of this language come with its own task.
- `eddington_accretion_rate_msun_yr_with_ratio`: the forms of this language come with its own task.
- `eddington_luminosity_erg_s_f32`: the forms of this language come with its own task.
- `eddington_luminosity_erg_s_i64`: the forms of this language come with its own task.
- `eddington_luminosity_erg_s_ratio`: the forms of this language come with its own task.
- `eddington_luminosity_erg_s_with_f32`: the forms of this language come with its own task.
- `eddington_luminosity_erg_s_with_i64`: the forms of this language come with its own task.
- `eddington_luminosity_erg_s_with_ratio`: the forms of this language come with its own task.
- `eddington_luminosity_opacity_erg_s_f32`: the forms of this language come with its own task.
- `eddington_luminosity_opacity_erg_s_i64`: the forms of this language come with its own task.
- `eddington_luminosity_opacity_erg_s_ratio`: the forms of this language come with its own task.
- `eddington_luminosity_opacity_erg_s_with_f32`: the forms of this language come with its own task.
- `eddington_luminosity_opacity_erg_s_with_i64`: the forms of this language come with its own task.
- `eddington_luminosity_opacity_erg_s_with_ratio`: the forms of this language come with its own task.
- `eddington_ratio_batch`: arrays or structures as arguments: call `rm_agn_eddington_ratio_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `eddington_ratio_f32`: the forms of this language come with its own task.
- `eddington_ratio_i64`: the forms of this language come with its own task.
- `eddington_ratio_ratio`: the forms of this language come with its own task.
- `eddington_ratio_with_f32`: the forms of this language come with its own task.
- `eddington_ratio_with_i64`: the forms of this language come with its own task.
- `eddington_ratio_with_ratio`: the forms of this language come with its own task.
- `electron_density_cm3_f32`: the forms of this language come with its own task.
- `electron_density_cm3_i64`: the forms of this language come with its own task.
- `electron_density_cm3_ratio`: the forms of this language come with its own task.
- `electron_density_cm3_with_f32`: the forms of this language come with its own task.
- `electron_density_cm3_with_i64`: the forms of this language come with its own task.
- `electron_density_cm3_with_ratio`: the forms of this language come with its own task.
- `electron_scattering_opacity_cm2_g_f32`: the forms of this language come with its own task.
- `electron_scattering_opacity_cm2_g_i64`: the forms of this language come with its own task.
- `electron_scattering_opacity_cm2_g_ratio`: the forms of this language come with its own task.
- `electron_scattering_opacity_cm2_g_with_f32`: the forms of this language come with its own task.
- `electron_scattering_opacity_cm2_g_with_i64`: the forms of this language come with its own task.
- `electron_scattering_opacity_cm2_g_with_ratio`: the forms of this language come with its own task.
- `electron_temperature_oiii_k_f32`: the forms of this language come with its own task.
- `electron_temperature_oiii_k_i64`: the forms of this language come with its own task.
- `electron_temperature_oiii_k_ratio`: the forms of this language come with its own task.
- `electron_temperature_oiii_k_with_f32`: the forms of this language come with its own task.
- `electron_temperature_oiii_k_with_i64`: the forms of this language come with its own task.
- `electron_temperature_oiii_k_with_ratio`: the forms of this language come with its own task.
- `gaussian_sum_velocities`: arrays or structures as arguments: call `rm_agn_gaussian_sum_velocities` from the module `ricemath_agn_c` with `c_loc` pointers.
- `hbeta_log_radius_light_days_f32`: the forms of this language come with its own task.
- `hbeta_log_radius_light_days_i64`: the forms of this language come with its own task.
- `hbeta_log_radius_light_days_ratio`: the forms of this language come with its own task.
- `hbeta_log_radius_light_days_with_f32`: the forms of this language come with its own task.
- `hbeta_log_radius_light_days_with_i64`: the forms of this language come with its own task.
- `hbeta_log_radius_light_days_with_ratio`: the forms of this language come with its own task.
- `host_log_mass_msun_f32`: the forms of this language come with its own task.
- `host_log_mass_msun_i64`: the forms of this language come with its own task.
- `host_log_mass_msun_ratio`: the forms of this language come with its own task.
- `ionised_gas_mass_balmer_msun_f32`: the forms of this language come with its own task.
- `ionised_gas_mass_balmer_msun_i64`: the forms of this language come with its own task.
- `ionised_gas_mass_balmer_msun_ratio`: the forms of this language come with its own task.
- `ionised_gas_mass_balmer_msun_with_f32`: the forms of this language come with its own task.
- `ionised_gas_mass_balmer_msun_with_i64`: the forms of this language come with its own task.
- `ionised_gas_mass_balmer_msun_with_ratio`: the forms of this language come with its own task.
- `ionised_gas_mass_oiii_msun_f32`: the forms of this language come with its own task.
- `ionised_gas_mass_oiii_msun_i64`: the forms of this language come with its own task.
- `ionised_gas_mass_oiii_msun_ratio`: the forms of this language come with its own task.
- `ionised_gas_mass_oiii_msun_with_f32`: the forms of this language come with its own task.
- `ionised_gas_mass_oiii_msun_with_i64`: the forms of this language come with its own task.
- `ionised_gas_mass_oiii_msun_with_ratio`: the forms of this language come with its own task.
- `irac_agn_selected_f32`: the forms of this language come with its own task.
- `irac_agn_selected_i64`: the forms of this language come with its own task.
- `irac_agn_selected_ratio`: the forms of this language come with its own task.
- `irac_agn_selected_with_f32`: the forms of this language come with its own task.
- `irac_agn_selected_with_i64`: the forms of this language come with its own task.
- `irac_agn_selected_with_ratio`: the forms of this language come with its own task.
- `log_cavity_power_erg_s_f32`: the forms of this language come with its own task.
- `log_cavity_power_erg_s_i64`: the forms of this language come with its own task.
- `log_cavity_power_erg_s_ratio`: the forms of this language come with its own task.
- `log_luminosity_2_10_kev_from_mir_erg_s_f32`: the forms of this language come with its own task.
- `log_luminosity_2_10_kev_from_mir_erg_s_i64`: the forms of this language come with its own task.
- `log_luminosity_2_10_kev_from_mir_erg_s_ratio`: the forms of this language come with its own task.
- `log_luminosity_2_10_kev_from_mir_erg_s_with_f32`: the forms of this language come with its own task.
- `log_luminosity_2_10_kev_from_mir_erg_s_with_i64`: the forms of this language come with its own task.
- `log_luminosity_2_10_kev_from_mir_erg_s_with_ratio`: the forms of this language come with its own task.
- `log_luminosity_2_kev_erg_s_hz_f32`: the forms of this language come with its own task.
- `log_luminosity_2_kev_erg_s_hz_i64`: the forms of this language come with its own task.
- `log_luminosity_2_kev_erg_s_hz_ratio`: the forms of this language come with its own task.
- `log_luminosity_2_kev_erg_s_hz_with_f32`: the forms of this language come with its own task.
- `log_luminosity_2_kev_erg_s_hz_with_i64`: the forms of this language come with its own task.
- `log_luminosity_2_kev_erg_s_hz_with_ratio`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_luminosity_k_f32`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_luminosity_k_i64`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_luminosity_k_ratio`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_luminosity_v_f32`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_luminosity_v_i64`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_luminosity_v_ratio`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_mass_f32`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_mass_i64`: the forms of this language come with its own task.
- `log_mass_msun_from_bulge_mass_ratio`: the forms of this language come with its own task.
- `log_mass_msun_from_fundamental_plane_f32`: the forms of this language come with its own task.
- `log_mass_msun_from_fundamental_plane_i64`: the forms of this language come with its own task.
- `log_mass_msun_from_fundamental_plane_ratio`: the forms of this language come with its own task.
- `log_mass_msun_from_fundamental_plane_with_f32`: the forms of this language come with its own task.
- `log_mass_msun_from_fundamental_plane_with_i64`: the forms of this language come with its own task.
- `log_mass_msun_from_fundamental_plane_with_ratio`: the forms of this language come with its own task.
- `log_mass_msun_from_stellar_mass_f32`: the forms of this language come with its own task.
- `log_mass_msun_from_stellar_mass_i64`: the forms of this language come with its own task.
- `log_mass_msun_from_stellar_mass_ratio`: the forms of this language come with its own task.
- `log_mass_msun_from_velocity_dispersion_f32`: the forms of this language come with its own task.
- `log_mass_msun_from_velocity_dispersion_i64`: the forms of this language come with its own task.
- `log_mass_msun_from_velocity_dispersion_ratio`: the forms of this language come with its own task.
- `log_radio_core_luminosity_erg_s_f32`: the forms of this language come with its own task.
- `log_radio_core_luminosity_erg_s_i64`: the forms of this language come with its own task.
- `log_radio_core_luminosity_erg_s_ratio`: the forms of this language come with its own task.
- `log_radio_core_luminosity_erg_s_with_f32`: the forms of this language come with its own task.
- `log_radio_core_luminosity_erg_s_with_i64`: the forms of this language come with its own task.
- `log_radio_core_luminosity_erg_s_with_ratio`: the forms of this language come with its own task.
- `mass_after_growth_msun_f32`: the forms of this language come with its own task.
- `mass_after_growth_msun_i64`: the forms of this language come with its own task.
- `mass_after_growth_msun_ratio`: the forms of this language come with its own task.
- `mass_after_growth_msun_with_f32`: the forms of this language come with its own task.
- `mass_after_growth_msun_with_i64`: the forms of this language come with its own task.
- `mass_after_growth_msun_with_ratio`: the forms of this language come with its own task.
- `mass_outflow_rate_msun_yr_f32`: the forms of this language come with its own task.
- `mass_outflow_rate_msun_yr_i64`: the forms of this language come with its own task.
- `mass_outflow_rate_msun_yr_ratio`: the forms of this language come with its own task.
- `mass_outflow_rate_msun_yr_with_f32`: the forms of this language come with its own task.
- `mass_outflow_rate_msun_yr_with_i64`: the forms of this language come with its own task.
- `mass_outflow_rate_msun_yr_with_ratio`: the forms of this language come with its own task.
- `nii_class_batch`: arrays or structures as arguments: call `rm_agn_nii_class_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `nii_class_f32`: the forms of this language come with its own task.
- `nii_class_i64`: the forms of this language come with its own task.
- `nii_class_ratio`: the forms of this language come with its own task.
- `nii_class_with_f32`: the forms of this language come with its own task.
- `nii_class_with_i64`: the forms of this language come with its own task.
- `nii_class_with_ratio`: the forms of this language come with its own task.
- `oi_class_batch`: arrays or structures as arguments: call `rm_agn_oi_class_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `oi_class_f32`: the forms of this language come with its own task.
- `oi_class_i64`: the forms of this language come with its own task.
- `oi_class_ratio`: the forms of this language come with its own task.
- `oi_class_with_f32`: the forms of this language come with its own task.
- `oi_class_with_i64`: the forms of this language come with its own task.
- `oi_class_with_ratio`: the forms of this language come with its own task.
- `one_over_va_density`: arrays or structures as arguments: call `rm_agn_one_over_va_density` from the module `ricemath_agn_c` with `c_loc` pointers.
- `outflow_kinetic_power_erg_s_f32`: the forms of this language come with its own task.
- `outflow_kinetic_power_erg_s_i64`: the forms of this language come with its own task.
- `outflow_kinetic_power_erg_s_ratio`: the forms of this language come with its own task.
- `outflow_kinetic_power_erg_s_with_f32`: the forms of this language come with its own task.
- `outflow_kinetic_power_erg_s_with_i64`: the forms of this language come with its own task.
- `outflow_kinetic_power_erg_s_with_ratio`: the forms of this language come with its own task.
- `outflow_max_velocity_km_s_f32`: the forms of this language come with its own task.
- `outflow_max_velocity_km_s_i64`: the forms of this language come with its own task.
- `outflow_max_velocity_km_s_ratio`: the forms of this language come with its own task.
- `outflow_max_velocity_km_s_with_f32`: the forms of this language come with its own task.
- `outflow_max_velocity_km_s_with_i64`: the forms of this language come with its own task.
- `outflow_max_velocity_km_s_with_ratio`: the forms of this language come with its own task.
- `outflow_momentum_rate_dyn_f32`: the forms of this language come with its own task.
- `outflow_momentum_rate_dyn_i64`: the forms of this language come with its own task.
- `outflow_momentum_rate_dyn_ratio`: the forms of this language come with its own task.
- `outflow_momentum_rate_dyn_with_f32`: the forms of this language come with its own task.
- `outflow_momentum_rate_dyn_with_i64`: the forms of this language come with its own task.
- `outflow_momentum_rate_dyn_with_ratio`: the forms of this language come with its own task.
- `power_law_band_ratio_f32`: the forms of this language come with its own task.
- `power_law_band_ratio_i64`: the forms of this language come with its own task.
- `power_law_band_ratio_ratio`: the forms of this language come with its own task.
- `profile_velocities`: arrays or structures as arguments: call `rm_agn_profile_velocities` from the module `ricemath_agn_c` with `c_loc` pointers.
- `radio_loudness_f32`: the forms of this language come with its own task.
- `radio_loudness_i64`: the forms of this language come with its own task.
- `radio_loudness_ratio`: the forms of this language come with its own task.
- `radio_loudness_with_f32`: the forms of this language come with its own task.
- `radio_loudness_with_i64`: the forms of this language come with its own task.
- `radio_loudness_with_ratio`: the forms of this language come with its own task.
- `radio_luminosity_w_hz_f32`: the forms of this language come with its own task.
- `radio_luminosity_w_hz_i64`: the forms of this language come with its own task.
- `radio_luminosity_w_hz_ratio`: the forms of this language come with its own task.
- `radio_luminosity_w_hz_with_f32`: the forms of this language come with its own task.
- `radio_luminosity_w_hz_with_i64`: the forms of this language come with its own task.
- `radio_luminosity_w_hz_with_ratio`: the forms of this language come with its own task.
- `radius_luminosity_log_radius_light_days_f32`: the forms of this language come with its own task.
- `radius_luminosity_log_radius_light_days_i64`: the forms of this language come with its own task.
- `radius_luminosity_log_radius_light_days_ratio`: the forms of this language come with its own task.
- `rest_frame_lag_days_f32`: the forms of this language come with its own task.
- `rest_frame_lag_days_i64`: the forms of this language come with its own task.
- `rest_frame_lag_days_ratio`: the forms of this language come with its own task.
- `reverberation_log_mass_msun_f32`: the forms of this language come with its own task.
- `reverberation_log_mass_msun_i64`: the forms of this language come with its own task.
- `reverberation_log_mass_msun_ratio`: the forms of this language come with its own task.
- `reverberation_log_mass_msun_with_f32`: the forms of this language come with its own task.
- `reverberation_log_mass_msun_with_i64`: the forms of this language come with its own task.
- `reverberation_log_mass_msun_with_ratio`: the forms of this language come with its own task.
- `salpeter_time_yr_f32`: the forms of this language come with its own task.
- `salpeter_time_yr_i64`: the forms of this language come with its own task.
- `salpeter_time_yr_ratio`: the forms of this language come with its own task.
- `salpeter_time_yr_with_f32`: the forms of this language come with its own task.
- `salpeter_time_yr_with_i64`: the forms of this language come with its own task.
- `salpeter_time_yr_with_ratio`: the forms of this language come with its own task.
- `sii_class_batch`: arrays or structures as arguments: call `rm_agn_sii_class_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `sii_class_f32`: the forms of this language come with its own task.
- `sii_class_i64`: the forms of this language come with its own task.
- `sii_class_ratio`: the forms of this language come with its own task.
- `sii_class_with_f32`: the forms of this language come with its own task.
- `sii_class_with_i64`: the forms of this language come with its own task.
- `sii_class_with_ratio`: the forms of this language come with its own task.
- `single_epoch_log_mass_msun_batch`: arrays or structures as arguments: call `rm_agn_single_epoch_log_mass_msun_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `single_epoch_log_mass_msun_f32`: the forms of this language come with its own task.
- `single_epoch_log_mass_msun_i64`: the forms of this language come with its own task.
- `single_epoch_log_mass_msun_ratio`: the forms of this language come with its own task.
- `single_epoch_log_mass_msun_with_f32`: the forms of this language come with its own task.
- `single_epoch_log_mass_msun_with_i64`: the forms of this language come with its own task.
- `single_epoch_log_mass_msun_with_ratio`: the forms of this language come with its own task.
- `sphere_of_influence_angle_arcsec_f32`: the forms of this language come with its own task.
- `sphere_of_influence_angle_arcsec_i64`: the forms of this language come with its own task.
- `sphere_of_influence_angle_arcsec_ratio`: the forms of this language come with its own task.
- `sphere_of_influence_angle_arcsec_with_f32`: the forms of this language come with its own task.
- `sphere_of_influence_angle_arcsec_with_i64`: the forms of this language come with its own task.
- `sphere_of_influence_angle_arcsec_with_ratio`: the forms of this language come with its own task.
- `sphere_of_influence_radius_pc_f32`: the forms of this language come with its own task.
- `sphere_of_influence_radius_pc_i64`: the forms of this language come with its own task.
- `sphere_of_influence_radius_pc_ratio`: the forms of this language come with its own task.
- `sphere_of_influence_radius_pc_with_f32`: the forms of this language come with its own task.
- `sphere_of_influence_radius_pc_with_i64`: the forms of this language come with its own task.
- `sphere_of_influence_radius_pc_with_ratio`: the forms of this language come with its own task.
- `virial_log_mass_msun_batch`: arrays or structures as arguments: call `rm_agn_virial_log_mass_msun_batch` from the module `ricemath_agn_c` with `c_loc` pointers.
- `virial_log_mass_msun_f32`: the forms of this language come with its own task.
- `virial_log_mass_msun_i64`: the forms of this language come with its own task.
- `virial_log_mass_msun_ratio`: the forms of this language come with its own task.
- `virial_product_msun_f32`: the forms of this language come with its own task.
- `virial_product_msun_i64`: the forms of this language come with its own task.
- `virial_product_msun_ratio`: the forms of this language come with its own task.
- `virial_product_msun_with_f32`: the forms of this language come with its own task.
- `virial_product_msun_with_i64`: the forms of this language come with its own task.
- `virial_product_msun_with_ratio`: the forms of this language come with its own task.
- `xray_bolometric_correction_with_f32`: the forms of this language come with its own task.
- `xray_bolometric_correction_with_i64`: the forms of this language come with its own task.
- `xray_bolometric_correction_with_ratio`: the forms of this language come with its own task.
- `xray_lf_per_dex_mpc3_f32`: the forms of this language come with its own task.
- `xray_lf_per_dex_mpc3_i64`: the forms of this language come with its own task.
- `xray_lf_per_dex_mpc3_ratio`: the forms of this language come with its own task.
- `xray_lf_per_dex_mpc3_with_f32`: the forms of this language come with its own task.
- `xray_lf_per_dex_mpc3_with_i64`: the forms of this language come with its own task.
- `xray_lf_per_dex_mpc3_with_ratio`: the forms of this language come with its own task.
- `xray_luminosity_erg_s_f32`: the forms of this language come with its own task.
- `xray_luminosity_erg_s_i64`: the forms of this language come with its own task.
- `xray_luminosity_erg_s_ratio`: the forms of this language come with its own task.
- `xray_luminosity_erg_s_with_f32`: the forms of this language come with its own task.
- `xray_luminosity_erg_s_with_i64`: the forms of this language come with its own task.
- `xray_luminosity_erg_s_with_ratio`: the forms of this language come with its own task.

## Release notes

- First release: functions, uncertain forms, settings, and the error reports described above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
