# Settings

The Fortran form is in `fortran/README.md`: `settings_t`, `settings_set`, `settings_from_file`, `settings_from_env`.

Each number that a paper measured or chose is a setting with a citation. You can change it in three ways.

## 1. In code

```rust
use ricemath_agn::{Measured, Settings};
let mut settings = Settings::DEFAULT;
settings.set("constants.speed_of_light", Measured::exact(3.0e8)).unwrap();
settings.set("constants.gravitational_constant_sd", Measured::exact(2e-15)).unwrap();
settings.set_named("constants", "codata2022_iau2015").unwrap();
```

The key of a constant is `constants.name`. A key that ends in `_sd` is the standard deviation of the number.

## 2. A config file (`ricemath.yml`)

```yaml
agn:
  constants: codata2022_iau2015
  constants.gravitational_constant: 6.7e-11
  constants.gravitational_constant_sd: 1e-14
```

Give the text to `Settings::apply_yaml`. Other sections of the file are ignored. A line that sets a number
without a `_sd` line makes that number exact. The example `examples/read_config.rs` reads the file.

## 3. Environment variables (or a `.env` text)

```sh
RICEMATH_AGN_CONSTANTS__GRAVITATIONAL_CONSTANT=6.7e-11
RICEMATH_AGN_CONSTANTS__GRAVITATIONAL_CONSTANT_SD=1e-14
```

Use `Settings::apply_env_text` for a `.env` text and `Settings::apply_env_var` for one variable.

## Fractions

An exact number can be a fraction of two integers: `p/q` with an optional sign, no space, no decimal point and no
exponent; `p` and `q` are at most 2^53 and `q` is 1 or more. The value is the `f64` nearest to the fraction, with a
standard deviation of 0. A `_sd` line can be a fraction too. Each other text with a `/` is `BadNumber`.

```yaml
agn:
  constants.gravitational_constant: 1/3
  constants.gravitational_constant_sd: 1/8
```

```sh
RICEMATH_AGN_CONSTANTS__GRAVITATIONAL_CONSTANT=1/3
```

In code, use `Settings::set_fraction`:

```rust
use ricemath_agn::Settings;
let mut s = Settings::DEFAULT;
s.set_fraction("constants.gravitational_constant", 1, 3).unwrap();
```

`settings.yaml()` writes an exact value as `p/q` when its decimal text has more than 15 significant digits and a
fraction with `q` of at most 100000 gives the same number. Other values are written as decimals.

## Written text and fingerprint

`settings.yaml()` writes all settings as config text. `Settings::from_yaml` of that text gives equal settings.
`settings.fingerprint()` is a 64 bit number for the settings (FNV-1a); give it in a paper or a log.

## Errors

An `apply` call that fails changes nothing. The error has the kind, the line and the byte range.

| Kind | Meaning |
|---|---|
| `UnknownKey` | the key is not a setting |
| `UnknownSet` | the set name is not a named set of the field |
| `BadNumber` | the value is not a finite number |
| `OutOfRange` | the value is outside its range (a constant must be above 0) |
| `NegativeStdDev` | a standard deviation below 0 |
| `BadSyntax` | the text is not in the accepted form (for example a tab in the indentation) |
| `TooDeep` | a block is nested more than two levels below `agn` |
| `DuplicateKey` | a key occurs two times |
| `DuplicateSection` | the section `agn` occurs two times |
| `NotSupported` | correct YAML outside the subset (a list, a flow mapping, an anchor) |

## Settings of the module eddington

| Key | Default | Range | Citation |
|---|---|---|---|
| `electron_mean_molecular_weight` | 1 (exact; pure ionized hydrogen) | 1 to 2.5 | `eddington_pure_h`. The value `2/(1+X)` gives gas with hydrogen mass fraction X. |
| `radiative_efficiency` | 1/10 (exact; a choice) | above 0, below 1 | `yutremaine02_salpeter` |
| `thin_disc_rate` | `davislaor11_mdot` (a choice) | a named set of kind `ThinDiscRate` | `davislaor11_mdot` |
| `eddington_rate_efficiency` | 1/10 (exact; a choice) | above 0, at most 1 | `eddington_kappa`. The efficiency in the definition of the Eddington accretion rate; 1 gives `L_Edd / c^2`. |

