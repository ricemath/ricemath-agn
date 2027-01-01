<!-- user-page -->
# ricemath-agn for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)


`ricemath-agn` has the formulas of AGN astrophysics: the Eddington limit, bolometric corrections, black hole
masses from the virial method, host galaxy relations, line diagnostics, outflows, luminosity functions, and X-ray
and radio relations. The Go package `agn` has the same functions, settings and errors as the Rust crate. It uses
the Go standard library only. It has no memory or file access of its own: it reads no file and no environment.

## Install

The package is not in a registry. Use the source folder `go/` of this repository. In your own module, add
these two lines to `go.mod` (change the path to your copy of the repository) and then import the package:

```
require ricemath.com/agn v0.0.0
replace ricemath.com/agn => ../ricemath-agn/go
```

Go 1.24 or later is needed. To test the package, run `go test -race ./...` in the folder `go/`.

## Example

The call below gives the Eddington luminosity of a black hole of 10^8 solar masses, first without and then with a
standard deviation of 10^7 solar masses.

<!-- example:begin -->
```go
package main

import (
	"fmt"

	agn "ricemath.com/agn"
)

func main() {
	s := agn.DefaultSettings()
	l, err := agn.EddingtonLuminosityErgS(s, 1e8)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("plain: %.4e erg/s\n", l)
	r, err := agn.EddingtonLuminosityErgSU(s, agn.Measured{Value: 1e8, StdDev: 1e7})
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("uncertain: %.4e +/- %.4e erg/s\n", r.Value, r.StdDev)
	_, err = agn.EddingtonLuminosityErgS(s, -1)
	fmt.Println("bad input:", err)
}
```

Output:

```text
plain: 1.2571e+46 erg/s
uncertain: 1.2571e+46 +/- 1.2571e+45 erg/s
bad input: argument `mass_msun` is outside its range
```
<!-- example:end -->

## Errors

A function returns `(result, error)`. It never stops the program. The error is a `*agn.Error` with a `Kind` and
the name of the argument (`Argument`). The kinds are `KindOutOfRange` (an argument is outside its range),
`KindNotFinite` (the result is not finite), `KindBadStdDev` (a standard deviation is negative, infinite or NaN) and
`KindBadCorrelation` (the correlation matrix is refused). Use `errors.Is(err, agn.ErrOutOfRange)` to test the kind,
and `errors.As` to read the argument name. Settings text that is wrong gives a `*agn.ConfigError`.

## Uncertainty

Each function has the plain form, a `U` form and a `Propagate` form. The `U` form takes a `Measured` (a `Value` and
a `StdDev`) for each input and gives an `Uncertain`: the result, its standard deviation, and a `Warning` that is
nil or has the kind `near_limit` or `outside_calibration` and the name of the input. The `Propagate` form takes the
values, the standard deviations and a correlation matrix (nil for inputs that do not depend on each other). It
gives a `Propagated`: the `Output` and the `Gradient` over the inputs. The plain form gives no warning.

## Settings

A number that a paper measured, fitted or chose is a field of `Settings`, not a number in a function. A function
with settings takes a `Settings` as its first argument. Where the Rust crate has `name` and `name_with`, Go has one
function: give `agn.DefaultSettings()` for the defaults. A `Settings` has these methods:

- `Get(key)` and `Set(key, Value)` read and change a number (a `Value` has `V` and `SD`).
- `Selected(field)` and `SetNamed(field, setKey)` read and choose a calibration set.
- `ApplyYAML(text)`, `ApplyEnvText(text)` and `ApplyEnvVar(name, value)` change settings from text. The package
  reads no file and no environment: you give the text.
- `YAML()` writes the settings as text; `FromYAML(text)` reads them. `Clone()` and `Equal(other)` copy and compare.
- `agn.Describe()` lists each field with its default, range, unit and source.

`agn.SetDefault(s)` and `agn.Default()` set and read the settings that a program uses when it has no other. The
fields and calibration sets are the same as in the other languages: see `docs/pages/settings.md` and
`docs/pages/calibrations.md`.

