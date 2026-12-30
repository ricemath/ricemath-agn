# Functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/under-construction.md#vb)

The Fortran package (`fortran/README.md`) has each function below under the same name; it has `measured` and
`uncertain` types for the uncertain forms.

For numbers with a standard deviation, read the [guide](../guide/numbers-with-an-uncertainty.md).

The first version has the types only. Later versions add the functions.

- `Measured`: a value with a standard deviation (`Measured::exact` has 0). The type is shared by the ricemath libraries (`ricemath-core`, alias `num_core`), so a value goes into another library with no conversion. `Measured::new` gives the shared error; `?` changes it into `UncertainError`.
- `Uncertain`: a result with its standard deviation and an optional warning (`near_limit`, `outside_calibration`).
- `Budget`: the three sources of uncertainty of an estimate from a calibration, and the total.
- `Unavailable`, `Field`, `UncertainError`, `Propagated`: the other results of the forms with uncertainty.
- `linear_from_log10` and `log10_from_linear` change between a value in dex and a linear value.
- `eddington` (module): see the section "Module eddington" below.
- `Error`: the plain error (`OutOfRange` and `NotFinite`, each names the argument).
- `Settings`, `Constants`: see [settings](settings.md).
- `exact::fraction(num, den)`: the `f64` nearest to `num/den`, or `None` for a denominator below 1 or a part above 2^53. Exact numbers stay exact: see `spec/exact.md`.

## Module eddington

Units: solar masses, erg/s, solar masses per Julian year, years, cm^2/g. Each function has the plain call,
`_with` (your `Settings`), `_u` (a `Measured` for each input; the result has a standard deviation) and `_propagate`
(correlations and gradient). An argument outside its range gives `Err(Error::OutOfRange { argument })`. The plain
call gives no warning: use the `_u` form for `near_limit`.

| Function | Result | Valid range |
|---|---|---|
| `eddington_luminosity_erg_s(mass_msun)` | `4 pi G M m_p c mu_e / sigma_T` | mass above 0 |
| `eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g)` | `4 pi G M c / kappa` | both above 0 |
| `electron_scattering_opacity_cm2_g(hydrogen_mass_fraction)` | `sigma_T (1 + X) / (2 m_u)` | X from 0 to 1 |
| `eddington_ratio(luminosity_bol_erg_s, mass_msun)` | L divided by the Eddington luminosity | both above 0 |
| `accretion_rate_msun_yr(luminosity_bol_erg_s)` | `L / (eta c^2)`; the hole grows by `(1 - eta)` times this | L above 0 |
| `eddington_accretion_rate_msun_yr(mass_msun)` | Eddington luminosity `/ (k c^2)` | mass above 0 |
| `salpeter_time_yr(eddington_ratio)` | e-folding time of the mass | ratio above 0 |
| `mass_after_growth_msun(mass_msun, eddington_ratio, time_yr)` | `M exp(t / t_Salpeter)` | M and ratio above 0; t from 0 |

```rust
use ricemath_agn::eddington as ed;
let l = ed::eddington_luminosity_erg_s(1.0e8).unwrap();           // about 1.257e46 erg/s
let kappa = ed::electron_scattering_opacity_cm2_g(1.0).unwrap();  // about 0.40 cm^2/g
let l2 = ed::eddington_luminosity_opacity_erg_s(1.0e8, kappa).unwrap();
let r = ed::eddington_ratio(1.0e45, 1.0e8).unwrap();              // about 0.08
let mdot = ed::accretion_rate_msun_yr(1.0e46).unwrap();           // about 1.78 solar masses per year
let t = ed::salpeter_time_yr(1.0).unwrap();                       // about 5.0e7 yr for eta = 0.1
let m = ed::mass_after_growth_msun(1.0e6, 1.0, t).unwrap();       // 1e6 * e
```

`eddington_accretion_rate_msun_yr` uses `eddington_rate_efficiency` (default 0.1); the value 1 gives the other usual
definition, `L_Edd / c^2`. `salpeter_time_yr` agrees within 2 % with the record that prints
`4.5e7 yr * eta / (0.1 (1 - eta))`.

`accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination)` (units: erg/s of `nu L_nu` at
4861 Angstrom, solar masses; result in solar masses per Julian year; `cos_inclination` above 0 and at most 1; error
`Error::OutOfRange`) uses the set of `Settings::thin_disc_rate` (default `davislaor11_mdot`). It has a `_budget`
form; the set gives no scatter, so the scatter part is 0.

```rust
let m = ed::accretion_rate_thin_disc_msun_yr(1.0e45, 1.0e8, 1.0).unwrap();   // 2.6
```

Not in this version: `dimensionless_accretion_rate_thin_disc` (see `docs/expansion/eddington-and-growth-rs.md`).

## Module virial

Units: lags in days, line widths in km/s, luminosities in erg/s, masses in solar masses, radii in light-days.
A name with `log_` returns log10 of the quantity (dex). Each function has the plain call, `_u`, `_propagate`; `_with`
(your `Settings`) when it uses a setting; `_budget` for an estimate from a calibration set. An argument outside its
range gives `Err(Error::OutOfRange { argument })`. The plain call gives no warning: use `_u` for `near_limit` and
`outside_calibration`. The coefficients of a set are treated as independent, so the part of an uncertainty that
comes from them can be too large; copy the set with standard deviations of 0 to make them exact.

| Function | What it gives | Valid range |
|---|---|---|
| `rest_frame_lag_days(lag_observed_days, redshift)` | observed lag / (1 + z), days | lag > 0, z >= 0 |
| `virial_product_msun(lag_days, line_width_km_s)` | `c tau W^2 / (G Msun)`, solar masses | both > 0 |
| `reverberation_log_mass_msun(width_kind, lag_days, line_width_km_s)` | log10 of the virial product plus the virial factor setting for the width kind | both > 0 |
| `virial_log_mass_msun(set, line_width_km_s, luminosity_erg_s)` | log10 mass from the set of the caller | both > 0 |
| `single_epoch_log_mass_msun(line, line_width_km_s, luminosity_erg_s)` | the same with the default set of the line | both > 0 |
| `radius_luminosity_log_radius_light_days(set, luminosity_erg_s)` | log10 radius in light-days from the set of the caller | L > 0 |
| `hbeta_log_radius_light_days(luminosity_5100_erg_s)` | the same with `Settings::radius_luminosity_hbeta` | L > 0 |

Defaults per line (a choice of the library, not a judgment about the papers; change them with `set_named`):

| Line | Settings field | Default set | Width | Luminosity |
|---|---|---|---|---|
| `HBeta` | `virial_hbeta` | `vp06_hbeta_fwhm_l5100` | FWHM | `lambda L_lambda` at 5100 A |
| `MgII` | `virial_mgii` | `vo09_mgii_fwhm_l3000` | FWHM | `lambda L_lambda` at 3000 A |
| `CIV` | `virial_civ` | `vp06_civ_fwhm_l1350` | FWHM | `lambda L_lambda` at 1350 A |
| `HAlpha` | `virial_halpha` | `woo15_halpha_fwhm` | FWHM | luminosity of the H-alpha line |

```rust
use ricemath_agn::virial::{single_epoch_log_mass_msun, BroadLine};
let log_m = single_epoch_log_mass_msun(BroadLine::HBeta, 4000.0, 1.0e44).unwrap();   // 8.11
```

Example with the Eddington ratio (bolometric luminosity from the caller):

```rust
use ricemath_agn::eddington::eddington_ratio;
use ricemath_agn::virial::{single_epoch_log_mass_msun, BroadLine};
let mass = 10f64.powf(single_epoch_log_mass_msun(BroadLine::HBeta, 4000.0, 1.0e44).unwrap());
let lambda_edd = eddington_ratio(4.0e45, mass).unwrap();
```

`reverberation_log_mass_msun` uses the settings `log_virial_factor_line_dispersion` and `log_virial_factor_fwhm`.
A single-epoch set has its own factor, inside its zero point or in its field `log_virial_factor`.
`virial_product_msun(1.0, 1000.0)` is about 1.95e5. `rest_frame_lag_days(30.0, 0.5)` is 20.

## Bolometric corrections (module `bolometric`)