## Settings of the module virial

| Key | Default | Range | Citation |
|---|---|---|---|
| `log_virial_factor_line_dispersion` | 0.65 (sd 0.12) | -3 to 3 | `woo15_f_fwhm_sigma`: log10 of f in `M = f VP` for the line dispersion |
| `log_virial_factor_fwhm` | 0.05 (sd 0.12) | -3 to 3 | `woo15_f_fwhm_sigma`: the same for the FWHM |
| `virial_hbeta` | `vp06_hbeta_fwhm_l5100` (a choice) | a named set of kind `VirialCalibration`: `vp06_hbeta_fwhm_l5100`, `vp06_hbeta_fwhm_lhbeta` | Eq. 5 |
| `virial_mgii` | `vo09_mgii_fwhm_l3000` (a choice) | `vo09_mgii_fwhm_l3000`, `shen11_mgii` | Eq. 1 |
| `virial_civ` | `vp06_civ_fwhm_l1350` (a choice) | `vp06_civ_fwhm_l1350`, `vp06_civ_sigma_l1350` | Eq. 7 |
| `virial_halpha` | `woo15_halpha_fwhm` (a choice) | `woo15_halpha_fwhm`, `woo15_halpha_sigma`, `shen11_eq10_halpha` | Eq. 5 |
| `radius_luminosity_hbeta` | `bentz13_rl_all` (a choice) | `bentz13_rl_all`, `bentz13_rl_clean` | Table 14, row All |

Only `reverberation_log_mass_msun` uses the two virial factors. Coefficients of a set are keys such as
`virial_hbeta.zero_point` (range -100 to 100), `.coefficient`, `.reference_luminosity_erg_s`,
`.reference_width_km_s` (above 0), `.luminosity_exponent`, `.width_exponent` (-10 to 10) and `.log_virial_factor`
(-100 to 100); a radius set has `.radius_unit_light_days` (above 0) and no width coefficients.

## Bolometric correction sets

`power_law_correction` (default `netzer19_5100`; sets `netzer19_5100`, `netzer19_1400`, `netzer19_xray`, `netzer19_hbeta`),
`xray_correction_from_bol` (default `duras20_kx_lbol_general`; sets `duras20_kx_lbol_general`, `duras20_kx_lbol_type1`,
`duras20_kx_lbol_type2`) and `xray_correction_from_x` (default `duras20_kx_lx_general`, the only set). The defaults are a
choice of the library; select another set with `set_named` or in config text. `set_named` accepts for a field only the
sets that this list gives for it; each other key gives `UnknownSet`. Coefficients are keys such as
`power_law_correction.coefficient` and `.reference_luminosity_erg_s` (above 0), `.exponent` (-10 to 10), and
`xray_correction_from_bol.a`, `.b`, `.c` (above 0).

`continuum_corrections` (default `shen11_bc_dr7`, the only set; coefficients `.factor_5100`, `.factor_3000`,
`.factor_1350`, above 0), `constant_correction` (default `duras20_ko_lbol`; sets `duras20_ko_lbol`, `heckman04_oiii`;
coefficient `.factor`, above 0), `lx_luv` (default `lusso16_odr_g19`; sets `lusso16_odr_g19`, `lusso16_odr_g16`) and
`alpha_ox_luv` (default `just07_alphaox_luv`, the only set). The last two have the coefficients `.intercept`, `.slope`,
`.log_reference_x` and `.log_reference_y` (finite; both references are 0 and exact). `set_named` refuses a set that
is not in the list of its field (for example `just07_alphaox_luv` for `lx_luv`).

## X-ray and radio settings

`radio_loudness_frequency_ghz` (default 5, exact; range 0.1 to 100; record `jiang07_radio_loudness`): the rest-frame radio
frequency in the definition of the radio loudness (6 cm is 5 GHz). A definition.