## Functions

Arguments in `snake_case` in `docs/pages/functions.md` are camelCase in Go. A unit is in the name of the argument
(`massMsun`, `luminosityErgS`, `velocityKmS`). An argument with no unit in its name is in SI units or has no
dimension. A name with `log` is the base-10 logarithm of the quantity.

<!-- functions:begin -->

| Go function | Result and unit | Valid range |
|---|---|---|
| `AccretionRateMsunYr(s Settings, luminosityBolErgS float64)` Also `AccretionRateMsunYrU`, `AccretionRateMsunYrPropagate`. | `L / (eta c^2)`; the hole grows by `(1 - eta)` times this | L above 0 |
| `AlphaOx(s Settings, luminosity2500ErgSHz, luminosity2KevErgSHz float64)` Also `AlphaOxU`, `AlphaOxPropagate`. | `log10(L_2keV / L_2500) / log10(nu_2keV / nu_2500)` | both above 0 |
| `AlphaOxExpected(s Settings, logLuminosity2500ErgSHz float64)` Also `AlphaOxExpectedU`, `AlphaOxExpectedPropagate`. | the same form with the field `alpha_ox_luv` (the sign of `alpha_ox`) | argument finite |
| `BinnedDensity(count uint64, nodes, accessibleVolumesMpc3 []float64)` | `Uncertain`: `count / I` and `sqrt(count) / I`, `I` by the trapezoid rule | only this form |
| `BolometricLfPerDexMpc3(s Settings, logLuminosityBolErgS, redshift float64)` Also `BolometricLfPerDexMpc3U`, `BolometricLfPerDexMpc3Propagate`. | Mpc^-3 dex^-1; Hopkins et al. 2007; `bolometric_lf` | plain, `_with`, `_u`, `_propagate` |
| `BolometricLfPerDexMpc3Batch(s Settings, logLuminosityBolErgS, redshift, out []float64)` | `bolometric_lf_per_dex_mpc3_with` | `f64`, Mpc^-3 dex^-1 |
| `BolometricLuminosityConstantErgS(set ConstantCorrection, luminosityErgS float64)` Also `BolometricLuminosityConstantErgSU`, `BolometricLuminosityConstantErgSPropagate`. | `factor * L` (erg/s) | `L` finite and above 0 |
| `BolometricLuminosityContinuumErgS(s Settings, band ContinuumBand, luminosityErgS float64)` Also `BolometricLuminosityContinuumErgSU`, `BolometricLuminosityContinuumErgSPropagate`. | `factor(band) * L` (erg/s); `band` is `ContinuumBand` | `L` finite and above 0 |
| `BolometricLuminosityContinuumErgSBatch(s Settings, band ContinuumBand, luminosityErgS, out []float64)` | `bolometric_luminosity_continuum_erg_s_with` | `f64`, erg/s |
| `BolometricLuminosityPowerLawErgS(set PowerLawCorrection, luminosityErgS float64)` Also `BolometricLuminosityPowerLawErgSU`, `BolometricLuminosityPowerLawErgSPropagate`. | `coefficient (L / reference)^exponent L` (erg/s) | `L` finite and above 0 |
| `BolometricLuminosityXrayErgS(s Settings, luminosity210KevErgS float64)` Also `BolometricLuminosityXrayErgSU`, `BolometricLuminosityXrayErgSPropagate`. | `K(L) L` (erg/s) | `L` above `L_sun` |
| `CombinedClass(s Settings, logNiiHa, logSiiHa, logOiHa, logOiiiHb float64)` | `EmissionLineClass` (also `Ambiguous`) | plain, `_with` |
| `DemarcationExcessDex(curve Demarcation, logX, logY float64)` Also `DemarcationExcessDexU`, `DemarcationExcessDexPropagate`. | `log_y` minus the curve (dex); vertical distance, not the shortest one | plain, `_u`, `_propagate` |
| `DemarcationLogRatio(curve Demarcation, logX float64)` Also `DemarcationLogRatioU`, `DemarcationLogRatioPropagate`. | y of the curve (dex); error at or on the right of the pole | plain, `_u`, `_propagate` |
| `DoublePowerLawMagParameters(phiStarPerDex, gamma1, gamma2 float64)` | `MagParameters`: `0.4 phi_star`, `-(g1+1)`, `-(g2+1)` | plain, `_u` |
| `DoublePowerLawPerDex(logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2 float64)` Also `DoublePowerLawPerDexU`, `DoublePowerLawPerDexPropagate`. | `phi_star / (r^g1 + r^g2)`, `r = 10^(logL - logL*)`; `phi_star / 2` at the break | plain, `_u`, `_propagate` |
| `DoublePowerLawPerDexBatch(logLuminosity []float64, logLuminosityStar, phiStar, gamma1, gamma2 float64, out []float64)` | `double_power_law_per_dex` | `f64`, the unit of `phi_star` |
| `DoublePowerLawPerMag(absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta float64)` Also `DoublePowerLawPerMagU`, `DoublePowerLawPerMagPropagate`. | the form per magnitude (`0.4 (alpha+1) d` in the exponents) | plain, `_u`, `_propagate` |
| `DoublePowerLawPerMagBatch(absoluteMagnitude []float64, magnitudeStar, phiStarPerMag, alpha, beta float64, out []float64)` | `double_power_law_per_mag` | `f64`, the unit of `phi_star_per_mag` |
| `EddingtonAccretionRateMsunYr(s Settings, massMsun float64)` Also `EddingtonAccretionRateMsunYrU`, `EddingtonAccretionRateMsunYrPropagate`. | Eddington luminosity `/ (k c^2)` | mass above 0 |
| `EddingtonLuminosityErgS(s Settings, massMsun float64)` Also `EddingtonLuminosityErgSU`, `EddingtonLuminosityErgSPropagate`. | `4 pi G M m_p c mu_e / sigma_T` | mass above 0 |
| `EddingtonLuminosityOpacityErgS(s Settings, massMsun, opacityCm2G float64)` Also `EddingtonLuminosityOpacityErgSU`, `EddingtonLuminosityOpacityErgSPropagate`. | `4 pi G M c / kappa` | both above 0 |
| `EddingtonRatio(s Settings, luminosityBolErgS, massMsun float64)` Also `EddingtonRatioU`, `EddingtonRatioPropagate`. | L divided by the Eddington luminosity | both above 0 |
| `EddingtonRatioBatch(s Settings, luminosityBolErgS, massMsun, out []float64)` | `eddington_ratio_with` | `f64` |
| `ElectronDensityCm3(s Settings, doublet DensityDoublet, ratio float64)` Also `ElectronDensityCm3U`, `ElectronDensityCm3Propagate`. | cm^-3; linear ratio 6716/6731 or 3729/3726 | plain, `_with`, `_u`, `_propagate` |
| `ElectronScatteringOpacityCm2G(s Settings, hydrogenMassFraction float64)` Also `ElectronScatteringOpacityCm2GU`, `ElectronScatteringOpacityCm2GPropagate`. | `sigma_T (1 + X) / (2 m_u)` | X from 0 to 1 |
| `ElectronTemperatureOiiiK(s Settings, ratio float64)` Also `ElectronTemperatureOiiiKU`, `ElectronTemperatureOiiiKPropagate`. | K; linear ratio (4959+5007)/4363 | plain, `_with`, `_u`, `_propagate` |
| `GaussianSumVelocities(components []GaussianComponent)` Also `GaussianSumVelocitiesU`. | the same from a sum of Gaussians (`flux`, `velocity_km_s`, `sigma_km_s`) | plain, `_u` |
| `HbetaLogRadiusLightDays(s Settings, luminosity5100ErgS float64)` Also `HbetaLogRadiusLightDaysU`, `HbetaLogRadiusLightDaysPropagate`. | the same with `Settings::radius_luminosity_hbeta` | L > 0 |
| `HostLogMassMsun(set Relation, hostProperty float64)` Also `HostLogMassMsunU`, `HostLogMassMsunPropagate`. | log10 mass from the set of the caller (`_u`, `_propagate`, `_budget`; no `_with`) | x > 0 |
| `IonisedGasMassBalmerMsun(s Settings, line GasMassLine, luminosityErgS, densityCm3 float64)` Also `IonisedGasMassBalmerMsunU`, `IonisedGasMassBalmerMsunPropagate`. | Msun; `Hbeta` or `Halpha` (`Oiii5007` is an error: use the next function) | plain, `_with`, `_u`, `_propagate` |
| `IonisedGasMassOiiiMsun(s Settings, luminosityErgS, densityCm3, logOxygenToSolar float64)` Also `IonisedGasMassOiiiMsunU`, `IonisedGasMassOiiiMsunPropagate`. | Msun; `log_oxygen_to_solar` is log10 of the oxygen abundance in solar units (0: solar) | plain, `_with`, `_u`, `_propagate` |
| `IracAgnSelected(s Settings, fluxDensityCh1, fluxDensityCh2, fluxDensityCh3, fluxDensityCh4 float64)` | `bool`: the wedge of Donley et al. 2012; `irac_wedge` | plain, `_with` |
| `LogCavityPowerErgS(set Relation, logRadioLuminosityErgS float64)` Also `LogCavityPowerErgSU`, `LogCavityPowerErgSPropagate`. | mechanical power from a `LogLinearRelation`; reads no setting (no `_with`; the other forms take the set first) | log10 erg/s |
| `LogLuminosity210KevFromMirErgS(s Settings, logLuminosity12umErgS float64)` Also `LogLuminosity210KevFromMirErgSU`, `LogLuminosity210KevFromMirErgSPropagate`. | field `xray_mir` (`asmus15_x_from_mir`); log10 of nuclear `nu L_nu` at 12 um in, log10 of intrinsic 2-10 keV luminosity out | log10 erg/s |
| `LogLuminosity2KevErgSHz(s Settings, logLuminosity2500ErgSHz float64)` Also `LogLuminosity2KevErgSHzU`, `LogLuminosity2KevErgSHzPropagate`. | `y = ry + intercept + slope (x - rx)` of the field `lx_luv` (log10 of erg/s/Hz) | argument finite |
| `LogMassMsunFromBulgeLuminosityK(s Settings, x float64)` Also `LogMassMsunFromBulgeLuminosityKU`, `LogMassMsunFromBulgeLuminosityKPropagate`. | the same with `Settings::scaling_bulge_luminosity_k` (default `kh13_mlk`) | luminosity_k_lsun > 0 |
| `LogMassMsunFromBulgeLuminosityV(s Settings, x float64)` Also `LogMassMsunFromBulgeLuminosityVU`, `LogMassMsunFromBulgeLuminosityVPropagate`. | the same with `Settings::scaling_bulge_luminosity_v` (default `mm13_ml_early`) | luminosity_v_lsun > 0 |
| `LogMassMsunFromBulgeMass(s Settings, x float64)` Also `LogMassMsunFromBulgeMassU`, `LogMassMsunFromBulgeMassPropagate`. | the same with `Settings::scaling_bulge_mass` (default `kh13_mbulge`) | bulge_mass_msun > 0 |
| `LogMassMsunFromFundamentalPlane(s Settings, logRadioCoreLuminosityErgS, logLuminosity210KevErgS float64)` Also `LogMassMsunFromFundamentalPlaneU`, `LogMassMsunFromFundamentalPlanePropagate`. | field `fundamental_plane_mass` (`gultekin19_mass_predictor`); a fit with the mass as the dependent variable, not the inverse of the line above | log10 Msun |
| `LogMassMsunFromStellarMass(s Settings, x float64)` Also `LogMassMsunFromStellarMassU`, `LogMassMsunFromStellarMassPropagate`. | the same with `Settings::scaling_stellar_mass` (default `rv15_mbh_mstar_agn`) | stellar_mass_msun > 0 |
| `LogMassMsunFromVelocityDispersion(s Settings, x float64)` Also `LogMassMsunFromVelocityDispersionU`, `LogMassMsunFromVelocityDispersionPropagate`. | the same with `Settings::scaling_velocity_dispersion` (default `kh13_msigma`) | velocity_dispersion_km_s > 0 |
| `LogRadioCoreLuminosityErgS(s Settings, logLuminosity210KevErgS, logMassMsun float64)` Also `LogRadioCoreLuminosityErgSU`, `LogRadioCoreLuminosityErgSPropagate`. | field `fundamental_plane_radio` (`merloni03_fundamental_plane`); log10 `nu L_nu` of the core at 5 GHz | log10 erg/s |
| `MassAfterGrowthMsun(s Settings, massMsun, eddingtonRatio, timeYr float64)` Also `MassAfterGrowthMsunU`, `MassAfterGrowthMsunPropagate`. | `M exp(t / t_Salpeter)` | M and ratio above 0; t from 0 |
| `MassOutflowRateMsunYr(s Settings, massMsun, velocityKmS, radiusKpc float64)` Also `MassOutflowRateMsunYrU`, `MassOutflowRateMsunYrPropagate`. | Msun/yr; `B M v / R` | plain, `_with`, `_u`, `_propagate` |
| `NiiClassBatch(s Settings, logNiiHa, logOiiiHb []float64, out []EmissionLineClass)` | `nii_class_with` | `Option<EmissionLineClass>` |
| `OiClassBatch(s Settings, logOiHa, logOiiiHb []float64, out []EmissionLineClass)` | `oi_class_with` | `Option<EmissionLineClass>` |
| `OneOverVaDensity(accessibleVolumesMpc3 []float64, binWidth float64)` | `Uncertain`: `sum(1/Va)/w` and `sqrt(sum (1/Va)^2)/w` | only this form |
| `OutflowKineticPowerErgS(s Settings, massRateMsunYr, velocityKmS, sigmaKmS float64)` Also `OutflowKineticPowerErgSU`, `OutflowKineticPowerErgSPropagate`. | erg/s; `(Mdot / 2)(v^2 + 3 sigma^2)`, sigma along one axis | plain, `_with`, `_u`, `_propagate` |
| `OutflowMaxVelocityKmS(s Settings, velocityShiftKmS, sigmaKmS float64)` Also `OutflowMaxVelocityKmSU`, `OutflowMaxVelocityKmSPropagate`. | km/s; `\\|shift\\| + outflow_velocity_sigma_factor sigma` | plain, `_with`, `_u`, `_propagate` |
| `OutflowMomentumRateDyn(s Settings, massRateMsunYr, velocityKmS float64)` Also `OutflowMomentumRateDynU`, `OutflowMomentumRateDynPropagate`. | dyn; divide by `L / c` (L in erg/s, c in cm/s) to compare with the radiation momentum | plain, `_with`, `_u`, `_propagate` |
| `PowerLawBandRatio(photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev float64)` Also `PowerLawBandRatioU`, `PowerLawBandRatioPropagate`. | energy flux in band "to" over band "from" for `N(E) ~ E^-G`, no absorption; smooth at `G = 2` | none |
| `ProfileVelocities(velocityKmS, flux []float64)` Also `ProfileVelocitiesU`. | `LineVelocities` (v05, v10, v50, v90, v95, w80, w90, offset, asymmetry) from samples; flux linear between samples; no continuum (noise with negative samples needs a model profile) | plain, `_u` (flux as `Measured`; velocities exact) |
| `RadioLoudness(s Settings, fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy float64)` Also `RadioLoudnessU`, `RadioLoudnessPropagate`. | `R = f(6 cm) / f(2500 A)` of rest-frame flux densities, `S_R (nu_R / ((1+z) nu))^alpha / S_2500`, `nu_R = radio_loudness_frequency_ghz` | none |
| `RadioLuminosityWHz(s Settings, fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex float64)` Also `RadioLuminosityWHzU`, `RadioLuminosityWHzPropagate`. | `4 pi D^2 S (1+z)^-(1+alpha)` for `S_nu ~ nu^alpha` | W/Hz |
| `RadiusLuminosityLogRadiusLightDays(set Relation, luminosityErgS float64)` Also `RadiusLuminosityLogRadiusLightDaysU`, `RadiusLuminosityLogRadiusLightDaysPropagate`. | log10 radius in light-days from the set of the caller | L > 0 |
| `RestFrameLagDays(lagObservedDays, redshift float64)` Also `RestFrameLagDaysU`, `RestFrameLagDaysPropagate`. | observed lag / (1 + z), days | lag > 0, z >= 0 |
| `ReverberationLogMassMsun(s Settings, kind LineWidthKind, lagDays, lineWidthKmS float64)` Also `ReverberationLogMassMsunU`, `ReverberationLogMassMsunPropagate`. | log10 of the virial product plus the virial factor setting for the width kind | both > 0 |
| `SalpeterTimeYr(s Settings, eddingtonRatio float64)` Also `SalpeterTimeYrU`, `SalpeterTimeYrPropagate`. | e-folding time of the mass | ratio above 0 |
| `SiiClassBatch(s Settings, logSiiHa, logOiiiHb []float64, out []EmissionLineClass)` | `sii_class_with` | `Option<EmissionLineClass>` |
| `SingleEpochLogMassMsun(s Settings, line BroadLine, lineWidthKmS, luminosityErgS float64)` Also `SingleEpochLogMassMsunU`, `SingleEpochLogMassMsunPropagate`. | the same with the default set of the line | both > 0 |
| `SingleEpochLogMassMsunBatch(s Settings, line BroadLine, lineWidthKmS, luminosityErgS, out []float64)` | `single_epoch_log_mass_msun_with` | `f64`, log10 of solar masses |
| `SphereOfInfluenceAngleArcsec(s Settings, massMsun, velocityDispersionKmS, distanceMpc float64)` Also `SphereOfInfluenceAngleArcsecU`, `SphereOfInfluenceAngleArcsecPropagate`. | the radius over the distance, times 648000 / pi, arcsecond | all > 0 |
| `SphereOfInfluenceRadiusPc(s Settings, massMsun, velocityDispersionKmS float64)` Also `SphereOfInfluenceRadiusPcU`, `SphereOfInfluenceRadiusPcPropagate`. | `G M / sigma^2` in parsec (the constants of the settings) | both > 0 |
| `VirialLogMassMsun(set Relation, lineWidthKmS, luminosityErgS float64)` Also `VirialLogMassMsunU`, `VirialLogMassMsunPropagate`. | log10 mass from the set of the caller | both > 0 |
| `VirialLogMassMsunBatch(set Relation, lineWidthKmS, luminosityErgS, out []float64)` | `virial_log_mass_msun` | `f64`, log10 of solar masses |
| `VirialProductMsun(s Settings, lagDays, lineWidthKmS float64)` Also `VirialProductMsunU`, `VirialProductMsunPropagate`. | `c tau W^2 / (G Msun)`, solar masses | both > 0 |
| `XrayBolometricCorrection(s Settings, luminosityBolErgS float64)` Also `XrayBolometricCorrectionU`, `XrayBolometricCorrectionPropagate`. | `K(L) = a (1 + (log10(L / L_sun) / b)^c)` (no unit) | `L_bol` above `L_sun` (1 W = 1e7 erg/s) |
| `XrayLfPerDexMpc3(s Settings, logLuminosity210KevErgS, redshift float64)` Also `XrayLfPerDexMpc3U`, `XrayLfPerDexMpc3Propagate`. | Mpc^-3 dex^-1 (h70); Ueda et al. 2014 LDDE; `xray_lf` | plain, `_with`, `_u`, `_propagate` |
| `XrayLuminosityErgS(s Settings, fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex float64)` Also `XrayLuminosityErgSU`, `XrayLuminosityErgSPropagate`. | `4 pi D^2 F (1+z)^(G-2)` | erg/s |