Luminosities are in erg/s; `alpha_ox` takes luminosities for each Hz. A bolometric correction is the bolometric
luminosity divided by the band luminosity; a continuum band luminosity is `lambda L_lambda`. Each function has the forms
`name`, `name_with` (when it reads a setting), `name_u` and `name_propagate`; the estimates from a calibration also have
`name_budget` (the scatter part is `ln(10)` times the result times `scatter`).

| function | result | range |
|---|---|---|
| `bolometric_luminosity_continuum_erg_s(band, L)` | `factor(band) * L` (erg/s); `band` is `ContinuumBand` | `L` finite and above 0 |
| `bolometric_luminosity_constant_erg_s(set, L)` | `factor * L` (erg/s) | `L` finite and above 0 |
| `bolometric_luminosity_power_law_erg_s(set, L)` | `coefficient (L / reference)^exponent L` (erg/s) | `L` finite and above 0 |
| `xray_bolometric_correction(L_bol)` | `K(L) = a (1 + (log10(L / L_sun) / b)^c)` (no unit) | `L_bol` above `L_sun` (1 W = 1e7 erg/s) |
| `bolometric_luminosity_xray_erg_s(L_2_10_kev)` | `K(L) L` (erg/s) | `L` above `L_sun` |
| `alpha_ox(L_2500, L_2_kev)` | `log10(L_2keV / L_2500) / log10(nu_2keV / nu_2500)` | both above 0 |
| `log_luminosity_2_kev_erg_s_hz(log_L_2500)` | `y = ry + intercept + slope (x - rx)` of the field `lx_luv` (log10 of erg/s/Hz) | argument finite |
| `alpha_ox_expected(log_L_2500)` | the same form with the field `alpha_ox_luv` (the sign of `alpha_ox`) | argument finite |

The constant and power-law functions read no setting: the set is the first argument (the forms `_u`, `_propagate` and
`_budget` also take the set first). The 2-10 keV luminosity is the bolometric luminosity divided by
`xray_bolometric_correction`. The sets of the power-law kind are lines through accretion disc models, and the source
gives no uncertainty. `alpha_ox` is negative when `L_2keV` is the smaller luminosity; some papers use the opposite
sign. The frequencies come from the constants: `nu_2keV = 2000 e / h`, `nu_2500 = c / (2500 Angstrom)`.

```rust
use ricemath_agn::bolometric::*;
use ricemath_agn::settings::{ConstantCorrection, PowerLawCorrection};
use ricemath_agn::Settings;
// the plain call with a named set
let l_oiii = bolometric_luminosity_constant_erg_s(&ConstantCorrection::HECKMAN04_OIII, 1.0e41).unwrap();
let l_5100 = bolometric_luminosity_power_law_erg_s(&PowerLawCorrection::NETZER19_5100, 1.0e44).unwrap();
// the call with the field of a `Settings` value
let s = Settings::DEFAULT;
let l_field = bolometric_luminosity_power_law_erg_s(&s.power_law_correction, 1.0e44).unwrap();
let k = xray_bolometric_correction(1.0e45).unwrap();
let l_bol = bolometric_luminosity_xray_erg_s(1.0e44).unwrap();
let slope = alpha_ox(1.0e31, 1.0e26).unwrap();
// continuum bands (field `continuum_corrections`), the relations and the X-ray excess
let l_bol = bolometric_luminosity_continuum_erg_s(ContinuumBand::Angstrom5100, 1.0e45).unwrap();
let log_lx = log_luminosity_2_kev_erg_s_hz(30.5).unwrap();
let excess = alpha_ox(10f64.powf(30.5), 10f64.powf(log_lx)).unwrap() - alpha_ox_expected(30.5).unwrap();
// the field of a `Settings` value for a constant correction
let l_ko = bolometric_luminosity_constant_erg_s(&s.constant_correction, 1.0e44).unwrap();
```

`bolometric_luminosity_continuum_erg_s` reads `continuum_corrections` (so it has a `_with` form; `_u` and
`_propagate` take the settings first and then the band). `log_luminosity_2_kev_erg_s_hz` (field `lx_luv`) and
`alpha_ox_expected` (field `alpha_ox_luv`) take the logarithm of the luminosity for each Hz at 2500 Angstrom in the rest
frame; the first also has a `_budget` form, whose scatter part is in dex because the result is a logarithm. `alpha_ox`
minus `alpha_ox_expected` is the X-ray excess of an object. The sources of the two relations print no covariance of slope
and intercept: the library treats the two as independent, so the part of the uncertainty from the coefficients can be
much too large. To make the coefficients exact, set `lx_luv.intercept_sd` and `lx_luv.slope_sd` (or the same keys of
`alpha_ox_luv`) to 0. The `scatter` of `just07_alphaox_luv` is 0: the source prints a dispersion for a part of the sample
only. Errors: `Error::OutOfRange` for a luminosity that is not finite and above 0, `Error::NotFinite` for a logarithm
that is not finite.

## X-ray and radio relations (modules `xray` and `radio`)

Each function has the forms `name`, `name_with` (when it reads a setting), `name_u` and `name_propagate`. The estimates
from a calibration (`log_radio_core_luminosity_erg_s`, `log_mass_msun_from_fundamental_plane`,
`log_cavity_power_erg_s`) also have `name_budget` (the scatter part is in dex). Distances are in Mpc; every flux,
flux density, distance, frequency and energy is finite and above 0, each band has low below high, the redshift is 0 or
above, and indices and logarithms are finite. Errors: `Error::OutOfRange` for an argument outside its range.

| function | result | unit |
|---|---|---|
| `power_law_band_ratio(G, from_lo, from_hi, to_lo, to_hi)` | energy flux in band "to" over band "from" for `N(E) ~ E^-G`, no absorption; smooth at `G = 2` | none |
| `xray_luminosity_erg_s(F, D, z, G)` | `4 pi D^2 F (1+z)^(G-2)` | erg/s |
| `log_luminosity_2_10_kev_from_mir_erg_s(log L_12um)` | field `xray_mir` (`asmus15_x_from_mir`); log10 of nuclear `nu L_nu` at 12 um in, log10 of intrinsic 2-10 keV luminosity out | log10 erg/s |
| `radio_luminosity_w_hz(S, D, z, alpha)` | `4 pi D^2 S (1+z)^-(1+alpha)` for `S_nu ~ nu^alpha` | W/Hz |
| `radio_loudness(S_R, nu, z, alpha, S_2500)` | `R = f(6 cm) / f(2500 A)` of rest-frame flux densities, `S_R (nu_R / ((1+z) nu))^alpha / S_2500`, `nu_R = radio_loudness_frequency_ghz` | none |
| `log_radio_core_luminosity_erg_s(log L_X, log M)` | field `fundamental_plane_radio` (`merloni03_fundamental_plane`); log10 `nu L_nu` of the core at 5 GHz | log10 erg/s |
| `log_mass_msun_from_fundamental_plane(log L_R, log L_X)` | field `fundamental_plane_mass` (`gultekin19_mass_predictor`); a fit with the mass as the dependent variable, not the inverse of the line above | log10 Msun |
| `log_cavity_power_erg_s(set, log L_radio)` | mechanical power from a `LogLinearRelation`; reads no setting (no `_with`; the other forms take the set first) | log10 erg/s |

`xray_luminosity_erg_s` keeps the band limits of the observed flux. D is in cm with `constants.parsec`.
`radio_luminosity_w_hz` gives the luminosity for each Hz at the rest-frame frequency that equals the observed frequency
(1 Jy = 1e-26 W m^-2 Hz^-1); some papers use the opposite sign of `alpha`. To get `nu L_nu` in erg/s, multiply by the
frequency in Hz and by 1e7. The inverse of the line of `log_luminosity_2_10_kev_from_mir_erg_s` is not the fit for the
other direction. The records of the relations give no covariance of the coefficients: the library treats them as
independent, so the part of the uncertainty from the coefficients can be much too large. To make the coefficients
exact, set their `_sd` keys to 0 (for example `xray_mir.intercept_sd`).

