<!-- user-page -->
# ricemath-agn for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

The Swift package `RiceMathAgn` gives the formulas of the ricemath-agn library for active galactic nuclei
(black hole mass, Eddington ratio, bolometric luminosity, line diagnostics, luminosity functions and more). Each
formula has the cited constants of its papers as settings that you can change. Each function has a form that takes
numbers with a standard deviation and gives a result with a standard deviation. The package calls the C library of
ricemath-agn. It has no other dependency. It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this
release. The package is not on a package index: use it from this source folder.

## Install

You need Swift 6 or later on Linux, a Rust toolchain, and this source folder.

1. Build the C library: `cargo build --release -p ricemath-agn-capi`. The library is
   `target/release/libricemath_agn_capi.so`.
2. In the `Package.swift` of your program, add a path dependency on the `swift/` folder of this source and the
   product `RiceMathAgn`:

   ```swift
   dependencies: [.package(path: "../ricemath-agn/swift")],
   targets: [.executableTarget(name: "App", dependencies: [.product(name: "RiceMathAgn", package: "swift")])]
   ```

3. Tell the linker where the C library is, for the build and for the run:
   `swift build -Xlinker -L -Xlinker PATH/target/release -Xlinker -rpath -Xlinker PATH/target/release`
   (PATH is the source folder).

## A first call

Each function is a Swift function. The names are the names of the C library in lower camel case. The arguments
have the units in their names. A function with a plain `Double` result also has a `Float` form. A call that the
library refuses throws an `AgnError`. The program below is complete: it makes a plain call, a call with a standard
deviation, and a call that is refused.

```swift
import RiceMathAgn

// A plain call.
let ratio = try eddingtonRatio(luminosityBolErgS: 1.0e45, massMsun: 1.0e8)
print("Eddington ratio: \(ratio)")

// The same call with a standard deviation on each input.
let u = try eddingtonRatioU(
    luminosityBolErgS: Measured(1.0e45, stdDev: 1.0e44),
    massMsun: Measured(1.0e8, stdDev: 1.0e7))
print("value: \(u.value)")
print("standard deviation: \(u.stdDev)")
print("warning: \(String(describing: u.warning))")

// A call that the library refuses throws an AgnError.
do {
    _ = try eddingtonRatio(luminosityBolErgS: -1.0, massMsun: 1.0e8)
} catch let error as AgnError {
    print("kind: \(error.kind)")
    print("argument: \(error.argument ?? "none")")
}
```

```output
Eddington ratio: 0.0795503694336722
value: 0.0795503694336722
standard deviation: 0.011250121134488936
warning: nil
kind: outOfRange
argument: luminosity_bol_erg_s
```

## How to read an error

A refused call throws `AgnError`. It has `kind` (an `AgnErrorKind`, for example `.outOfRange`, `.notFinite`,
`.badStdDev`, `.badCorrelation`, `.configUnknownKey`), `argument` (the name of the argument or key, or `nil`),
`reason`, `line` (the line of a config error, or 0) and `status` (the code of the C library). A `Batch` call also
has `failedIndex`, the index of the element that failed. The kind `.badShape` is an error of the package: arrays
with different lengths, or a correlation matrix of the wrong size. The program goes on after an error.

## How to read a result with a standard deviation

A function with an uncertainty form has `U` at the end of its name. Each number is a `Measured` (a value and a
standard deviation; a standard deviation of 0 means an exact number). The result is an `Uncertain` with `value`,
`stdDev` and `warning`. The `warning` is `nil` when there is none. Else it has a `kind` (`.nearLimit` or
`.outsideCalibration`) and the name of the input that caused it. The `Propagate` form takes a correlation matrix
with one row for each number and gives a `Propagated`: the `result` and the `gradient` (the derivative of the
value for each input). The `Budget` form gives a `Budget`: `value`, `fromInputs`, `fromSettings`, `scatter` and
`total`. All result types are `Sendable` structs.

## Settings

A function that uses a constant of a paper has a `With` form with a `settings` argument. A `Settings` object has
the defaults. Its methods are `get`, `set`, `setFraction`, `setNamed`, `applyYaml`, `applyEnvText`, `applyEnvVar`,
`yaml`, `fingerprint` and `validate`; `Settings.describe()` lists each setting with its unit and citation. The
forms with a standard deviation take `settings: Settings = .standard`, the default settings. Do not change one
`Settings` object from two threads at the same time; calls from many threads are safe.

## Functions and units

Each function has the plain call. A function with a settings form has the same call with `With` at the end and a
`settings` argument. A function with a calibration set takes the key of the set (`setKey` or `curveKey`) as
first argument. The Forms column lists the other forms: `Float`, `Settings` (the `With` form), `U` (numbers with a
standard deviation), `Propagate` (correlation matrix), `Budget` and `Batch` (arrays in, an array out; the whole
column is one call). The table is written by `tools/gen_swift.py`.