Calibration fields (the defaults are a choice of the library): `xray_mir` (default `asmus15_x_from_mir`, the only set),
`cavity_power_radio` (default `cavagnolo10_14`; sets `cavagnolo10_14`, `cavagnolo10_200_400`), `fundamental_plane_radio`
(default `merloni03_fundamental_plane`) and `fundamental_plane_mass` (default `gultekin19_mass_predictor`). The first two
have the coefficients `.intercept`, `.slope`, `.log_reference_x`, `.log_reference_y`; the planes have `.intercept`,
`.slope_1`, `.slope_2`, `.log_reference_1`, `.log_reference_2`, `.log_reference_y`. `set_named` accepts for a field only the
sets of this list; each other key gives `UnknownSet`.

## Settings of the module scaling

| Key | Default | Range | Citation |
|---|---|---|---|
| `scaling_velocity_dispersion` | `kh13_msigma` (a choice) | see below | Section 6.6, Eq. 3 |
| `scaling_bulge_mass` | `kh13_mbulge` (a choice) | see below | Section 6.6.1, Eq. 10 |
| `scaling_bulge_luminosity_k` | `kh13_mlk` (a choice) | see below | Section 6.6, Eq. 6 |
| `scaling_bulge_luminosity_v` | `mm13_ml_early` (a choice) | see below | Table 2 |
| `scaling_stellar_mass` | `rv15_mbh_mstar_agn` (a choice) | see below | Eqs. 4 and 5 |

The module has no numeric setting. Each field holds a set of kind `HostScaling`; the defaults are a choice of the library and
no judgment about the papers. `set_named` accepts for a field only its sets: `scaling_velocity_dispersion` (`kh13_msigma`,
`mm13_msigma_all`, `mm13_msigma_early`, `mm13_msigma_late`, `gultekin09_msigma_all`, `gsh20_msigma_all_lim`,
`gsh20_msigma_early`, `gsh20_msigma_late_lim`, `vdbosch16_msigma`), `scaling_bulge_mass` (`kh13_mbulge`, `mm13_mbulge_dyn`),
`scaling_bulge_luminosity_k` (`kh13_mlk`), `scaling_bulge_luminosity_v` (`mm13_ml_early`, `gultekin09_ml_v`) and
`scaling_stellar_mass` (`gsh20_mstar_all_lim`, `gsh20_mstar_early`, `gsh20_mstar_late_lim`, `rv15_mbh_mstar_agn`,
`rv15_mbh_mstar_ellipticals`). Each other key gives `UnknownSet`. Coefficients are keys such as
`scaling_bulge_mass.zero_point` (-100 to 100), `.exponent` (-10 to 10), `.coefficient`, `.mass_unit_msun` and `.reference` (above 0).

## Settings of the module diagnostics

| Key | Default | Range | Citation |
|---|---|---|---|
| `nii_star_forming_limit` | `ka03_sf_nii` (a choice) | see below | Eq. 1 |
| `nii_maximum_starburst` | `k01_maxsb_nii` (a choice) | see below | Eq. 5 |
| `nii_seyfert_liner` | `schawinski07_nii` (a choice) | see below | Eq. 1 |
| `sii_maximum_starburst` | `k01_maxsb_sii` (a choice) | see below | Eq. 6 |
| `sii_seyfert_liner` | `ke06_seyfert_liner_sii` (a choice) | see below | Eq. 10 |
| `oi_maximum_starburst` | `k01_maxsb_oi` (a choice) | see below | Eq. 7 |
| `oi_seyfert_liner` | `ke06_seyfert_liner_oi` (a choice) | see below | Eq. 11 |
| `density_sii` | `sanders16_sii` (a choice) | see below | Eq. 6, Table 1 |
| `density_oii` | `sanders16_oii` (a choice) | see below | Eq. 6, Table 1 |
| `temperature_oiii` | `proxauf14_oiii_temperature` (a choice) | see below | Eq. 1 |