```rust
use ricemath_agn::{radio, xray, Settings};
use ricemath_agn::settings::LogLinearRelation;
let s = Settings::DEFAULT;
let ratio = xray::power_law_band_ratio(1.8, 2.0, 10.0, 0.5, 2.0).unwrap();
let lx = xray::xray_luminosity_erg_s(1.0e-12, 100.0, 0.1, 1.8).unwrap();
let lr = radio::radio_luminosity_w_hz(0.01, 100.0, 0.1, -0.7).unwrap();
let loud = radio::radio_loudness(0.01, 1.4, 1.0, -0.5, 0.001).unwrap();
let log_lx = xray::log_luminosity_2_10_kev_from_mir_erg_s(43.0).unwrap();
let log_lr = radio::log_radio_core_luminosity_erg_s(40.0, 8.0).unwrap();
let log_m = radio::log_mass_msun_from_fundamental_plane(38.0, 40.0).unwrap();
// the set is an argument; with the field of `Settings`:
let p = radio::log_cavity_power_erg_s(&s.cavity_power_radio, 40.0).unwrap();
let p2 = radio::log_cavity_power_erg_s(&LogLinearRelation::CAVAGNOLO10_200_400, 40.0).unwrap();
```

## Host galaxy scaling relations (module `scaling`)

With x the property of the host galaxy, the form is `log10(M / Msun) = zero_point + log10(coefficient mass_unit_msun) +
exponent log10(x / reference)`. The unit of x is the unit of the `reference` of the set: km/s for a velocity dispersion,
solar masses for a mass, solar luminosities of the band for a luminosity. A relation is a fit of M on x: solved for x it is
not the best estimate of x from M, so the library has no inverse function. The forms are as above; `_budget` gives the
input part, the coefficient part, the intrinsic scatter of the set and the total (never below the scatter).

| Function | What it gives | Valid range |
|---|---|---|
| `host_log_mass_msun(set, host_property)` | log10 mass from the set of the caller (`_u`, `_propagate`, `_budget`; no `_with`) | x > 0 |
| `log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s)` | the same with `Settings::scaling_velocity_dispersion` (default `kh13_msigma`) | velocity_dispersion_km_s > 0 |
| `log_mass_msun_from_bulge_mass(bulge_mass_msun)` | the same with `Settings::scaling_bulge_mass` (default `kh13_mbulge`) | bulge_mass_msun > 0 |
| `log_mass_msun_from_bulge_luminosity_k(luminosity_k_lsun)` | the same with `Settings::scaling_bulge_luminosity_k` (default `kh13_mlk`) | luminosity_k_lsun > 0 |
| `log_mass_msun_from_bulge_luminosity_v(luminosity_v_lsun)` | the same with `Settings::scaling_bulge_luminosity_v` (default `mm13_ml_early`) | luminosity_v_lsun > 0 |
| `log_mass_msun_from_stellar_mass(stellar_mass_msun)` | the same with `Settings::scaling_stellar_mass` (default `rv15_mbh_mstar_agn`) | stellar_mass_msun > 0 |
| `sphere_of_influence_radius_pc(mass_msun, velocity_dispersion_km_s)` | `G M / sigma^2` in parsec (the constants of the settings) | both > 0 |
| `sphere_of_influence_angle_arcsec(mass_msun, velocity_dispersion_km_s, distance_mpc)` | the radius over the distance, times 648000 / pi, arcsecond | all > 0 |

The distance is the angular diameter distance in megaparsec; the library has no cosmology. Another usual definition of the
sphere of influence is the radius that holds a stellar mass of two times M; it needs a mass profile and is not this function.

| Property x | Unit | Function with the default set |
|---|---|---|
| velocity dispersion (aperture as in the paper of the set) | km/s | `log_mass_msun_from_velocity_dispersion` |
| bulge mass (a dynamical or a stellar mass, by set) | Msun | `log_mass_msun_from_bulge_mass` |
| K-band bulge luminosity | Lsun (K) | `log_mass_msun_from_bulge_luminosity_k` |
| V-band bulge luminosity | Lsun (V) | `log_mass_msun_from_bulge_luminosity_v` |
| total stellar mass of the galaxy (not the bulge mass) | Msun | `log_mass_msun_from_stellar_mass` |

```rust
use ricemath_agn::scaling::{log_mass_msun_from_velocity_dispersion, host_log_mass_msun, sphere_of_influence_radius_pc};
use ricemath_agn::settings::HostScaling;
let m = log_mass_msun_from_velocity_dispersion(200.0).unwrap(); // 8.49 with kh13_msigma
let m2 = host_log_mass_msun(&HostScaling::VDBOSCH16_MSIGMA, 200.0).unwrap(); // 8.32
let r = sphere_of_influence_radius_pc(1.0e8, 200.0).unwrap(); // about 10.7 pc
```

The example `examples/host_scaling.rs` combines a mass with `linear_from_log10` and the angle of the sphere of influence.

## Module diagnostics

Emission-line classification and density diagnostics. `log_nii_ha`, `log_sii_ha` and `log_oi_ha` are log10 of the line over H-alpha, and
`log_oiii_hb` is log10 of [O III] 5007 over H-beta; each is any finite number. A point is *above* a curve when `y` is equal to or larger
than the curve, or when `x` is at or on the right of the pole of a hyperbola; the papers do not assign a point exactly on a curve, and this is the choice of the library.
A class has no standard deviation: use `demarcation_excess_dex_u`, whose value over its standard deviation says how many standard deviations the point is from the curve.

| Function | Result | Forms |
|---|---|---|
| `demarcation_log_ratio(&Demarcation, log_x)` | y of the curve (dex); error at or on the right of the pole | plain, `_u`, `_propagate` |
| `demarcation_excess_dex(&Demarcation, log_x, log_y)` | `log_y` minus the curve (dex); vertical distance, not the shortest one | plain, `_u`, `_propagate` |
| `nii_class`, `sii_class`, `oi_class` | `EmissionLineClass` | plain, `_with` |
| `combined_class(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb)` | `EmissionLineClass` (also `Ambiguous`) | plain, `_with` |
| `electron_density_cm3(DensityDoublet, ratio)` | cm^-3; linear ratio 6716/6731 or 3729/3726 | plain, `_with`, `_u`, `_propagate` |
| `electron_temperature_oiii_k(ratio)` | K; linear ratio (4959+5007)/4363 | plain, `_with`, `_u`, `_propagate` |

```rust
use ricemath_agn::diagnostics::{nii_class, electron_density_cm3, electron_temperature_oiii_k, EmissionLineClass};
use ricemath_agn::settings::DensityDoublet;
assert_eq!(nii_class(-1.0, 0.0).unwrap(), EmissionLineClass::StarForming);
let n = electron_density_cm3(DensityDoublet::Sii, 1.0).unwrap(); // a few hundred cm^-3
let t = electron_temperature_oiii_k(100.0).unwrap(); // about 11900 K
```


## Line profiles and outflows (`outflow`)

Percentile velocities of a line profile and outflow energetics. Velocities increase to the red; a blue wing gives a negative `asymmetry`.
A luminosity is corrected for dust. A mass from a line luminosity is proportional to 1 / density, and a rate made from it has the same
dependence and depends on `outflow_geometry_factor`; the density and the geometry factor are choices of the user.

| Function | Result | Forms |
|---|---|---|
| `profile_velocities(velocity_km_s, flux)` | `LineVelocities` (v05, v10, v50, v90, v95, w80, w90, offset, asymmetry) from samples; flux linear between samples; no continuum (noise with negative samples needs a model profile) | plain, `_u` (flux as `Measured`; velocities exact) |
| `gaussian_sum_velocities(&[GaussianComponent])` | the same from a sum of Gaussians (`flux`, `velocity_km_s`, `sigma_km_s`) | plain, `_u` |
| `outflow_max_velocity_km_s(velocity_shift_km_s, sigma_km_s)` | km/s; `\|shift\| + outflow_velocity_sigma_factor sigma` | plain, `_with`, `_u`, `_propagate` |
| `ionised_gas_mass_balmer_msun(GasMassLine, luminosity_erg_s, density_cm3)` | Msun; `Hbeta` or `Halpha` (`Oiii5007` is an error: use the next function) | plain, `_with`, `_u`, `_propagate` |
| `ionised_gas_mass_oiii_msun(luminosity_erg_s, density_cm3, log_oxygen_to_solar)` | Msun; `log_oxygen_to_solar` is log10 of the oxygen abundance in solar units (0: solar) | plain, `_with`, `_u`, `_propagate` |
| `mass_outflow_rate_msun_yr(mass_msun, velocity_km_s, radius_kpc)` | Msun/yr; `B M v / R` | plain, `_with`, `_u`, `_propagate` |
| `outflow_kinetic_power_erg_s(mass_rate_msun_yr, velocity_km_s, sigma_km_s)` | erg/s; `(Mdot / 2)(v^2 + 3 sigma^2)`, sigma along one axis | plain, `_with`, `_u`, `_propagate` |
| `outflow_momentum_rate_dyn(mass_rate_msun_yr, velocity_km_s)` | dyn; divide by `L / c` (L in erg/s, c in cm/s) to compare with the radiation momentum | plain, `_with`, `_u`, `_propagate` |