<!-- functions:start -->
| Swift function | Inputs (units in the names) | Result | Forms |
|---|---|---|---|
| `Settings.init` | - | a method of `Settings` | - |
| `Settings.init` | - | a method of `Settings` | - |
| `Settings.init` | - | a method of `Settings` | - |
| `Settings.get` | - | a method of `Settings` | - |
| `Settings.set` | - | a method of `Settings` | - |
| `Settings.setFraction` | - | a method of `Settings` | - |
| `Settings.setNamed` | - | a method of `Settings` | - |
| `Settings.applyYaml` | - | a method of `Settings` | - |
| `Settings.applyEnvText` | - | a method of `Settings` | - |
| `Settings.applyEnvVar` | - | a method of `Settings` | - |
| `Settings.yaml` | - | a method of `Settings` | - |
| `Settings.fingerprint` | - | a method of `Settings` | - |
| `Settings.validate` | - | a method of `Settings` | - |
| `Settings.describe` | - | a method of `Settings` | - |
| `Settings.describe` | - | a method of `Settings` | - |
| `eddingtonLuminosityErgS` | massMsun, outValue | The Eddington luminosity in erg/s of a mass in solar masses (default settings) | Float, settings, U, Propagate |
| `eddingtonLuminosityOpacityErgS` | massMsun, opacityCm2G, outValue | The Eddington luminosity in erg/s for a given opacity in cm^2/g | Float, settings, U, Propagate |
| `electronScatteringOpacityCm2G` | hydrogenMassFraction, outValue | The electron scattering opacity in cm^2/g of a hydrogen mass fraction | Float, settings, U, Propagate |
| `eddingtonRatio` | luminosityBolErgS, massMsun, outValue | The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses | Float, settings, U, Propagate, Batch |
| `accretionRateMsunYr` | luminosityBolErgS, outValue | The accretion rate in Msun/yr of a bolometric luminosity in erg/s | Float, settings, U, Propagate |
| `eddingtonAccretionRateMsunYr` | massMsun, outValue | The Eddington accretion rate in Msun/yr of a mass in solar masses | Float, settings, U, Propagate |
| `salpeterTimeYr` | eddingtonRatio, outValue | The Salpeter time in years of an Eddington ratio | Float, settings, U, Propagate |
| `massAfterGrowthMsun` | massMsun, eddingtonRatio, timeYr, outValue | The mass in solar masses after growth at a constant Eddington ratio for a time in years | Float, settings, U, Propagate |
| `accretionRateThinDiscMsunYr` | luminosityOptErgS, massMsun, cosInclination, outValue | The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the | Float, settings, U, Budget, Propagate |
| `dimensionlessAccretionRateThinDisc` | luminosity5100ErgS, massMsun, cosInclination, outValue | The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s | Float, settings, U, Budget, Propagate |
| `restFrameLagDays` | lagObservedDays, redshift, outValue | The rest frame lag in days of an observed lag in days at a redshift | Float, U, Propagate |
| `virialProductMsun` | lagDays, lineWidthKmS, outValue | The virial product in solar masses of a lag in days and a line width in km/s | Float, settings, U, Propagate |
| `reverberationLogMassMsun` | widthKind, lagDays, lineWidthKmS, outValue | The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*' | Float, settings, U, Propagate |
| `singleEpochLogMassMsun` | line, lineWidthKmS, luminosityErgS, outValue | The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg | Float, settings, U, Budget, Propagate, Batch |
| `hbetaLogRadiusLightDays` | luminosity5100ErgS, outValue | The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s | Float, settings, U, Budget, Propagate |
| `xrayBolometricCorrection` | luminosityBolErgS, outValue | The X-ray bolometric correction of a bolometric luminosity in erg/s | Float, settings, U, Budget, Propagate |
| `bolometricLuminosityXrayErgS` | luminosity210KevErgS, outValue | The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s | Float, settings, U, Budget, Propagate |
| `alphaOx` | luminosity2500ErgSHz, luminosity2KevErgSHz, outValue | The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz | Float, settings, U, Propagate |
| `bolometricLuminosityContinuumErgS` | band, luminosityErgS, outValue | The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*') | Float, settings, U, Propagate, Batch |
| `logLuminosity2KevErgSHz` | logLuminosity2500ErgSHz, outValue | The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom | Float, settings, U, Budget, Propagate |
| `alphaOxExpected` | logLuminosity2500ErgSHz, outValue | The expected optical to X-ray index from the log luminosity at 2500 Angstrom | Float, settings, U, Propagate |
| `powerLawBandRatio` | photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev, outValue | The ratio of the power law flux in a target band to that in a source band (energies in keV) | Float, U, Propagate |
| `xrayLuminosityErgS` | fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex, outValue | The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index | Float, settings, U, Propagate |
| `logLuminosity210KevFromMirErgS` | logLuminosity12umErgS, outValue | The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s | Float, settings, U, Propagate |
| `radioLuminosityWHz` | fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex, outValue | The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index | Float, settings, U, Propagate |
| `radioLoudness` | fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy, outValue | The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstr | Float, settings, U, Propagate |
| `logRadioCoreLuminosityErgS` | logLuminosity210KevErgS, logMassMsun, outValue | The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar mas | Float, settings, U, Budget, Propagate |
| `logMassMsunFromFundamentalPlane` | logRadioCoreLuminosityErgS, logLuminosity210KevErgS, outValue | The log mass in solar masses from the fundamental plane | Float, settings, U, Budget, Propagate |
| `virialLogMassMsun` | lineWidthKmS, luminosityErgS, outValue | The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s  | Float, U, Budget, Propagate, Batch |
| `radiusLuminosityLogRadiusLightDays` | luminosityErgS, outValue | The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity i | Float, U, Budget, Propagate |
| `bolometricLuminosityConstantErgS` | luminosityErgS, outValue | The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii') | Float, U, Budget, Propagate |
| `bolometricLuminosityPowerLawErgS` | luminosityErgS, outValue | The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100') | Float, U, Propagate |
| `logCavityPowerErgS` | logRadioLuminosityErgS, outValue | The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log ra | Float, U, Budget, Propagate |
| `logMassMsunFromVelocityDispersion` | velocityDispersionKmS, outValue | The log mass in solar masses from the velocity dispersion in km/s (default relation) | Float |
| `logMassMsunFromBulgeMass` | bulgeMassMsun, outValue | The log mass in solar masses from the bulge mass in solar masses (default relation) | Float |
| `logMassMsunFromBulgeLuminosityK` | bulgeLuminosityKLsun, outValue | The log mass in solar masses from the K band bulge luminosity in solar luminosities (default relation) | Float |
| `logMassMsunFromBulgeLuminosityV` | bulgeLuminosityVLsun, outValue | The log mass in solar masses from the V band bulge luminosity in solar luminosities (default relation) | Float |
| `logMassMsunFromStellarMass` | stellarMassMsun, outValue | The log mass in solar masses from the stellar mass in solar masses (default relation) | Float |
| `sphereOfInfluenceRadiusPc` | massMsun, velocityDispersionKmS, outValue | The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s | Float, settings, U, Propagate |
| `sphereOfInfluenceAngleArcsec` | massMsun, velocityDispersionKmS, distanceMpc, outValue | The angle in arcsec of the sphere of influence at a distance in Mpc | Float, settings, U, Propagate |
| `hostLogMassMsun` | hostProperty, outValue | The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in t | Float, U, Budget, Propagate |
| `demarcationLogRatio` | logX, outValue | The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x' | Float, U, Propagate |
| `demarcationExcessDex` | logX, logY, outValue | The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii') | Float, U, Propagate |
| `niiClass` | logNiiHa, logOiiiHb | The class ('RM_AGN_CLASS_*') in the [N II] diagram | settings, Batch |
| `siiClass` | logSiiHa, logOiiiHb | The class ('RM_AGN_CLASS_*') in the [S II] diagram | settings, Batch |
| `oiClass` | logOiHa, logOiiiHb | The class ('RM_AGN_CLASS_*') in the [O I] diagram | settings, Batch |
| `combinedClass` | logNiiHa, logSiiHa, logOiHa, logOiiiHb | The class ('RM_AGN_CLASS_*') of the three diagrams together | settings |
| `electronDensityCm3` | doublet, ratio, outValue | The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio | Float, settings, U, Propagate |
| `electronTemperatureOiiiK` | ratio, outValue | The [O III] electron temperature in K of the line ratio | Float, settings, U, Propagate |
| `outflowMaxVelocityKmS` | velocityShiftKmS, sigmaKmS, outValue | The maximum outflow velocity in km/s of a shift and a width in km/s | Float, settings, U, Propagate |
| `ionisedGasMassBalmerMsun` | line, luminosityErgS, densityCm3, outValue | The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a den | Float, settings, U, Propagate |
| `ionisedGasMassOiiiMsun` | luminosityErgS, densityCm3, logOxygenToSolar, outValue | The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxyge | Float, settings, U, Propagate |
| `massOutflowRateMsunYr` | massMsun, velocityKmS, radiusKpc, outValue | The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc | Float, settings, U, Propagate |
| `outflowKineticPowerErgS` | massRateMsunYr, velocityKmS, sigmaKmS, outValue | The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s | Float, settings, U, Propagate |
| `outflowMomentumRateDyn` | massRateMsunYr, velocityKmS, outValue | The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s | Float, settings, U, Propagate |
| not in this package | velocityKmS, flux | The velocities of a profile: the velocity grid in km/s and the flux on it (two lengths; Rust checks that they  | takes a profile as two arrays and gives a struct of nine velocities; use the C function directly in this release |
| not in this package | - | The velocities of a sum of Gaussian components (at most 'RM_AGN_MAX_COMPONENTS'; more gives 'RM_AGN_OUT_OF_RAN | takes an array of C structs and gives a struct of nine velocities; use the C function directly in this release |
| `doublePowerLawPerDex` | logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2, outValue | The double power law per dex of the log luminosity | Float, U, Propagate, Batch |
| `doublePowerLawPerMag` | absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta, outValue | The double power law per magnitude of the absolute magnitude | Float, U, Propagate, Batch |
| `bolometricLfPerDexMpc3` | logLuminosityBolErgS, redshift, outValue | The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift | Float, settings, U, Propagate, Batch |
| `xrayLfPerDexMpc3` | logLuminosity210KevErgS, redshift, outValue | The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift | Float, settings, U, Propagate |
| `iracAgnSelected` | fluxDensityCh1, fluxDensityCh2, fluxDensityCh3, fluxDensityCh4 | 1 when the four IRAC flux densities pass the AGN selection, else 0 | settings |
| not in this package | phiStarPerDex, gamma1, gamma2 | The parameters of the magnitude form from those of the dex form | gives a struct of three parameters; use the C function directly in this release |
| not in this package | accessibleVolumesMpc3, binWidth | The 1/Vmax density of the accessible volumes in Mpc^3 of the sources of a bin and the bin width | takes an array of volumes and a bin width; use the C function directly in this release |
| not in this package | nodes, accessibleVolumesMpc3 | The density of a count in a bin from the nodes and the accessible volumes in Mpc^3 | takes a count and two arrays of different lengths; use the C function directly in this release |
| not in this package | - | Number form of 'bolometric_luminosity_constant_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'bolometric_luminosity_constant_erg_s' | the forms of this language come with its own task |
| not in this package | luminosityErgS, outValue | Number form of 'bolometric_luminosity_constant_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'bolometric_luminosity_power_law_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'bolometric_luminosity_power_law_erg_s' | the forms of this language come with its own task |
| not in this package | luminosityErgS, outValue | Number form of 'bolometric_luminosity_power_law_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'xray_bolometric_correction_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'xray_bolometric_correction_with' | the forms of this language come with its own task |
| not in this package | luminosityBolErgS, outValue | Number form of 'xray_bolometric_correction_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'bolometric_luminosity_xray_erg_s_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'bolometric_luminosity_xray_erg_s_with' | the forms of this language come with its own task |
| not in this package | luminosity210KevErgS, outValue | Number form of 'bolometric_luminosity_xray_erg_s_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'alpha_ox' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'alpha_ox' | the forms of this language come with its own task |
| not in this package | luminosity2500ErgSHz, luminosity2KevErgSHz, outValue | Number form of 'alpha_ox' | the forms of this language come with its own task |
| not in this package | - | Number form of 'alpha_ox_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'alpha_ox_with' | the forms of this language come with its own task |
| not in this package | luminosity2500ErgSHz, luminosity2KevErgSHz, outValue | Number form of 'alpha_ox_with' | the forms of this language come with its own task |
| not in this package | band | Number form of 'bolometric_luminosity_continuum_erg_s' | the forms of this language come with its own task |
| not in this package | band, outValue | Number form of 'bolometric_luminosity_continuum_erg_s' | the forms of this language come with its own task |
| not in this package | band, luminosityErgS, outValue | Number form of 'bolometric_luminosity_continuum_erg_s' | the forms of this language come with its own task |
| not in this package | band | Number form of 'bolometric_luminosity_continuum_erg_s_with' | the forms of this language come with its own task |
| not in this package | band, outValue | Number form of 'bolometric_luminosity_continuum_erg_s_with' | the forms of this language come with its own task |
| not in this package | band, luminosityErgS, outValue | Number form of 'bolometric_luminosity_continuum_erg_s_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_luminosity_2_kev_erg_s_hz' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_luminosity_2_kev_erg_s_hz' | the forms of this language come with its own task |
| not in this package | logLuminosity2500ErgSHz, outValue | Number form of 'log_luminosity_2_kev_erg_s_hz' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_luminosity_2_kev_erg_s_hz_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_luminosity_2_kev_erg_s_hz_with' | the forms of this language come with its own task |
| not in this package | logLuminosity2500ErgSHz, outValue | Number form of 'log_luminosity_2_kev_erg_s_hz_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'alpha_ox_expected' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'alpha_ox_expected' | the forms of this language come with its own task |
| not in this package | logLuminosity2500ErgSHz, outValue | Number form of 'alpha_ox_expected' | the forms of this language come with its own task |
| not in this package | - | Number form of 'alpha_ox_expected_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'alpha_ox_expected_with' | the forms of this language come with its own task |
| not in this package | logLuminosity2500ErgSHz, outValue | Number form of 'alpha_ox_expected_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'demarcation_log_ratio' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'demarcation_log_ratio' | the forms of this language come with its own task |
| not in this package | logX, outValue | Number form of 'demarcation_log_ratio' | the forms of this language come with its own task |
| not in this package | - | Number form of 'demarcation_excess_dex' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'demarcation_excess_dex' | the forms of this language come with its own task |
| not in this package | logX, logY, outValue | Number form of 'demarcation_excess_dex' | the forms of this language come with its own task |
| not in this package | - | Number form of 'nii_class' | the forms of this language come with its own task |
| not in this package | - | Number form of 'nii_class' | the forms of this language come with its own task |
| not in this package | logNiiHa, logOiiiHb | Number form of 'nii_class' | the forms of this language come with its own task |
| not in this package | - | Number form of 'nii_class_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'nii_class_with' | the forms of this language come with its own task |
| not in this package | logNiiHa, logOiiiHb | Number form of 'nii_class_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'sii_class' | the forms of this language come with its own task |
| not in this package | - | Number form of 'sii_class' | the forms of this language come with its own task |
| not in this package | logSiiHa, logOiiiHb | Number form of 'sii_class' | the forms of this language come with its own task |
| not in this package | - | Number form of 'sii_class_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'sii_class_with' | the forms of this language come with its own task |
| not in this package | logSiiHa, logOiiiHb | Number form of 'sii_class_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'oi_class' | the forms of this language come with its own task |
| not in this package | - | Number form of 'oi_class' | the forms of this language come with its own task |
| not in this package | logOiHa, logOiiiHb | Number form of 'oi_class' | the forms of this language come with its own task |
| not in this package | - | Number form of 'oi_class_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'oi_class_with' | the forms of this language come with its own task |
| not in this package | logOiHa, logOiiiHb | Number form of 'oi_class_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'combined_class' | the forms of this language come with its own task |
| not in this package | - | Number form of 'combined_class' | the forms of this language come with its own task |
| not in this package | logNiiHa, logSiiHa, logOiHa, logOiiiHb | Number form of 'combined_class' | the forms of this language come with its own task |
| not in this package | - | Number form of 'combined_class_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'combined_class_with' | the forms of this language come with its own task |
| not in this package | logNiiHa, logSiiHa, logOiHa, logOiiiHb | Number form of 'combined_class_with' | the forms of this language come with its own task |
| not in this package | doublet | Number form of 'electron_density_cm3' | the forms of this language come with its own task |
| not in this package | doublet, outValue | Number form of 'electron_density_cm3' | the forms of this language come with its own task |
| not in this package | doublet, ratio, outValue | Number form of 'electron_density_cm3' | the forms of this language come with its own task |
| not in this package | doublet | Number form of 'electron_density_cm3_with' | the forms of this language come with its own task |
| not in this package | doublet, outValue | Number form of 'electron_density_cm3_with' | the forms of this language come with its own task |
| not in this package | doublet, ratio, outValue | Number form of 'electron_density_cm3_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'electron_temperature_oiii_k' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'electron_temperature_oiii_k' | the forms of this language come with its own task |
| not in this package | ratio, outValue | Number form of 'electron_temperature_oiii_k' | the forms of this language come with its own task |
| not in this package | - | Number form of 'electron_temperature_oiii_k_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'electron_temperature_oiii_k_with' | the forms of this language come with its own task |
| not in this package | ratio, outValue | Number form of 'electron_temperature_oiii_k_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'eddington_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'eddington_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | massMsun, outValue | Number form of 'eddington_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'eddington_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'eddington_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | massMsun, outValue | Number form of 'eddington_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'eddington_luminosity_opacity_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'eddington_luminosity_opacity_erg_s' | the forms of this language come with its own task |
| not in this package | massMsun, opacityCm2G, outValue | Number form of 'eddington_luminosity_opacity_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'eddington_luminosity_opacity_erg_s_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'eddington_luminosity_opacity_erg_s_with' | the forms of this language come with its own task |
| not in this package | massMsun, opacityCm2G, outValue | Number form of 'eddington_luminosity_opacity_erg_s_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'electron_scattering_opacity_cm2_g' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'electron_scattering_opacity_cm2_g' | the forms of this language come with its own task |
| not in this package | hydrogenMassFraction, outValue | Number form of 'electron_scattering_opacity_cm2_g' | the forms of this language come with its own task |
| not in this package | - | Number form of 'electron_scattering_opacity_cm2_g_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'electron_scattering_opacity_cm2_g_with' | the forms of this language come with its own task |
| not in this package | hydrogenMassFraction, outValue | Number form of 'electron_scattering_opacity_cm2_g_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'eddington_ratio' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'eddington_ratio' | the forms of this language come with its own task |
| not in this package | luminosityBolErgS, massMsun, outValue | Number form of 'eddington_ratio' | the forms of this language come with its own task |
| not in this package | - | Number form of 'eddington_ratio_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'eddington_ratio_with' | the forms of this language come with its own task |
| not in this package | luminosityBolErgS, massMsun, outValue | Number form of 'eddington_ratio_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'accretion_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'accretion_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | luminosityBolErgS, outValue | Number form of 'accretion_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | - | Number form of 'accretion_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'accretion_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | luminosityBolErgS, outValue | Number form of 'accretion_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'eddington_accretion_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'eddington_accretion_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | massMsun, outValue | Number form of 'eddington_accretion_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | - | Number form of 'eddington_accretion_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'eddington_accretion_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | massMsun, outValue | Number form of 'eddington_accretion_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'salpeter_time_yr' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'salpeter_time_yr' | the forms of this language come with its own task |
| not in this package | eddingtonRatio, outValue | Number form of 'salpeter_time_yr' | the forms of this language come with its own task |
| not in this package | - | Number form of 'salpeter_time_yr_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'salpeter_time_yr_with' | the forms of this language come with its own task |
| not in this package | eddingtonRatio, outValue | Number form of 'salpeter_time_yr_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'mass_after_growth_msun' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'mass_after_growth_msun' | the forms of this language come with its own task |
| not in this package | massMsun, eddingtonRatio, timeYr, outValue | Number form of 'mass_after_growth_msun' | the forms of this language come with its own task |
| not in this package | - | Number form of 'mass_after_growth_msun_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'mass_after_growth_msun_with' | the forms of this language come with its own task |
| not in this package | massMsun, eddingtonRatio, timeYr, outValue | Number form of 'mass_after_growth_msun_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'accretion_rate_thin_disc_msun_yr' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'accretion_rate_thin_disc_msun_yr' | the forms of this language come with its own task |
| not in this package | luminosityOptErgS, massMsun, cosInclination, outValue | Number form of 'accretion_rate_thin_disc_msun_yr' | the forms of this language come with its own task |
| not in this package | - | Number form of 'accretion_rate_thin_disc_msun_yr_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'accretion_rate_thin_disc_msun_yr_with' | the forms of this language come with its own task |
| not in this package | luminosityOptErgS, massMsun, cosInclination, outValue | Number form of 'accretion_rate_thin_disc_msun_yr_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'dimensionless_accretion_rate_thin_disc' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'dimensionless_accretion_rate_thin_disc' | the forms of this language come with its own task |
| not in this package | luminosity5100ErgS, massMsun, cosInclination, outValue | Number form of 'dimensionless_accretion_rate_thin_disc' | the forms of this language come with its own task |
| not in this package | - | Number form of 'dimensionless_accretion_rate_thin_disc_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'dimensionless_accretion_rate_thin_disc_with' | the forms of this language come with its own task |
| not in this package | luminosity5100ErgS, massMsun, cosInclination, outValue | Number form of 'dimensionless_accretion_rate_thin_disc_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'double_power_law_per_dex' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'double_power_law_per_dex' | the forms of this language come with its own task |
| not in this package | logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2, outValue | Number form of 'double_power_law_per_dex' | the forms of this language come with its own task |
| not in this package | - | Number form of 'double_power_law_per_mag' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'double_power_law_per_mag' | the forms of this language come with its own task |
| not in this package | absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta, outValue | Number form of 'double_power_law_per_mag' | the forms of this language come with its own task |
| not in this package | - | Number form of 'bolometric_lf_per_dex_mpc3' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'bolometric_lf_per_dex_mpc3' | the forms of this language come with its own task |
| not in this package | logLuminosityBolErgS, redshift, outValue | Number form of 'bolometric_lf_per_dex_mpc3' | the forms of this language come with its own task |
| not in this package | - | Number form of 'bolometric_lf_per_dex_mpc3_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'bolometric_lf_per_dex_mpc3_with' | the forms of this language come with its own task |
| not in this package | logLuminosityBolErgS, redshift, outValue | Number form of 'bolometric_lf_per_dex_mpc3_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'xray_lf_per_dex_mpc3' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'xray_lf_per_dex_mpc3' | the forms of this language come with its own task |
| not in this package | logLuminosity210KevErgS, redshift, outValue | Number form of 'xray_lf_per_dex_mpc3' | the forms of this language come with its own task |
| not in this package | - | Number form of 'xray_lf_per_dex_mpc3_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'xray_lf_per_dex_mpc3_with' | the forms of this language come with its own task |
| not in this package | logLuminosity210KevErgS, redshift, outValue | Number form of 'xray_lf_per_dex_mpc3_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'irac_agn_selected' | the forms of this language come with its own task |
| not in this package | - | Number form of 'irac_agn_selected' | the forms of this language come with its own task |
| not in this package | fluxDensityCh1, fluxDensityCh2, fluxDensityCh3, fluxDensityCh4 | Number form of 'irac_agn_selected' | the forms of this language come with its own task |
| not in this package | - | Number form of 'irac_agn_selected_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'irac_agn_selected_with' | the forms of this language come with its own task |
| not in this package | fluxDensityCh1, fluxDensityCh2, fluxDensityCh3, fluxDensityCh4 | Number form of 'irac_agn_selected_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'outflow_max_velocity_km_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'outflow_max_velocity_km_s' | the forms of this language come with its own task |
| not in this package | velocityShiftKmS, sigmaKmS, outValue | Number form of 'outflow_max_velocity_km_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'outflow_max_velocity_km_s_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'outflow_max_velocity_km_s_with' | the forms of this language come with its own task |
| not in this package | velocityShiftKmS, sigmaKmS, outValue | Number form of 'outflow_max_velocity_km_s_with' | the forms of this language come with its own task |
| not in this package | line | Number form of 'ionised_gas_mass_balmer_msun' | the forms of this language come with its own task |
| not in this package | line, outValue | Number form of 'ionised_gas_mass_balmer_msun' | the forms of this language come with its own task |
| not in this package | line, luminosityErgS, densityCm3, outValue | Number form of 'ionised_gas_mass_balmer_msun' | the forms of this language come with its own task |
| not in this package | line | Number form of 'ionised_gas_mass_balmer_msun_with' | the forms of this language come with its own task |
| not in this package | line, outValue | Number form of 'ionised_gas_mass_balmer_msun_with' | the forms of this language come with its own task |
| not in this package | line, luminosityErgS, densityCm3, outValue | Number form of 'ionised_gas_mass_balmer_msun_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'ionised_gas_mass_oiii_msun' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'ionised_gas_mass_oiii_msun' | the forms of this language come with its own task |
| not in this package | luminosityErgS, densityCm3, logOxygenToSolar, outValue | Number form of 'ionised_gas_mass_oiii_msun' | the forms of this language come with its own task |
| not in this package | - | Number form of 'ionised_gas_mass_oiii_msun_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'ionised_gas_mass_oiii_msun_with' | the forms of this language come with its own task |
| not in this package | luminosityErgS, densityCm3, logOxygenToSolar, outValue | Number form of 'ionised_gas_mass_oiii_msun_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'mass_outflow_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'mass_outflow_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | massMsun, velocityKmS, radiusKpc, outValue | Number form of 'mass_outflow_rate_msun_yr' | the forms of this language come with its own task |
| not in this package | - | Number form of 'mass_outflow_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'mass_outflow_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | massMsun, velocityKmS, radiusKpc, outValue | Number form of 'mass_outflow_rate_msun_yr_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'outflow_kinetic_power_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'outflow_kinetic_power_erg_s' | the forms of this language come with its own task |
| not in this package | massRateMsunYr, velocityKmS, sigmaKmS, outValue | Number form of 'outflow_kinetic_power_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'outflow_kinetic_power_erg_s_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'outflow_kinetic_power_erg_s_with' | the forms of this language come with its own task |
| not in this package | massRateMsunYr, velocityKmS, sigmaKmS, outValue | Number form of 'outflow_kinetic_power_erg_s_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'outflow_momentum_rate_dyn' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'outflow_momentum_rate_dyn' | the forms of this language come with its own task |
| not in this package | massRateMsunYr, velocityKmS, outValue | Number form of 'outflow_momentum_rate_dyn' | the forms of this language come with its own task |
| not in this package | - | Number form of 'outflow_momentum_rate_dyn_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'outflow_momentum_rate_dyn_with' | the forms of this language come with its own task |
| not in this package | massRateMsunYr, velocityKmS, outValue | Number form of 'outflow_momentum_rate_dyn_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'radio_luminosity_w_hz' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'radio_luminosity_w_hz' | the forms of this language come with its own task |
| not in this package | fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex, outValue | Number form of 'radio_luminosity_w_hz' | the forms of this language come with its own task |
| not in this package | - | Number form of 'radio_luminosity_w_hz_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'radio_luminosity_w_hz_with' | the forms of this language come with its own task |
| not in this package | fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex, outValue | Number form of 'radio_luminosity_w_hz_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'radio_loudness' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'radio_loudness' | the forms of this language come with its own task |
| not in this package | fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy, outValue | Number form of 'radio_loudness' | the forms of this language come with its own task |
| not in this package | - | Number form of 'radio_loudness_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'radio_loudness_with' | the forms of this language come with its own task |
| not in this package | fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy, outValue | Number form of 'radio_loudness_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_radio_core_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_radio_core_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | logLuminosity210KevErgS, logMassMsun, outValue | Number form of 'log_radio_core_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_radio_core_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_radio_core_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | logLuminosity210KevErgS, logMassMsun, outValue | Number form of 'log_radio_core_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_mass_msun_from_fundamental_plane' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_mass_msun_from_fundamental_plane' | the forms of this language come with its own task |
| not in this package | logRadioCoreLuminosityErgS, logLuminosity210KevErgS, outValue | Number form of 'log_mass_msun_from_fundamental_plane' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_mass_msun_from_fundamental_plane_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_mass_msun_from_fundamental_plane_with' | the forms of this language come with its own task |
| not in this package | logRadioCoreLuminosityErgS, logLuminosity210KevErgS, outValue | Number form of 'log_mass_msun_from_fundamental_plane_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_cavity_power_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_cavity_power_erg_s' | the forms of this language come with its own task |
| not in this package | logRadioLuminosityErgS, outValue | Number form of 'log_cavity_power_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'host_log_mass_msun' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'host_log_mass_msun' | the forms of this language come with its own task |
| not in this package | hostProperty, outValue | Number form of 'host_log_mass_msun' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_mass_msun_from_velocity_dispersion' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_mass_msun_from_velocity_dispersion' | the forms of this language come with its own task |
| not in this package | velocityDispersionKmS, outValue | Number form of 'log_mass_msun_from_velocity_dispersion' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_mass_msun_from_bulge_mass' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_mass_msun_from_bulge_mass' | the forms of this language come with its own task |
| not in this package | bulgeMassMsun, outValue | Number form of 'log_mass_msun_from_bulge_mass' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_mass_msun_from_bulge_luminosity_k' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_mass_msun_from_bulge_luminosity_k' | the forms of this language come with its own task |
| not in this package | bulgeLuminosityKLsun, outValue | Number form of 'log_mass_msun_from_bulge_luminosity_k' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_mass_msun_from_bulge_luminosity_v' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_mass_msun_from_bulge_luminosity_v' | the forms of this language come with its own task |
| not in this package | bulgeLuminosityVLsun, outValue | Number form of 'log_mass_msun_from_bulge_luminosity_v' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_mass_msun_from_stellar_mass' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_mass_msun_from_stellar_mass' | the forms of this language come with its own task |
| not in this package | stellarMassMsun, outValue | Number form of 'log_mass_msun_from_stellar_mass' | the forms of this language come with its own task |
| not in this package | - | Number form of 'sphere_of_influence_radius_pc' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'sphere_of_influence_radius_pc' | the forms of this language come with its own task |
| not in this package | massMsun, velocityDispersionKmS, outValue | Number form of 'sphere_of_influence_radius_pc' | the forms of this language come with its own task |
| not in this package | - | Number form of 'sphere_of_influence_radius_pc_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'sphere_of_influence_radius_pc_with' | the forms of this language come with its own task |
| not in this package | massMsun, velocityDispersionKmS, outValue | Number form of 'sphere_of_influence_radius_pc_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'sphere_of_influence_angle_arcsec' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'sphere_of_influence_angle_arcsec' | the forms of this language come with its own task |
| not in this package | massMsun, velocityDispersionKmS, distanceMpc, outValue | Number form of 'sphere_of_influence_angle_arcsec' | the forms of this language come with its own task |
| not in this package | - | Number form of 'sphere_of_influence_angle_arcsec_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'sphere_of_influence_angle_arcsec_with' | the forms of this language come with its own task |
| not in this package | massMsun, velocityDispersionKmS, distanceMpc, outValue | Number form of 'sphere_of_influence_angle_arcsec_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'rest_frame_lag_days' | the forms of this language come with its own task |
| not in this package | - | Number form of 'rest_frame_lag_days' | the forms of this language come with its own task |
| not in this package | lagObservedDays, redshift | Number form of 'rest_frame_lag_days' | the forms of this language come with its own task |
| not in this package | - | Number form of 'virial_product_msun' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'virial_product_msun' | the forms of this language come with its own task |
| not in this package | lagDays, lineWidthKmS, outValue | Number form of 'virial_product_msun' | the forms of this language come with its own task |
| not in this package | - | Number form of 'virial_product_msun_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'virial_product_msun_with' | the forms of this language come with its own task |
| not in this package | lagDays, lineWidthKmS, outValue | Number form of 'virial_product_msun_with' | the forms of this language come with its own task |
| not in this package | widthKind | Number form of 'reverberation_log_mass_msun' | the forms of this language come with its own task |
| not in this package | widthKind, outValue | Number form of 'reverberation_log_mass_msun' | the forms of this language come with its own task |
| not in this package | widthKind, lagDays, lineWidthKmS, outValue | Number form of 'reverberation_log_mass_msun' | the forms of this language come with its own task |
| not in this package | widthKind | Number form of 'reverberation_log_mass_msun_with' | the forms of this language come with its own task |
| not in this package | widthKind, outValue | Number form of 'reverberation_log_mass_msun_with' | the forms of this language come with its own task |
| not in this package | widthKind, lagDays, lineWidthKmS, outValue | Number form of 'reverberation_log_mass_msun_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'virial_log_mass_msun' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'virial_log_mass_msun' | the forms of this language come with its own task |
| not in this package | lineWidthKmS, luminosityErgS, outValue | Number form of 'virial_log_mass_msun' | the forms of this language come with its own task |
| not in this package | line | Number form of 'single_epoch_log_mass_msun' | the forms of this language come with its own task |
| not in this package | line, outValue | Number form of 'single_epoch_log_mass_msun' | the forms of this language come with its own task |
| not in this package | line, lineWidthKmS, luminosityErgS, outValue | Number form of 'single_epoch_log_mass_msun' | the forms of this language come with its own task |
| not in this package | line | Number form of 'single_epoch_log_mass_msun_with' | the forms of this language come with its own task |
| not in this package | line, outValue | Number form of 'single_epoch_log_mass_msun_with' | the forms of this language come with its own task |
| not in this package | line, lineWidthKmS, luminosityErgS, outValue | Number form of 'single_epoch_log_mass_msun_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'radius_luminosity_log_radius_light_days' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'radius_luminosity_log_radius_light_days' | the forms of this language come with its own task |
| not in this package | luminosityErgS, outValue | Number form of 'radius_luminosity_log_radius_light_days' | the forms of this language come with its own task |
| not in this package | - | Number form of 'hbeta_log_radius_light_days' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'hbeta_log_radius_light_days' | the forms of this language come with its own task |
| not in this package | luminosity5100ErgS, outValue | Number form of 'hbeta_log_radius_light_days' | the forms of this language come with its own task |
| not in this package | - | Number form of 'hbeta_log_radius_light_days_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'hbeta_log_radius_light_days_with' | the forms of this language come with its own task |
| not in this package | luminosity5100ErgS, outValue | Number form of 'hbeta_log_radius_light_days_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'power_law_band_ratio' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'power_law_band_ratio' | the forms of this language come with its own task |
| not in this package | photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev, outValue | Number form of 'power_law_band_ratio' | the forms of this language come with its own task |
| not in this package | - | Number form of 'xray_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'xray_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex, outValue | Number form of 'xray_luminosity_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'xray_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'xray_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex, outValue | Number form of 'xray_luminosity_erg_s_with' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_luminosity_2_10_kev_from_mir_erg_s' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_luminosity_2_10_kev_from_mir_erg_s' | the forms of this language come with its own task |
| not in this package | logLuminosity12umErgS, outValue | Number form of 'log_luminosity_2_10_kev_from_mir_erg_s' | the forms of this language come with its own task |
| not in this package | - | Number form of 'log_luminosity_2_10_kev_from_mir_erg_s_with' | the forms of this language come with its own task |
| not in this package | outValue | Number form of 'log_luminosity_2_10_kev_from_mir_erg_s_with' | the forms of this language come with its own task |
| not in this package | logLuminosity12umErgS, outValue | Number form of 'log_luminosity_2_10_kev_from_mir_erg_s_with' | the forms of this language come with its own task |
<!-- functions:end -->

## Left out

The functions that take a profile or an array of records and give a record (`profile_velocities`,
`gaussian_sum_velocities`, `double_power_law_mag_parameters`, `one_over_va_density`, `binned_density`) are not in
this release. Their lines in the table say so. Call them through the C library: see the page
[C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md).

## Release notes

First release: the package for Swift 6 on Linux over the C library, with the tests and this page. The parts for
iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