The module has no new numeric setting. The defaults are a choice of the library and no judgment about the papers.
`set_named` accepts for a field only the sets of its diagram or doublet: `nii_star_forming_limit` and `nii_maximum_starburst`
(`ka03_sf_nii`, `k01_maxsb_nii`), `nii_seyfert_liner` (`schawinski07_nii`), `sii_maximum_starburst` (`k01_maxsb_sii`),
`sii_seyfert_liner` (`ke06_seyfert_liner_sii`), `oi_maximum_starburst` (`k01_maxsb_oi`), `oi_seyfert_liner`
(`ke06_seyfert_liner_oi`), `density_sii` (`sanders16_sii`), `density_oii` (`sanders16_oii`) and `temperature_oiii`
(`proxauf14_oiii_temperature`). Each other key gives `UnknownSet`. Coefficients are keys such as `sii_maximum_starburst.a`
(above 0), `.b` and `.c` (any finite number) for a hyperbola, `.slope` and `.intercept` for a line, `density_sii.a`, `.b`, `.c`,
`.ratio_min` and `.ratio_max` (above 0) and `temperature_oiii.a` to `.e` (any finite number).

## Line profiles and outflows

- `outflow_geometry_factor` (default 3, exact, above 0; `fiore17_rate`): the factor B of `B M v / R`. 3 is the local rate of a filled sphere or cone of constant density; 1 is the mass divided by the flow time `R / v` (`carniani15_rate_thin`). A choice.
- `outflow_velocity_sigma_factor` (default 2, exact, at least 0; `fiore17_vmax`): the number of sigma of the broad component that is added to its velocity shift.
- `density_condensation_factor` (default 1, exact, above 0 and at most 1; `carniani15_mass_oiii`): C = <n>^2 / <n^2>. 1 is a uniform density, by the definition. It multiplies all gas masses (the `nesvadba17` sets have no C: the same as C = 1).
- `gas_mass_hbeta` (default `carniani15_mass_hbeta`; also `fiore17_mass_hbeta`, `nesvadba17_mass_hbeta`), `gas_mass_halpha` (default `nesvadba17_mass_halpha`) and `gas_mass_oiii` (default `carniani15_mass_oiii`; also `fiore17_mass_oiii`, `canodiaz12_mass_oiii`). The defaults are a choice of the library and no judgment about the papers. `set_named` gives `UnknownSet` for a set of another line than the field. Coefficients: `gas_mass_oiii.mass_msun`, `.luminosity_ref_erg_s` and `.density_ref_cm3` (above 0).

## Luminosity functions

- `bolometric_lf` (default `hopkins2007_full_fit_parameters`; the only set): the bolometric quasar luminosity function, kind `BolometricLf`. A choice of the library. Fields `log_phi_star`, `log_luminosity_star_0`, `k_l1`, `k_l2`, `k_l3`, `gamma_1_0`, `k_gamma_1`, `gamma_2_0`, `k_gamma_2_1`, `k_gamma_2_2` (any finite number), `reference_redshift` (above -1; exact) and `luminosity_unit_erg_s` (above 0; exact).
- `xray_lf` (default `ueda2014_parameters`; the only set): the 2-10 keV luminosity function, kind `LddeLf`. A choice of the library. `density` (above 0), `redshift_1` and `redshift_2` (above 0) and the other fields (any finite number).
- `irac_wedge` (default `donley2012_irac_wedge`; the only set): the IRAC AGN wedge, kind `IracWedge`. A choice of the library. `x_min`, `y_min`, `slope`, `offset_lower` and `offset_upper` (any finite number; the lower offset is not above the upper one).

Change a set by key (`set_named`) or one coefficient by its path, for example `xray_lf.gamma_1`.

## Python

The package `pyrmathagn` has the same settings as the class `Settings`. A key is an attribute (a dot is written `__`:
`s.constants__speed_of_light`) or an argument of `get` and `set`. Sources, from the weakest: the defaults,
`RICEMATH_CONFIG` (a file with the section `agn`), the variables `RICEMATH_AGN_*`, the program, and `settings=` of one call.

```python
import pyrmathagn as agn

s = agn.Settings.from_file("ricemath.yml")
s.set("constants.gravitational_constant", 6.7e-11, 1e-14)
print(s.describe())             # one line for each key
rows = s.describe(as_dict=True)  # value, std_dev, unit, citation, locator, source, where
```