The two profile functions have no `_propagate` form (the number of inputs is not fixed). In `_u` the derivatives of one output are combined for
all inputs before they are squared, because the percentiles share the inputs. An output whose percentile lies where the flux is 0 is `Unavailable`.
A shift within 2 standard deviations of 0 gives the warning `near_limit` in `outflow_max_velocity_km_s_u`.

```rust
use ricemath_agn::outflow::*;
use ricemath_agn::settings::GasMassLine;
let r = profile_velocities(&[-2.0, -1.0, 0.0, 1.0, 2.0], &[0.0, 1.0, 2.0, 1.0, 0.0]).unwrap();
assert!(r.v50_km_s.abs() < 1e-12);
let vmax = outflow_max_velocity_km_s(-500.0, 100.0).unwrap(); // 700 km/s
let mass = ionised_gas_mass_oiii_msun(1.0e44, 500.0, 0.0).unwrap(); // 0.8e8 Msun
let rate = mass_outflow_rate_msun_yr(mass, vmax, 1.0).unwrap();
let power = outflow_kinetic_power_erg_s(rate, vmax, 0.0).unwrap();
let mom = outflow_momentum_rate_dyn(rate, vmax).unwrap();
let _ = ionised_gas_mass_balmer_msun(GasMassLine::Hbeta, 1.0e43, 100.0).unwrap();
```

## Luminosity functions and estimators

Module `lf`. Luminosities are `log10` of erg/s (the name says so); magnitudes are in mag; volumes in Mpc^3; densities in Mpc^-3 per dex or per mag.
The functions convert no cosmology. The X-ray function is for a Hubble constant of 70 km/s/Mpc (the h70 of the paper); the caller computes
accessible volumes with a cosmology library. The coefficients of a set are treated as independent (the sources print no covariance), so the part of
the uncertainty from the coefficients can be too large; set their standard deviations to 0 to make them exact.

| Function | Result | Forms |
|---|---|---|
| `double_power_law_per_dex(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)` | `phi_star / (r^g1 + r^g2)`, `r = 10^(logL - logL*)`; `phi_star / 2` at the break | plain, `_u`, `_propagate` |
| `double_power_law_per_mag(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)` | the form per magnitude (`0.4 (alpha+1) d` in the exponents) | plain, `_u`, `_propagate` |
| `double_power_law_mag_parameters(phi_star_per_dex, gamma_1, gamma_2)` | `MagParameters`: `0.4 phi_star`, `-(g1+1)`, `-(g2+1)` | plain, `_u` |
| `bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift)` | Mpc^-3 dex^-1; Hopkins et al. 2007; `bolometric_lf` | plain, `_with`, `_u`, `_propagate` |
| `xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift)` | Mpc^-3 dex^-1 (h70); Ueda et al. 2014 LDDE; `xray_lf` | plain, `_with`, `_u`, `_propagate` |
| `one_over_va_density(&[Va], bin_width)` | `Uncertain`: `sum(1/Va)/w` and `sqrt(sum (1/Va)^2)/w` | only this form |
| `binned_density(count, nodes, &[V])` | `Uncertain`: `count / I` and `sqrt(count) / I`, `I` by the trapezoid rule | only this form |
| `irac_agn_selected(f_ch1, f_ch2, f_ch3, f_ch4)` | `bool`: the wedge of Donley et al. 2012; `irac_wedge` | plain, `_with` |

The X-ray function is continuous but its derivative is not at the two cut-off redshifts and at `log_luminosity_a1` and `log_luminosity_a2`. A seam within
2 standard deviations of an input gives the warning `near_limit` in `_u` and the gradient of the side with the larger standard deviation. A set whose first
cut-off redshift is above the second one at the given luminosity gives `Error::OutOfRange` for the argument `settings`.
An empty bin in `one_over_va_density` is an error (the estimator gives no error for it). `binned_density` with a count of 0 is an error: the density is then 0,
and an upper limit is the upper limit of the count divided by `I`. `sqrt(count)` is the Gaussian form of the Poisson error; for a small count divide the
limits of the count by `I`.

```rust
use ricemath_agn::lf::*;
let phi = bolometric_lf_per_dex_mpc3(46.0, 2.0).unwrap();      // Mpc^-3 dex^-1
let x = xray_lf_per_dex_mpc3(43.5, 1.0).unwrap();              // Mpc^-3 dex^-1 (h70)
let half = double_power_law_per_dex(44.0, 44.0, 1.0e-6, 0.5, 2.5).unwrap(); // 0.5e-6
let p = double_power_law_mag_parameters(1.0e-6, 0.5, 2.5).unwrap();
let bin = one_over_va_density(&[1.0e6, 2.0e6, 4.0e6], 0.5).unwrap();
let est = binned_density(25, &[43.0, 43.5], &[1.0e8, 1.0e8]).unwrap();
let agn = irac_agn_selected(1.0, 1.5, 2.5, 4.5).unwrap();
```

## Batch calls (module `batch`)

A batch call does the work of a plain function for each element of its slices and writes the results into a slice of the caller. Each result has the
same bits as the plain function. All slices have the same length. The calls allocate no memory. `batch_kernel()` names the kernels of the build (`"scalar"`).

| Batch call | Plain function of each element | Result slice |
|---|---|---|
| `virial_log_mass_msun_batch(&set, &line_width_km_s, &luminosity_erg_s, &mut out)` | `virial_log_mass_msun` | `f64`, log10 of solar masses |
| `single_epoch_log_mass_msun_batch(&settings, line, &line_width_km_s, &luminosity_erg_s, &mut out)` | `single_epoch_log_mass_msun_with` | `f64`, log10 of solar masses |
| `eddington_ratio_batch(&settings, &luminosity_bol_erg_s, &mass_msun, &mut out)` | `eddington_ratio_with` | `f64` |
| `bolometric_luminosity_continuum_erg_s_batch(&settings, band, &luminosity_erg_s, &mut out)` | `bolometric_luminosity_continuum_erg_s_with` | `f64`, erg/s |
| `nii_class_batch(&settings, &log_nii_ha, &log_oiii_hb, &mut out)` | `nii_class_with` | `Option<EmissionLineClass>` |
| `sii_class_batch(&settings, &log_sii_ha, &log_oiii_hb, &mut out)` | `sii_class_with` | `Option<EmissionLineClass>` |
| `oi_class_batch(&settings, &log_oi_ha, &log_oiii_hb, &mut out)` | `oi_class_with` | `Option<EmissionLineClass>` |
| `double_power_law_per_dex_batch(&log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2, &mut out)` | `double_power_law_per_dex` | `f64`, the unit of `phi_star` |
| `double_power_law_per_mag_batch(&absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta, &mut out)` | `double_power_law_per_mag` | `f64`, the unit of `phi_star_per_mag` |
| `bolometric_lf_per_dex_mpc3_batch(&settings, &log_luminosity_bol_erg_s, &redshift, &mut out)` | `bolometric_lf_per_dex_mpc3_with` | `f64`, Mpc^-3 dex^-1 |

Errors (`BatchError`): `Length { argument, expected, found }` when an input slice does not have the length of the result slice; nothing is written then.
`Element { index, error }` when the plain function gives an error for an element: that element is NaN (`None` for a class), each other element has its
value, and `index` is the first such element. Give `&Settings::DEFAULT` for the built-in settings. A batch call gives no standard deviation and no
warning: use the `_u` form of the plain function for those.