Other functions:

| Go function | Result |
|---|---|
| `AccretionRateThinDiscMsunYr(s Settings, luminosityOptErgS, massMsun, cosInclination float64)` Also `AccretionRateThinDiscMsunYrU`, `AccretionRateThinDiscMsunYrPropagate`. | `(float64, error)` |
| `AccretionRateThinDiscMsunYrBudget(s Settings, luminosityOptErgS, massMsun, cosInclination Measured)` | `(Budget, error)` |
| `BolometricLuminosityConstantErgSBudget(set ConstantCorrection, luminosityErgS Measured)` | `(Budget, error)` |
| `BolometricLuminosityXrayErgSBudget(s Settings, luminosity210KevErgS Measured)` | `(Budget, error)` |
| `ConstantCorrectionByKey(key string)` | `(ConstantCorrection, bool)` |
| `Default()` | `Settings` |
| `DefaultSettings()` | `Settings` |
| `DemarcationByKey(key string)` | `(Demarcation, bool)` |
| `Describe()` | `[]Info` |
| `DimensionlessAccretionRateThinDisc(s Settings, luminosity5100ErgS, massMsun, cosInclination float64)` Also `DimensionlessAccretionRateThinDiscU`, `DimensionlessAccretionRateThinDiscPropagate`. | `(float64, error)` |
| `DimensionlessAccretionRateThinDiscBudget(s Settings, luminosity5100ErgS, massMsun, cosInclination Measured)` | `(Budget, error)` |
| `FromYAML(text string)` | `(Settings, error)` |
| `HbetaLogRadiusLightDaysBudget(s Settings, luminosity5100ErgS Measured)` | `(Budget, error)` |
| `HostLogMassMsunBudget(set Relation, hostProperty Measured)` | `(Budget, error)` |
| `LogCavityPowerErgSBudget(set Relation, logRadioLuminosityErgS Measured)` | `(Budget, error)` |
| `LogLuminosity2KevErgSHzBudget(s Settings, logLuminosity2500ErgSHz Measured)` | `(Budget, error)` |
| `LogMassMsunFromFundamentalPlaneBudget(s Settings, logRadioCoreLuminosityErgS, logLuminosity210KevErgS Measured)` | `(Budget, error)` |
| `LogRadioCoreLuminosityErgSBudget(s Settings, logLuminosity210KevErgS, logMassMsun Measured)` | `(Budget, error)` |
| `NiiClass(s Settings, logNiiHa, logOiiiHb float64)` | `(EmissionLineClass, error)` |
| `OiClass(s Settings, logOiHa, logOiiiHb float64)` | `(EmissionLineClass, error)` |
| `PowerLawCorrectionByKey(key string)` | `(PowerLawCorrection, bool)` |
| `RadiusLuminosityLogRadiusLightDaysBudget(set Relation, luminosityErgS Measured)` | `(Budget, error)` |
| `RelationByKey(key string)` | `(Relation, bool)` |
| `SetDefault(s Settings)` | `` |
| `SiiClass(s Settings, logSiiHa, logOiiiHb float64)` | `(EmissionLineClass, error)` |
| `SingleEpochLogMassMsunBudget(s Settings, line BroadLine, lineWidthKmS, luminosityErgS Measured)` | `(Budget, error)` |
| `VirialLogMassMsunBudget(set Relation, lineWidthKmS, luminosityErgS Measured)` | `(Budget, error)` |
| `XrayBolometricCorrectionBudget(s Settings, luminosityBolErgS Measured)` | `(Budget, error)` |

<!-- functions:end -->

## Functions of the C header that Go does not have

Permitted exceptions: one line each, ``- `name`: reason``. There are no exceptions now: Go has each function of
the C header.

## Release notes

- Unreleased: first version of the Go package `agn`. All nine modules (bolometric, diagnostics, eddington, lf,
  outflow, radio, scaling, virial, xray) with the plain, `U` and `Propagate` forms, settings and calibration sets,
  and the errors above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