`describe()` gives for each key the value, the standard deviation, the unit, the citation and the source of the value:
`default`, `file` (with `where` = `path:line`), `environment variable` (with the name) or `program`. Text that was
not read from a file gives the source `text`. A key of a set shows the name of the set. See `python/README.md`.

## Java

In Java the class `Settings` (package `com.ricemath.agn`) has the same calls: defaults, `fromFile`, `fromEnv`, `setDefault`, `yaml` and `describe`. See `java/README.md`.

## Excel

A function takes an optional last argument `settings`: config text (YAML or `RICEMATH_AGN_*=value` lines). `RMAGN_SETTINGS_DEFAULT`, `RMAGN_SETTINGS_FROM_FILE`, `RMAGN_SETTINGS_FROM_ENV`, `RMAGN_SETTINGS_SET_DEFAULT`, `RMAGN_SETTINGS_YAML` and `RMAGN_SETTINGS_DESCRIBE` give the same calls as the Python package. See `excel-xll/README.md`.

## Perl

`Math::RiceMath::Agn::Settings` has `new`, `from_file`, `from_env`, `set_default`, `yaml` and `describe`, with the parser of
the C library. The same cases of `spec/config_cases.tsv` are replayed. See `perl/README.md`.

## C#

C#: `Settings.Defaults()`, `Settings.FromFile`, `Settings.FromEnvironment`, `Settings.SetDefault`, `ToYaml()` and `Settings.Describe()` give the same calls as Python; see `csharp/README.md`.

## Excel (Office.js)

A function takes the config text as its last argument. `RICEMATH.AGN.SETTINGS_DEFAULT`, `SETTINGS_FROM_YAML`, `SETTINGS_FROM_ENV`, `SETTINGS_SET_DEFAULT`, `SETTINGS_YAML` and `SETTINGS_DESCRIBE` give the same calls as Python. See `excel/README.md`.

## COBOL

In COBOL the settings are in the item `RM-SETTINGS`. `RM-AGN-SETTINGS-DEFAULT`, `RM-AGN-SETTINGS-APPLY-YAML`, `RM-AGN-SETTINGS-APPLY-ENV-TEXT`, `RM-AGN-SETTINGS-SET`, `RM-AGN-SETTINGS-YAML` and `RM-AGN-SETTINGS-INFO` give the calls of this page, and `rm_agn_cobol_apply_environment` reads the variables `RICEMATH_AGN_*`. See `cobol/README.md`.

## MATLAB and GNU Octave

The package `ricemath.agn` has `settings`, `settings_from_file`, `settings_from_env`, `set_default_settings`, `settings_yaml`, `describe_settings`, `settings_get`, `settings_set`, `settings_set_fraction`, `settings_fingerprint` and `settings_validate`. The fingerprint is a `uint64`; fraction arguments accept `int64` without conversion to double at the boundary, with the core limit of 2^53 in magnitude and a positive denominator. A function takes `'settings', s` as last arguments. See `matlab/README.md`.

## Go

In Go the settings are the type `Settings`: `DefaultSettings()`, then `Get`, `Set`, `SetNamed`, `ApplyYAML`, `ApplyEnvText` and `ApplyEnvVar`, and `YAML()` and `FromYAML` for text. See `go/README.md`.

## Ada

In Ada the settings are the type `Ricemath_Agn.Settings.Settings`. `Default_Settings`, `Apply_Yaml`, `Apply_Env_Text`, `Set`, `Set_Fraction`, `Yaml`, `Fingerprint` and `Describe` give the calls of this page. `Set_Fraction (S, Key, Num, Den)` takes signed 64 bit integers and sets zero standard deviation. `Fingerprint (S)` hashes the Ada YAML text with FNV-1a; number formatting differs from Rust, so this identifier is specific to Ada, and `From_Environment` reads the variables `RICEMATH_AGN_*`. The functions of the modules `eddington`, `xray`, `lf`, `outflow`, `bolometric`, `diagnostics`, `radio`, `scaling` and `virial` use the settings and add their standard deviations to the result of the `_U` and `_Propagate` forms. See `ada/README.md`.