```rust
use ricemath_agn::Settings;
use ricemath_agn::batch::{BatchError, eddington_ratio_batch, single_epoch_log_mass_msun_batch};
use ricemath_agn::virial::BroadLine;
let s = Settings::DEFAULT;
let (fwhm, l5100, lbol) = ([4000.0, 2500.0, -1.0], [1.0e44, 3.0e45, 1.0e45], [9.0e44, 2.7e46, 9.0e45]);
let mut log_mass = [0.0; 3];
let r = single_epoch_log_mass_msun_batch(&s, BroadLine::HBeta, &fwhm, &l5100, &mut log_mass);
assert!(matches!(r, Err(BatchError::Element { index: 2, .. })) && log_mass[2].is_nan());
let mass = [1.0e8, 2.0e9, 5.0e8];
let mut ratio = [0.0; 3];
eddington_ratio_batch(&s, &lbol, &mass, &mut ratio).unwrap();
```

## Java

The Java package `com.ricemath.agn` has each function of this page as a static method of `Agn` with the same name and the same arguments; the table is in `java/README.md`.

## Excel

Each function of this page that takes numbers is an Excel function `RMAGN_<NAME>` (capitals), and the forms with an uncertainty are `RMAGN_<NAME>_U`. The inputs, units and results are the words of this page: see `excel-xll/README.md`.

## Perl

The package `Math::RiceMath::Agn` (`perl/`) has each function of this page with the same name. The forms `_with` and
`_u` are options of the call: `{ settings => $s }` and `{ std_dev => [...] }`. See `perl/README.md`.

## C#

C#: each function of this page is a method of the static class `Agn` in `csharp/` (`Agn.EddingtonRatio`, with the suffixes `U`, `Budget` and `Batch` for the other forms); see `csharp/README.md`.

## Excel (Office.js)

Each function of this page is in Excel as `RICEMATH.AGN.<NAME>` (upper case), and `RICEMATH.AGN.<NAME>_U` for the form with standard deviations. See `excel/README.md`.

## COBOL

The COBOL package has a paragraph for each function above (the name in upper case with hyphens, for example `RM-AGN-EDDINGTON-RATIO`), and the forms `-WITH`, `-U`, `-PROPAGATE` and `-BUDGET`. Each function with its inputs, units and result is in `cobol/README.md`.

## MATLAB and GNU Octave

Each function of this page that takes numbers has a file in the package `ricemath.agn` (`matlab/`), with the same name. See `matlab/README.md`.

## Go

The Go package (`go/README.md`) has each function above as an exported function with the name in `PascalCase` (for example `EddingtonLuminosityErgS`), the forms `U` and `Propagate`, and a `Settings` as the first argument where the function reads settings. The list with the Go inputs is in `go/README.md`.

## Ada

The Ada library has the functions of the modules `eddington`, `xray`, `lf`, `outflow`, `bolometric`, `diagnostics`, `radio`, `scaling` and `virial` (packages `Ricemath_Agn.Eddington`, `Ricemath_Agn.Xray`, `Ricemath_Agn.Lf`, `Ricemath_Agn.Outflow`, `Ricemath_Agn.Bolometric`, `Ricemath_Agn.Diagnostics`, `Ricemath_Agn.Radio`, `Ricemath_Agn.Scaling` and `Ricemath_Agn.Virial`, the name with capital letters, for example `Eddington_Ratio`) with the forms `_With`, `_U` and `_Propagate` (child packages `Forms`), and `_Budget` for the two thin-disc rates, the two planes, the cavity power, `Host_Log_Mass_Msun` and the virial functions with a set (the `Virial` package has all forms in one package). `Host_Log_Mass_Msun` and `Log_Cavity_Power_Erg_S` take the key of a set as a text. The array calls are not in Ada: use a loop. Each function with its inputs, units and result is in `ada/README.md`.

<!-- sources:begin -->

## Sources and methods

Written by `tools/bibliography.py --write`. See [bibliography](bibliography.md).

- `BolometricLf::by_key`: Sources: no published source. Method: `docs/methods/settings.md#BolometricLf::by_key`.
- `BolometricLf::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#BolometricLf::is_valid`.
- `ConstantCorrection::by_key`: Sources: no published source. Method: `docs/methods/settings.md#ConstantCorrection::by_key`.
- `ConstantCorrection::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#ConstantCorrection::is_valid`.
- `Constants::by_key`: Sources: no published source. Method: `docs/methods/settings.md#Constants::by_key`.
- `Constants::solar_mass`: Sources: no published source. Method: `docs/methods/settings.md#Constants::solar_mass`.
- `ContinuumCorrections::by_key`: Sources: no published source. Method: `docs/methods/settings.md#ContinuumCorrections::by_key`.
- `ContinuumCorrections::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#ContinuumCorrections::is_valid`.
- `DemarcationHyperbola::by_key`: Sources: no published source. Method: `docs/methods/settings.md#DemarcationHyperbola::by_key`.
- `DemarcationHyperbola::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#DemarcationHyperbola::is_valid`.
- `DemarcationLine::by_key`: Sources: no published source. Method: `docs/methods/settings.md#DemarcationLine::by_key`.
- `DemarcationLine::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#DemarcationLine::is_valid`.
- `DoubletDensity::by_key`: Sources: no published source. Method: `docs/methods/settings.md#DoubletDensity::by_key`.
- `DoubletDensity::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#DoubletDensity::is_valid`.
- `HostScaling::by_key`: Sources: no published source. Method: `docs/methods/settings.md#HostScaling::by_key`.
- `HostScaling::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#HostScaling::is_valid`.
- `IracWedge::by_key`: Sources: no published source. Method: `docs/methods/settings.md#IracWedge::by_key`.
- `IracWedge::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#IracWedge::is_valid`.
- `LddeLf::by_key`: Sources: no published source. Method: `docs/methods/settings.md#LddeLf::by_key`.
- `LddeLf::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#LddeLf::is_valid`.
- `LineGasMass::by_key`: Sources: no published source. Method: `docs/methods/settings.md#LineGasMass::by_key`.
- `LogLinearRelation::by_key`: Sources: no published source. Method: `docs/methods/settings.md#LogLinearRelation::by_key`.
- `LogLinearRelation::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#LogLinearRelation::is_valid`.
- `LogPlaneRelation::by_key`: Sources: no published source. Method: `docs/methods/settings.md#LogPlaneRelation::by_key`.
- `LogPlaneRelation::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#LogPlaneRelation::is_valid`.
- `LogPowerCorrection::by_key`: Sources: no published source. Method: `docs/methods/settings.md#LogPowerCorrection::by_key`.
- `LogPowerCorrection::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#LogPowerCorrection::is_valid`.
- `OiiiTemperature::by_key`: Sources: no published source. Method: `docs/methods/settings.md#OiiiTemperature::by_key`.
- `OiiiTemperature::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#OiiiTemperature::is_valid`.
- `PowerLawCorrection::by_key`: Sources: no published source. Method: `docs/methods/settings.md#PowerLawCorrection::by_key`.
- `PowerLawCorrection::is_valid`: Sources: no published source. Method: `docs/methods/settings.md#PowerLawCorrection::is_valid`.
- `RadiusLuminosity::by_key`: Sources: no published source. Method: `docs/methods/calibration.md#RadiusLuminosity::by_key`.
- `RadiusLuminosity::is_valid`: Sources: no published source. Method: `docs/methods/calibration.md#RadiusLuminosity::is_valid`.
- `Settings::apply_env_text`: Sources: no published source. Method: `docs/methods/config.md#Settings::apply_env_text`.
- `Settings::apply_env_var`: Sources: no published source. Method: `docs/methods/config.md#Settings::apply_env_var`.
- `Settings::apply_yaml`: Sources: no published source. Method: `docs/methods/config.md#Settings::apply_yaml`.
- `Settings::fingerprint`: Sources: no published source. Method: `docs/methods/config.md#Settings::fingerprint`.
- `Settings::from_yaml`: Sources: no published source. Method: `docs/methods/config.md#Settings::from_yaml`.
- `Settings::get`: Sources: no published source. Method: `docs/methods/settings.md#Settings::get`.
- `Settings::info`: Sources: no published source. Method: `docs/methods/settings.md#Settings::info`.
- `Settings::set`: Sources: no published source. Method: `docs/methods/settings.md#Settings::set`.
- `Settings::set_fraction`: Sources: no published source. Method: `docs/methods/settings.md#Settings::set_fraction`.
- `Settings::set_named`: Sources: no published source. Method: `docs/methods/settings.md#Settings::set_named`.
- `Settings::validate`: Sources: no published source. Method: `docs/methods/settings.md#Settings::validate`.
- `Settings::yaml`: Sources: no published source. Method: `docs/methods/config.md#Settings::yaml`.
- `ThinDiscRate::by_key`: Sources: no published source. Method: `docs/methods/settings.md#ThinDiscRate::by_key`.
- `VirialCalibration::by_key`: Sources: no published source. Method: `docs/methods/calibration.md#VirialCalibration::by_key`.
- `VirialCalibration::is_valid`: Sources: no published source. Method: `docs/methods/calibration.md#VirialCalibration::is_valid`.
- `accretion_rate_msun_yr`: Sources: no published source. Method: `docs/methods/eddington.md#accretion_rate_msun_yr`.
- `accretion_rate_msun_yr_propagate`: same method as `accretion_rate_msun_yr`.
- `accretion_rate_msun_yr_u`: same method as `accretion_rate_msun_yr`.
- `accretion_rate_msun_yr_with`: same method as `accretion_rate_msun_yr`.
- `alpha_ox`: Sources: no published source. Method: `docs/methods/bolometric.md#alpha_ox`.
- `alpha_ox_expected`: Sources: Just et al. 2007 (Eq. 3; read directly). Method: `docs/methods/bolometric.md#alpha_ox_expected`.
- `alpha_ox_expected_propagate`: same method as `alpha_ox_expected`.
- `alpha_ox_expected_u`: same method as `alpha_ox_expected`.
- `alpha_ox_expected_with`: same method as `alpha_ox_expected`.
- `alpha_ox_propagate`: same method as `alpha_ox`.
- `alpha_ox_u`: same method as `alpha_ox`.
- `alpha_ox_with`: same method as `alpha_ox`.
- `batch_kernel`: Sources: no published source. Method: `docs/methods/batch.md#batch_kernel`.
- `binned_density`: Sources: Page and Carrera 2000 (Eq. 5, 6; read directly). Method: `docs/methods/lf.md#binned_density`.
- `bolometric_lf_per_dex_mpc3`: Sources: Hopkins et al. 2007 (Sections 4, 5 (form); Table 3 (parameters); read directly). Method: `docs/methods/lf.md#bolometric_lf_per_dex_mpc3`.
- `bolometric_lf_per_dex_mpc3_batch`: same method as `bolometric_lf_per_dex_mpc3`.
- `bolometric_lf_per_dex_mpc3_propagate`: same method as `bolometric_lf_per_dex_mpc3`.
- `bolometric_lf_per_dex_mpc3_u`: same method as `bolometric_lf_per_dex_mpc3`.
- `bolometric_lf_per_dex_mpc3_with`: same method as `bolometric_lf_per_dex_mpc3`.
- `bolometric_luminosity_constant_erg_s`: Sources: Heckman et al. 2004 (Section 2.3.2; read directly). Method: `docs/methods/bolometric.md#bolometric_luminosity_constant_erg_s`.
- `bolometric_luminosity_constant_erg_s_budget`: same method as `bolometric_luminosity_constant_erg_s`.
- `bolometric_luminosity_constant_erg_s_propagate`: same method as `bolometric_luminosity_constant_erg_s`.
- `bolometric_luminosity_constant_erg_s_u`: same method as `bolometric_luminosity_constant_erg_s`.
- `bolometric_luminosity_continuum_erg_s`: Sources: Shen et al. 2011 (Section 4; read directly). Method: `docs/methods/bolometric.md#bolometric_luminosity_continuum_erg_s`.
- `bolometric_luminosity_continuum_erg_s_batch`: same method as `bolometric_luminosity_continuum_erg_s`.
- `bolometric_luminosity_continuum_erg_s_propagate`: same method as `bolometric_luminosity_continuum_erg_s`.
- `bolometric_luminosity_continuum_erg_s_u`: same method as `bolometric_luminosity_continuum_erg_s`.
- `bolometric_luminosity_continuum_erg_s_with`: same method as `bolometric_luminosity_continuum_erg_s`.
- `bolometric_luminosity_power_law_erg_s`: Sources: Netzer 2019 (Eq. 3, Table 1; read directly). Method: `docs/methods/bolometric.md#bolometric_luminosity_power_law_erg_s`.
- `bolometric_luminosity_power_law_erg_s_propagate`: same method as `bolometric_luminosity_power_law_erg_s`.
- `bolometric_luminosity_power_law_erg_s_u`: same method as `bolometric_luminosity_power_law_erg_s`.
- `bolometric_luminosity_xray_erg_s`: Sources: Duras et al. 2020 (Table 1, Eq. 3; read directly). Method: `docs/methods/bolometric.md#bolometric_luminosity_xray_erg_s`.
- `bolometric_luminosity_xray_erg_s_budget`: same method as `bolometric_luminosity_xray_erg_s`.
- `bolometric_luminosity_xray_erg_s_propagate`: same method as `bolometric_luminosity_xray_erg_s`.
- `bolometric_luminosity_xray_erg_s_u`: same method as `bolometric_luminosity_xray_erg_s`.
- `bolometric_luminosity_xray_erg_s_with`: same method as `bolometric_luminosity_xray_erg_s`.
- `combined_class`: Sources: Kewley et al. 2006 (Section 3.1, Eq. 1-5; read directly). Method: `docs/methods/diagnostics.md#combined_class`.
- `combined_class_with`: same method as `combined_class`.
- `demarcation_excess_dex`: Sources: no published source. Method: `docs/methods/diagnostics.md#demarcation_excess_dex`.
- `demarcation_excess_dex_propagate`: same method as `demarcation_excess_dex`.
- `demarcation_excess_dex_u`: same method as `demarcation_excess_dex`.
- `demarcation_log_ratio`: Sources: Kewley et al. 2001 (Eq. 5, 6, 7; read directly); Kauffmann 2003 (Eq. 1; read directly); Schawinski 2007 (Eq. 1; read directly); Kewley et al. 2006 (Eq. 8-11; read directly). Method: `docs/methods/diagnostics.md#demarcation_log_ratio`.
- `demarcation_log_ratio_propagate`: same method as `demarcation_log_ratio`.
- `demarcation_log_ratio_u`: same method as `demarcation_log_ratio`.
- `double_power_law_mag_parameters`: Sources: no published source. Method: `docs/methods/lf.md#double_power_law_mag_parameters`.
- `double_power_law_mag_parameters_u`: same method as `double_power_law_mag_parameters`.
- `double_power_law_per_dex`: Sources: Shen et al. 2020 (missing; not read). Method: `docs/methods/lf.md#double_power_law_per_dex`.
- `double_power_law_per_dex_batch`: same method as `double_power_law_per_dex`.
- `double_power_law_per_dex_propagate`: same method as `double_power_law_per_dex`.
- `double_power_law_per_dex_u`: same method as `double_power_law_per_dex`.
- `double_power_law_per_mag`: Sources: Shen et al. 2020 (missing; not read). Method: `docs/methods/lf.md#double_power_law_per_mag`.
- `double_power_law_per_mag_batch`: same method as `double_power_law_per_mag`.
- `double_power_law_per_mag_propagate`: same method as `double_power_law_per_mag`.
- `double_power_law_per_mag_u`: same method as `double_power_law_per_mag`.
- `eddington_accretion_rate_msun_yr`: Sources: no published source. Method: `docs/methods/eddington.md#eddington_accretion_rate_msun_yr`.
- `eddington_accretion_rate_msun_yr_propagate`: same method as `eddington_accretion_rate_msun_yr`.
- `eddington_accretion_rate_msun_yr_u`: same method as `eddington_accretion_rate_msun_yr`.
- `eddington_accretion_rate_msun_yr_with`: same method as `eddington_accretion_rate_msun_yr`.
- `eddington_luminosity_erg_s`: Sources: no published source. Method: `docs/methods/eddington.md#eddington_luminosity_erg_s`.
- `eddington_luminosity_erg_s_propagate`: same method as `eddington_luminosity_erg_s`.
- `eddington_luminosity_erg_s_u`: same method as `eddington_luminosity_erg_s`.
- `eddington_luminosity_erg_s_with`: same method as `eddington_luminosity_erg_s`.
- `eddington_luminosity_opacity_erg_s`: Sources: no published source. Method: `docs/methods/eddington.md#eddington_luminosity_opacity_erg_s`.
- `eddington_luminosity_opacity_erg_s_propagate`: same method as `eddington_luminosity_opacity_erg_s`.
- `eddington_luminosity_opacity_erg_s_u`: same method as `eddington_luminosity_opacity_erg_s`.
- `eddington_luminosity_opacity_erg_s_with`: same method as `eddington_luminosity_opacity_erg_s`.
- `eddington_ratio`: Sources: no published source. Method: `docs/methods/eddington.md#eddington_ratio`.
- `eddington_ratio_batch`: same method as `eddington_ratio`.
- `eddington_ratio_propagate`: same method as `eddington_ratio`.
- `eddington_ratio_u`: same method as `eddington_ratio`.
- `eddington_ratio_with`: same method as `eddington_ratio`.
- `electron_density_cm3`: Sources: Sanders 2016 (Eq. 6, Table 1; read directly). Method: `docs/methods/diagnostics.md#electron_density_cm3`.
- `electron_density_cm3_propagate`: same method as `electron_density_cm3`.
- `electron_density_cm3_u`: same method as `electron_density_cm3`.
- `electron_density_cm3_with`: same method as `electron_density_cm3`.
- `electron_scattering_opacity_cm2_g`: Sources: no published source. Method: `docs/methods/eddington.md#electron_scattering_opacity_cm2_g`.
- `electron_scattering_opacity_cm2_g_propagate`: same method as `electron_scattering_opacity_cm2_g`.
- `electron_scattering_opacity_cm2_g_u`: same method as `electron_scattering_opacity_cm2_g`.
- `electron_scattering_opacity_cm2_g_with`: same method as `electron_scattering_opacity_cm2_g`.
- `electron_temperature_oiii_k`: Sources: Proxauf et al. 2014 (Eq. 1; read directly). Method: `docs/methods/diagnostics.md#electron_temperature_oiii_k`.
- `electron_temperature_oiii_k_propagate`: same method as `electron_temperature_oiii_k`.
- `electron_temperature_oiii_k_u`: same method as `electron_temperature_oiii_k`.
- `electron_temperature_oiii_k_with`: same method as `electron_temperature_oiii_k`.
- `force_scalar_kernel`: Sources: no published source. Method: `docs/methods/batch.md#force_scalar_kernel`.
- `fraction`: Sources: no published source. Method: `docs/methods/exact.md#fraction`.
- `hbeta_log_radius_light_days`: Sources: no published source. Method: `docs/methods/virial.md#hbeta_log_radius_light_days`.
- `hbeta_log_radius_light_days_budget`: same method as `hbeta_log_radius_light_days`.
- `hbeta_log_radius_light_days_propagate`: same method as `hbeta_log_radius_light_days`.
- `hbeta_log_radius_light_days_u`: same method as `hbeta_log_radius_light_days`.
- `hbeta_log_radius_light_days_with`: same method as `hbeta_log_radius_light_days`.
- `host_log_mass_msun`: Sources: no published source. Method: `docs/methods/scaling.md#host_log_mass_msun`.
- `host_log_mass_msun_budget`: same method as `host_log_mass_msun`.
- `host_log_mass_msun_propagate`: same method as `host_log_mass_msun`.
- `host_log_mass_msun_u`: same method as `host_log_mass_msun`.
- `irac_agn_selected`: Sources: Donley et al. 2012 (Eq. 1, 2; read directly). Method: `docs/methods/lf.md#irac_agn_selected`.
- `irac_agn_selected_with`: same method as `irac_agn_selected`.
- `linear_from_log10`: Sources: no published source. Method: `docs/methods/uncertain.md#linear_from_log10`.
- `log10_from_linear`: Sources: no published source. Method: `docs/methods/uncertain.md#log10_from_linear`.
- `log_cavity_power_erg_s`: Sources: Cavagnolo et al. 2010 (Eq. 1, 2; read directly). Method: `docs/methods/radio.md#log_cavity_power_erg_s`.
- `log_cavity_power_erg_s_budget`: same method as `log_cavity_power_erg_s`.
- `log_cavity_power_erg_s_propagate`: same method as `log_cavity_power_erg_s`.
- `log_cavity_power_erg_s_u`: same method as `log_cavity_power_erg_s`.
- `log_luminosity_2_10_kev_from_mir_erg_s`: Sources: Asmus et al. 2015 (Eq. 2; read directly). Method: `docs/methods/xray.md#log_luminosity_2_10_kev_from_mir_erg_s`.
- `log_luminosity_2_10_kev_from_mir_erg_s_propagate`: same method as `log_luminosity_2_10_kev_from_mir_erg_s`.
- `log_luminosity_2_10_kev_from_mir_erg_s_u`: same method as `log_luminosity_2_10_kev_from_mir_erg_s`.
- `log_luminosity_2_10_kev_from_mir_erg_s_with`: same method as `log_luminosity_2_10_kev_from_mir_erg_s`.
- `log_luminosity_2_kev_erg_s_hz`: Sources: Lusso and Risaliti 2016 (Table 4; read directly). Method: `docs/methods/bolometric.md#log_luminosity_2_kev_erg_s_hz`.
- `log_luminosity_2_kev_erg_s_hz_budget`: same method as `log_luminosity_2_kev_erg_s_hz`.
- `log_luminosity_2_kev_erg_s_hz_propagate`: same method as `log_luminosity_2_kev_erg_s_hz`.
- `log_luminosity_2_kev_erg_s_hz_u`: same method as `log_luminosity_2_kev_erg_s_hz`.
- `log_luminosity_2_kev_erg_s_hz_with`: same method as `log_luminosity_2_kev_erg_s_hz`.
- `log_mass_msun_from_bulge_luminosity_k`: Sources: no published source. Method: `docs/methods/scaling.md#log_mass_msun_from_bulge_luminosity_k`.
- `log_mass_msun_from_bulge_luminosity_v`: Sources: no published source. Method: `docs/methods/scaling.md#log_mass_msun_from_bulge_luminosity_v`.
- `log_mass_msun_from_bulge_mass`: Sources: no published source. Method: `docs/methods/scaling.md#log_mass_msun_from_bulge_mass`.
- `log_mass_msun_from_fundamental_plane`: Sources: Gültekin et al. 2019 (Eq. 8; read directly). Method: `docs/methods/radio.md#log_mass_msun_from_fundamental_plane`.
- `log_mass_msun_from_fundamental_plane_budget`: same method as `log_mass_msun_from_fundamental_plane`.
- `log_mass_msun_from_fundamental_plane_propagate`: same method as `log_mass_msun_from_fundamental_plane`.
- `log_mass_msun_from_fundamental_plane_u`: same method as `log_mass_msun_from_fundamental_plane`.
- `log_mass_msun_from_fundamental_plane_with`: same method as `log_mass_msun_from_fundamental_plane`.
- `log_mass_msun_from_stellar_mass`: Sources: no published source. Method: `docs/methods/scaling.md#log_mass_msun_from_stellar_mass`.
- `log_mass_msun_from_velocity_dispersion`: Sources: no published source. Method: `docs/methods/scaling.md#log_mass_msun_from_velocity_dispersion`.
- `log_radio_core_luminosity_erg_s`: Sources: Merloni et al. 2003 (Eq. 5; read directly). Method: `docs/methods/radio.md#log_radio_core_luminosity_erg_s`.
- `log_radio_core_luminosity_erg_s_budget`: same method as `log_radio_core_luminosity_erg_s`.
- `log_radio_core_luminosity_erg_s_propagate`: same method as `log_radio_core_luminosity_erg_s`.
- `log_radio_core_luminosity_erg_s_u`: same method as `log_radio_core_luminosity_erg_s`.
- `log_radio_core_luminosity_erg_s_with`: same method as `log_radio_core_luminosity_erg_s`.
- `mass_after_growth_msun`: Sources: no published source. Method: `docs/methods/eddington.md#mass_after_growth_msun`.
- `mass_after_growth_msun_propagate`: same method as `mass_after_growth_msun`.
- `mass_after_growth_msun_u`: same method as `mass_after_growth_msun`.
- `mass_after_growth_msun_with`: same method as `mass_after_growth_msun`.
- `named_set_value`: Sources: no published source. Method: `docs/methods/settings.md#named_set_value`.
- `nii_class`: Sources: Kauffmann 2003 (Eq. 1; read directly); Kewley et al. 2001 (Eq. 5; read directly); Schawinski 2007 (Eq. 1; read directly). Method: `docs/methods/diagnostics.md#nii_class`.
- `nii_class_batch`: same method as `nii_class`.
- `nii_class_with`: same method as `nii_class`.
- `oi_class`: Sources: Kewley et al. 2001 (Eq. 7; read directly); Kewley et al. 2006 (Eq. 8-11; read directly). Method: `docs/methods/diagnostics.md#oi_class`.
- `oi_class_batch`: same method as `oi_class`.
- `oi_class_with`: same method as `oi_class`.
- `one_over_va_density`: Sources: Page and Carrera 2000 (Section 2.2, Eq. 7; read directly). Method: `docs/methods/lf.md#one_over_va_density`.
- `outflow_kinetic_power_erg_s`: Sources: no published source. Method: `docs/methods/outflow.md#outflow_kinetic_power_erg_s`.
- `outflow_kinetic_power_erg_s_propagate`: same method as `outflow_kinetic_power_erg_s`.
- `outflow_kinetic_power_erg_s_u`: same method as `outflow_kinetic_power_erg_s`.
- `outflow_kinetic_power_erg_s_with`: same method as `outflow_kinetic_power_erg_s`.
- `outflow_momentum_rate_dyn`: Sources: no published source. Method: `docs/methods/outflow.md#outflow_momentum_rate_dyn`.
- `outflow_momentum_rate_dyn_propagate`: same method as `outflow_momentum_rate_dyn`.
- `outflow_momentum_rate_dyn_u`: same method as `outflow_momentum_rate_dyn`.
- `outflow_momentum_rate_dyn_with`: same method as `outflow_momentum_rate_dyn`.
- `power_law_band_ratio`: Sources: no published source. Method: `docs/methods/xray.md#power_law_band_ratio`.
- `power_law_band_ratio_propagate`: same method as `power_law_band_ratio`.
- `power_law_band_ratio_u`: same method as `power_law_band_ratio`.
- `radio_loudness`: Sources: Jiang et al. 2007 (missing; not read). Method: `docs/methods/radio.md#radio_loudness`.
- `radio_loudness_propagate`: same method as `radio_loudness`.
- `radio_loudness_u`: same method as `radio_loudness`.
- `radio_loudness_with`: same method as `radio_loudness`.
- `radio_luminosity_w_hz`: Sources: no published source. Method: `docs/methods/radio.md#radio_luminosity_w_hz`.
- `radio_luminosity_w_hz_propagate`: same method as `radio_luminosity_w_hz`.
- `radio_luminosity_w_hz_u`: same method as `radio_luminosity_w_hz`.
- `radio_luminosity_w_hz_with`: same method as `radio_luminosity_w_hz`.
- `radius_luminosity_log_radius_light_days`: Sources: no published source. Method: `docs/methods/virial.md#radius_luminosity_log_radius_light_days`.
- `radius_luminosity_log_radius_light_days_budget`: same method as `radius_luminosity_log_radius_light_days`.
- `radius_luminosity_log_radius_light_days_propagate`: same method as `radius_luminosity_log_radius_light_days`.
- `radius_luminosity_log_radius_light_days_u`: same method as `radius_luminosity_log_radius_light_days`.
- `rest_frame_lag_days`: Sources: no published source. Method: `docs/methods/virial.md#rest_frame_lag_days`.
- `rest_frame_lag_days_propagate`: same method as `rest_frame_lag_days`.
- `rest_frame_lag_days_u`: same method as `rest_frame_lag_days`.
- `reverberation_log_mass_msun`: Sources: Woo et al. 2015 (missing; not read). Method: `docs/methods/virial.md#reverberation_log_mass_msun`.
- `reverberation_log_mass_msun_propagate`: same method as `reverberation_log_mass_msun`.
- `reverberation_log_mass_msun_u`: same method as `reverberation_log_mass_msun`.
- `reverberation_log_mass_msun_with`: same method as `reverberation_log_mass_msun`.
- `salpeter_time_yr`: Sources: no published source. Method: `docs/methods/eddington.md#salpeter_time_yr`.
- `salpeter_time_yr_propagate`: same method as `salpeter_time_yr`.
- `salpeter_time_yr_u`: same method as `salpeter_time_yr`.
- `salpeter_time_yr_with`: same method as `salpeter_time_yr`.
- `sii_class`: Sources: Kewley et al. 2001 (Eq. 6; read directly); Kewley et al. 2006 (Eq. 10 (scheme); read directly). Method: `docs/methods/diagnostics.md#sii_class`.
- `sii_class_batch`: same method as `sii_class`.
- `sii_class_with`: same method as `sii_class`.
- `single_epoch_log_mass_msun`: Sources: no published source. Method: `docs/methods/virial.md#single_epoch_log_mass_msun`.
- `single_epoch_log_mass_msun_batch`: same method as `single_epoch_log_mass_msun`.
- `single_epoch_log_mass_msun_budget`: same method as `single_epoch_log_mass_msun`.
- `single_epoch_log_mass_msun_propagate`: same method as `single_epoch_log_mass_msun`.
- `single_epoch_log_mass_msun_u`: same method as `single_epoch_log_mass_msun`.
- `single_epoch_log_mass_msun_with`: same method as `single_epoch_log_mass_msun`.
- `sphere_of_influence_angle_arcsec`: Sources: no published source. Method: `docs/methods/scaling.md#sphere_of_influence_angle_arcsec`.
- `sphere_of_influence_angle_arcsec_propagate`: same method as `sphere_of_influence_angle_arcsec`.
- `sphere_of_influence_angle_arcsec_u`: same method as `sphere_of_influence_angle_arcsec`.
- `sphere_of_influence_angle_arcsec_with`: same method as `sphere_of_influence_angle_arcsec`.
- `sphere_of_influence_radius_pc`: Sources: no published source. Method: `docs/methods/scaling.md#sphere_of_influence_radius_pc`.
- `sphere_of_influence_radius_pc_propagate`: same method as `sphere_of_influence_radius_pc`.
- `sphere_of_influence_radius_pc_u`: same method as `sphere_of_influence_radius_pc`.
- `sphere_of_influence_radius_pc_with`: same method as `sphere_of_influence_radius_pc`.
- `virial_log_mass_msun`: Sources: no published source. Method: `docs/methods/virial.md#virial_log_mass_msun`.
- `virial_log_mass_msun_batch`: same method as `virial_log_mass_msun`.
- `virial_log_mass_msun_budget`: same method as `virial_log_mass_msun`.
- `virial_log_mass_msun_propagate`: same method as `virial_log_mass_msun`.
- `virial_log_mass_msun_u`: same method as `virial_log_mass_msun`.
- `virial_product_msun`: Sources: no published source. Method: `docs/methods/virial.md#virial_product_msun`.
- `virial_product_msun_propagate`: same method as `virial_product_msun`.
- `virial_product_msun_u`: same method as `virial_product_msun`.
- `virial_product_msun_with`: same method as `virial_product_msun`.
- `xray_bolometric_correction`: Sources: Duras et al. 2020 (Table 1, Eq. 2; read directly). Method: `docs/methods/bolometric.md#xray_bolometric_correction`.
- `xray_bolometric_correction_budget`: same method as `xray_bolometric_correction`.
- `xray_bolometric_correction_propagate`: same method as `xray_bolometric_correction`.
- `xray_bolometric_correction_u`: same method as `xray_bolometric_correction`.
- `xray_bolometric_correction_with`: same method as `xray_bolometric_correction`.
- `xray_lf_per_dex_mpc3`: Sources: Ueda et al. 2014 (Eq. 14-19, Eq. 16; Table 4; read directly). Method: `docs/methods/lf.md#xray_lf_per_dex_mpc3`.
- `xray_lf_per_dex_mpc3_propagate`: same method as `xray_lf_per_dex_mpc3`.
- `xray_lf_per_dex_mpc3_u`: same method as `xray_lf_per_dex_mpc3`.
- `xray_lf_per_dex_mpc3_with`: same method as `xray_lf_per_dex_mpc3`.
- `xray_luminosity_erg_s`: Sources: no published source. Method: `docs/methods/xray.md#xray_luminosity_erg_s`.
- `xray_luminosity_erg_s_propagate`: same method as `xray_luminosity_erg_s`.
- `xray_luminosity_erg_s_u`: same method as `xray_luminosity_erg_s`.
- `xray_luminosity_erg_s_with`: same method as `xray_luminosity_erg_s`.

<!-- sources:end -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
