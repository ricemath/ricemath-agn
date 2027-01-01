<!-- user-page -->
# Ricemath.Agn

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

C# interface of `ricemath-agn`: formulas for active galactic nuclei (black hole mass, accretion, line classes,
luminosity functions). Each number that a paper measured or chose is a setting with a citation, so you can say
which numbers you used. The assembly calls the C library of this repository with `LibraryImport`.

## Install

Add the package. It holds the native library, so you install no C library.

```sh
dotnet add package RiceMath.Agn
```

The package has no package dependency and works with .NET 10. It holds the native library for these platforms:

- Linux on x86-64 (`linux-x64`) and on ARM64 (`linux-arm64`)
- macOS on Intel (`osx-x64`) and on Apple silicon (`osx-arm64`)
- Windows on x86-64 (`win-x64`)

The assembly finds the file in `runtimes/<rid>/native/` with no setting.

To build from the source folder, you need the .NET SDK 10 and a Rust toolchain.

```sh
cargo build -p ricemath-agn-capi
dotnet build csharp/Ricemath.Agn.csproj
```

Set `RICEMATH_AGN_CAPI_DIR` to the folder with `libricemath_agn_capi.so` (`ricemath_agn_capi.dll` on Windows,
`libricemath_agn_capi.dylib` on macOS), for example `target/debug`. Refer to `csharp/bin/Debug/net10.0/Ricemath.Agn.dll`
from your project.

## A first call

```csharp
using System;
using System.Globalization;
using Ricemath.Agn;

public static class Example
{
    public static void Main()
    {
        double ratio = Agn.EddingtonRatio(1.0e46, 1.0e8);
        Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Eddington ratio: {ratio:G6}"));

        Uncertain u = Agn.EddingtonRatioU(new Measured(1.0e46, 2.0e45), new Measured(1.0e8, 1.0e7));
        Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"With uncertainty: {u.Value:G6} +- {u.StdDev:G3}"));

        try
        {
            Agn.EddingtonRatio(-1.0, 1.0e8);
        }
        catch (AgnException e)
        {
            Console.WriteLine($"Error kind: {e.Kind}, argument: {e.Argument}");
        }
    }
}
```

```output
Eddington ratio: 0.795504
With uncertainty: 0.795504 +- 0.178
Error kind: OutOfRange, argument: luminosity_bol_erg_s
```

## Errors

A function that gets an input that the library refuses throws `AgnException`. The property `Kind` names the
error (`OutOfRange`, `NotFinite`, `BadStdDev`, `BadCorrelation`, `UnknownKey`, and so on), `Argument` names the
input, and `Reason` gives the words. For an error in a settings text, `Line` is the line of the text. The
process does not stop.

## Uncertain numbers

Each function with an uncertain form has a method with the suffix `U`. Give each input as `new Measured(value, stdDev)`
(a plain `double` is an exact number). The result is `Uncertain` with `Value`, `StdDev`, `Warning` and `WarningInput`.
Give `correlation:` as the correlation matrix of the inputs, row by row, in a `double[]`. A method with the suffix
`Budget` gives `Budget`: `Value`, `FromInputs`, `FromSettings`, `Scatter` and `Total`.

## Settings

A function that uses a constant of a paper takes an optional `settings:` argument. `Settings.Defaults()` gives the
defaults of the library. `Settings.FromFile(path)` reads a YAML file with the section `agn`. `Settings.FromEnvironment()`
reads the variables `RICEMATH_AGN_*`. `settings.Set(key, value, stdDev)`, `settings.ApplyYaml(text)`,
`settings.Get(key)` and `settings.ToYaml()` change and show the values. `Settings.SetDefault(settings)` sets the
settings of a call with no `settings:` argument. `Settings.Describe()` gives the unit, the citation and the
locator of each key. The text parser is the one of the C library.

## Batch calls

A method with the suffix `Batch` takes arrays of the same length and gives an array.

## Functions

Units are in the names of the inputs. `Settings? settings = null` is the optional settings argument.

| Method | Inputs | Result |
|---|---|---|
| `Agn.AccretionRateMsunYr` | luminosityBolErgS | `double`: The accretion rate in Msun/yr of a bolometric luminosity in erg/s. |
| `Agn.AccretionRateMsunYrU` | luminosityBolErgS | `Uncertain`: The 'u' form of 'accretion_rate_msun_yr' (eddington), with the standard deviation and the warning. |
| `Agn.AccretionRateThinDiscMsunYr` | luminosityOptErgS, massMsun, cosInclination | `double`: The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination. |
| `Agn.AccretionRateThinDiscMsunYrBudget` | luminosityOptErgS, massMsun, cosInclination | `Budget`: The 'budget' form of 'accretion_rate_thin_disc_msun_yr' (eddington), with the three parts of the uncertainty. |
| `Agn.AccretionRateThinDiscMsunYrU` | luminosityOptErgS, massMsun, cosInclination | `Uncertain`: The 'u' form of 'accretion_rate_thin_disc_msun_yr' (eddington), with the standard deviation and the warning. |
| `Agn.AlphaOx` | luminosity2500ErgSHz, luminosity2KevErgSHz | `double`: The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz. |
| `Agn.AlphaOxExpected` | logLuminosity2500ErgSHz | `double`: The expected optical to X-ray index from the log luminosity at 2500 Angstrom. |
| `Agn.AlphaOxExpectedU` | x | `Uncertain`: The 'u' form of 'alpha_ox_expected' (bolometric), with the standard deviation and the warning. |
| `Agn.AlphaOxU` | luminosity2500ErgSHz, luminosity2KevErgSHz | `Uncertain`: The 'u' form of 'alpha_ox' (bolometric), with the standard deviation and the warning. |
| `Agn.BolometricLfPerDexMpc3` | logLuminosityBolErgS, redshift | `double`: The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift. |
| `Agn.BolometricLfPerDexMpc3U` | logLuminosityBolErgS, redshift | `Uncertain`: The 'u' form of 'bolometric_lf_per_dex_mpc3' (lf), with the standard deviation and the warning. |
| `Agn.BolometricLuminosityConstantErgS` | string setKey, luminosityErgS | `double`: The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii'). |
| `Agn.BolometricLuminosityConstantErgSBudget` | string setKey, luminosityErgS | `Budget`: The 'budget' form of 'bolometric_luminosity_constant_erg_s' (bolometric), with the three parts of the uncertainty. The first argument is a calibration set, by key. |
| `Agn.BolometricLuminosityConstantErgSU` | string setKey, luminosityErgS | `Uncertain`: The 'u' form of 'bolometric_luminosity_constant_erg_s' (bolometric), with the standard deviation and the warning. The first argument is a calibration set, by key. |
| `Agn.BolometricLuminosityContinuumErgS` | band, luminosityErgS | `double`: The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*'). |
| `Agn.BolometricLuminosityContinuumErgSU` | band, luminosityErgS | `Uncertain`: The 'u' form of 'bolometric_luminosity_continuum_erg_s' (bolometric), with the standard deviation and the warning. Enums: 'band' is 'RM_AGN_BAND_*'. |
| `Agn.BolometricLuminosityPowerLawErgS` | string setKey, luminosityErgS | `double`: The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100'). |
| `Agn.BolometricLuminosityPowerLawErgSU` | string setKey, luminosityErgS | `Uncertain`: The 'u' form of 'bolometric_luminosity_power_law_erg_s' (bolometric), with the standard deviation and the warning. The first argument is a calibration set, by key. |
| `Agn.BolometricLuminosityXrayErgS` | luminosity210KevErgS | `double`: The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s. |
| `Agn.BolometricLuminosityXrayErgSBudget` | luminosity210KevErgS | `Budget`: The 'budget' form of 'bolometric_luminosity_xray_erg_s' (bolometric), with the three parts of the uncertainty. |
| `Agn.BolometricLuminosityXrayErgSU` | luminosity210KevErgS | `Uncertain`: The 'u' form of 'bolometric_luminosity_xray_erg_s' (bolometric), with the standard deviation and the warning. |
| `Agn.CombinedClass` | logNiiHa, logSiiHa, logOiHa, logOiiiHb | `int` (class code): The class ('RM_AGN_CLASS_*') of the three diagrams together. |
| `Agn.DemarcationExcessDex` | string setKey, logX, logY | `double`: The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii'). |
| `Agn.DemarcationExcessDexU` | string setKey, logX, logY | `Uncertain`: The 'u' form of 'demarcation_excess_dex' (diagnostics), with the standard deviation and the warning. The first argument is a demarcation curve, by key. |
| `Agn.DemarcationLogRatio` | string setKey, logX | `double`: The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x'. |
| `Agn.DemarcationLogRatioU` | string setKey, logX | `Uncertain`: The 'u' form of 'demarcation_log_ratio' (diagnostics), with the standard deviation and the warning. The first argument is a demarcation curve, by key. |
| `Agn.DimensionlessAccretionRateThinDisc` | luminosity5100ErgS, massMsun, cosInclination | `double`: The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s. |
| `Agn.DimensionlessAccretionRateThinDiscBudget` | luminosity5100ErgS, massMsun, cosInclination | `Budget`: The 'budget' form of 'dimensionless_accretion_rate_thin_disc' (eddington), with the three parts of the uncertainty. |
| `Agn.DimensionlessAccretionRateThinDiscU` | luminosity5100ErgS, massMsun, cosInclination | `Uncertain`: The 'u' form of 'dimensionless_accretion_rate_thin_disc' (eddington), with the standard deviation and the warning. |
| `Agn.DoublePowerLawPerDex` | logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2 | `double`: The double power law per dex of the log luminosity. |
| `Agn.DoublePowerLawPerDexU` | logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2 | `Uncertain`: The 'u' form of 'double_power_law_per_dex' (lf), with the standard deviation and the warning. |
| `Agn.DoublePowerLawPerMag` | absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta | `double`: The double power law per magnitude of the absolute magnitude. |
| `Agn.DoublePowerLawPerMagU` | absoluteMagnitude, magnitudeStar, phiStarPerMag, alpha, beta | `Uncertain`: The 'u' form of 'double_power_law_per_mag' (lf), with the standard deviation and the warning. |
| `Agn.EddingtonAccretionRateMsunYr` | massMsun | `double`: The Eddington accretion rate in Msun/yr of a mass in solar masses. |
| `Agn.EddingtonAccretionRateMsunYrU` | massMsun | `Uncertain`: The 'u' form of 'eddington_accretion_rate_msun_yr' (eddington), with the standard deviation and the warning. |
| `Agn.EddingtonLuminosityErgS` | massMsun | `double`: The Eddington luminosity in erg/s of a mass in solar masses (default settings). |
| `Agn.EddingtonLuminosityErgSU` | massMsun | `Uncertain`: The 'u' form of 'eddington_luminosity_erg_s' (eddington), with the standard deviation and the warning. |
| `Agn.EddingtonLuminosityOpacityErgS` | massMsun, opacityCm2G | `double`: The Eddington luminosity in erg/s for a given opacity in cm^2/g. |
| `Agn.EddingtonLuminosityOpacityErgSU` | massMsun, opacityCm2G | `Uncertain`: The 'u' form of 'eddington_luminosity_opacity_erg_s' (eddington), with the standard deviation and the warning. |
| `Agn.EddingtonRatio` | luminosityBolErgS, massMsun | `double`: The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses. |
| `Agn.EddingtonRatioU` | luminosityBolErgS, massMsun | `Uncertain`: The 'u' form of 'eddington_ratio' (eddington), with the standard deviation and the warning. |
| `Agn.ElectronDensityCm3` | doublet, ratio | `double`: The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio. |
| `Agn.ElectronDensityCm3U` | doublet, ratio | `Uncertain`: The 'u' form of 'electron_density_cm3' (diagnostics), with the standard deviation and the warning. Enums: 'doublet' is 'RM_AGN_DOUBLET_*'. |
| `Agn.ElectronScatteringOpacityCm2G` | hydrogenMassFraction | `double`: The electron scattering opacity in cm^2/g of a hydrogen mass fraction. |
| `Agn.ElectronScatteringOpacityCm2GU` | hydrogenMassFraction | `Uncertain`: The 'u' form of 'electron_scattering_opacity_cm2_g' (eddington), with the standard deviation and the warning. |
| `Agn.ElectronTemperatureOiiiK` | ratio | `double`: The [O III] electron temperature in K of the line ratio. |
| `Agn.ElectronTemperatureOiiiKU` | ratio | `Uncertain`: The 'u' form of 'electron_temperature_oiii_k' (diagnostics), with the standard deviation and the warning. |
| `Agn.HbetaLogRadiusLightDays` | luminosity5100ErgS | `double`: The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s. |
| `Agn.HbetaLogRadiusLightDaysBudget` | luminosity5100ErgS | `Budget`: The 'budget' form of 'hbeta_log_radius_light_days' (virial), with the three parts of the uncertainty. |
| `Agn.HbetaLogRadiusLightDaysU` | luminosity5100ErgS | `Uncertain`: The 'u' form of 'hbeta_log_radius_light_days' (virial), with the standard deviation and the warning. |
| `Agn.HostLogMassMsun` | string setKey, hostProperty | `double`: The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set. |
| `Agn.HostLogMassMsunBudget` | string setKey, hostProperty | `Budget`: The 'budget' form of 'host_log_mass_msun' (scaling), with the three parts of the uncertainty. The first argument is a calibration set, by key. |
| `Agn.HostLogMassMsunU` | string setKey, hostProperty | `Uncertain`: The 'u' form of 'host_log_mass_msun' (scaling), with the standard deviation and the warning. The first argument is a calibration set, by key. |
| `Agn.IonisedGasMassBalmerMsun` | line, luminosityErgS, densityCm3 | `double`: The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a density in cm^-3. |
| `Agn.IonisedGasMassBalmerMsunU` | line, luminosityErgS, densityCm3 | `Uncertain`: The 'u' form of 'ionised_gas_mass_balmer_msun' (outflow), with the standard deviation and the warning. Enums: 'line' is 'RM_AGN_GAS_LINE_*'. |
| `Agn.IonisedGasMassOiiiMsun` | luminosityErgS, densityCm3, logOxygenToSolar | `double`: The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar. |
| `Agn.IonisedGasMassOiiiMsunU` | luminosityErgS, densityCm3, logOxygenToSolar | `Uncertain`: The 'u' form of 'ionised_gas_mass_oiii_msun' (outflow), with the standard deviation and the warning. |
| `Agn.IracAgnSelected` | fluxDensityCh1, fluxDensityCh2, fluxDensityCh3, fluxDensityCh4 | `int` (class code): 1 when the four IRAC flux densities pass the AGN selection, else 0. |
| `Agn.LogCavityPowerErgS` | string setKey, logRadioLuminosityErgS | `double`: The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s. |
| `Agn.LogCavityPowerErgSBudget` | string setKey, logRadioLuminosityErgS | `Budget`: The 'budget' form of 'log_cavity_power_erg_s' (radio), with the three parts of the uncertainty. The first argument is a calibration set, by key. |
| `Agn.LogCavityPowerErgSU` | string setKey, logRadioLuminosityErgS | `Uncertain`: The 'u' form of 'log_cavity_power_erg_s' (radio), with the standard deviation and the warning. The first argument is a calibration set, by key. |
| `Agn.LogLuminosity210KevFromMirErgS` | logLuminosity12umErgS | `double`: The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s. |
| `Agn.LogLuminosity210KevFromMirErgSU` | x | `Uncertain`: The 'u' form of 'log_luminosity_2_10_kev_from_mir_erg_s' (xray), with the standard deviation and the warning. |
| `Agn.LogLuminosity2KevErgSHz` | logLuminosity2500ErgSHz | `double`: The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom. |
| `Agn.LogLuminosity2KevErgSHzBudget` | x | `Budget`: The 'budget' form of 'log_luminosity_2_kev_erg_s_hz' (bolometric), with the three parts of the uncertainty. |
| `Agn.LogLuminosity2KevErgSHzU` | x | `Uncertain`: The 'u' form of 'log_luminosity_2_kev_erg_s_hz' (bolometric), with the standard deviation and the warning. |
| `Agn.LogMassMsunFromBulgeLuminosityK` | bulgeLuminosityKLsun | `double`: The log mass in solar masses from the K band bulge luminosity in solar luminosities (default relation). |
| `Agn.LogMassMsunFromBulgeLuminosityV` | bulgeLuminosityVLsun | `double`: The log mass in solar masses from the V band bulge luminosity in solar luminosities (default relation). |
| `Agn.LogMassMsunFromBulgeMass` | bulgeMassMsun | `double`: The log mass in solar masses from the bulge mass in solar masses (default relation). |
| `Agn.LogMassMsunFromFundamentalPlane` | logRadioCoreLuminosityErgS, logLuminosity210KevErgS | `double`: The log mass in solar masses from the fundamental plane. |
| `Agn.LogMassMsunFromFundamentalPlaneBudget` | logRadioCoreLuminosityErgS, logLuminosity210KevErgS | `Budget`: The 'budget' form of 'log_mass_msun_from_fundamental_plane' (radio), with the three parts of the uncertainty. |
| `Agn.LogMassMsunFromFundamentalPlaneU` | logRadioCoreLuminosityErgS, logLuminosity210KevErgS | `Uncertain`: The 'u' form of 'log_mass_msun_from_fundamental_plane' (radio), with the standard deviation and the warning. |
| `Agn.LogMassMsunFromStellarMass` | stellarMassMsun | `double`: The log mass in solar masses from the stellar mass in solar masses (default relation). |
| `Agn.LogMassMsunFromVelocityDispersion` | velocityDispersionKmS | `double`: The log mass in solar masses from the velocity dispersion in km/s (default relation). |
| `Agn.LogRadioCoreLuminosityErgS` | logLuminosity210KevErgS, logMassMsun | `double`: The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses. |
| `Agn.LogRadioCoreLuminosityErgSBudget` | logLuminosity210KevErgS, logMassMsun | `Budget`: The 'budget' form of 'log_radio_core_luminosity_erg_s' (radio), with the three parts of the uncertainty. |
| `Agn.LogRadioCoreLuminosityErgSU` | logLuminosity210KevErgS, logMassMsun | `Uncertain`: The 'u' form of 'log_radio_core_luminosity_erg_s' (radio), with the standard deviation and the warning. |
| `Agn.MassAfterGrowthMsun` | massMsun, eddingtonRatio, timeYr | `double`: The mass in solar masses after growth at a constant Eddington ratio for a time in years. |
| `Agn.MassAfterGrowthMsunU` | massMsun, eddingtonRatio, timeYr | `Uncertain`: The 'u' form of 'mass_after_growth_msun' (eddington), with the standard deviation and the warning. |
| `Agn.MassOutflowRateMsunYr` | massMsun, velocityKmS, radiusKpc | `double`: The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc. |
| `Agn.MassOutflowRateMsunYrU` | massMsun, velocityKmS, radiusKpc | `Uncertain`: The 'u' form of 'mass_outflow_rate_msun_yr' (outflow), with the standard deviation and the warning. |
| `Agn.NiiClass` | logNiiHa, logOiiiHb | `int` (class code): The class ('RM_AGN_CLASS_*') in the [N II] diagram. |
| `Agn.OiClass` | logOiHa, logOiiiHb | `int` (class code): The class ('RM_AGN_CLASS_*') in the [O I] diagram. |
| `Agn.OutflowKineticPowerErgS` | massRateMsunYr, velocityKmS, sigmaKmS | `double`: The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s. |
| `Agn.OutflowKineticPowerErgSU` | massRateMsunYr, velocityKmS, sigmaKmS | `Uncertain`: The 'u' form of 'outflow_kinetic_power_erg_s' (outflow), with the standard deviation and the warning. |
| `Agn.OutflowMaxVelocityKmS` | velocityShiftKmS, sigmaKmS | `double`: The maximum outflow velocity in km/s of a shift and a width in km/s. |
| `Agn.OutflowMaxVelocityKmSU` | velocityShiftKmS, sigmaKmS | `Uncertain`: The 'u' form of 'outflow_max_velocity_km_s' (outflow), with the standard deviation and the warning. |
| `Agn.OutflowMomentumRateDyn` | massRateMsunYr, velocityKmS | `double`: The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s. |
| `Agn.OutflowMomentumRateDynU` | massRateMsunYr, velocityKmS | `Uncertain`: The 'u' form of 'outflow_momentum_rate_dyn' (outflow), with the standard deviation and the warning. |
| `Agn.PowerLawBandRatio` | photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev | `double`: The ratio of the power law flux in a target band to that in a source band (energies in keV). |
| `Agn.PowerLawBandRatioU` | photonIndex, fromLowKev, fromHighKev, toLowKev, toHighKev | `Uncertain`: The 'u' form of 'power_law_band_ratio' (xray), with the standard deviation and the warning. |
| `Agn.RadioLoudness` | fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy | `double`: The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy. |
| `Agn.RadioLoudnessU` | fluxDensityRadioJy, frequencyGhz, redshift, spectralIndex, fluxDensity2500Jy | `Uncertain`: The 'u' form of 'radio_loudness' (radio), with the standard deviation and the warning. |
| `Agn.RadioLuminosityWHz` | fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex | `double`: The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index. |
| `Agn.RadioLuminosityWHzU` | fluxDensityJy, luminosityDistanceMpc, redshift, spectralIndex | `Uncertain`: The 'u' form of 'radio_luminosity_w_hz' (radio), with the standard deviation and the warning. |
| `Agn.RadiusLuminosityLogRadiusLightDays` | string setKey, luminosityErgS | `double`: The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s. |
| `Agn.RadiusLuminosityLogRadiusLightDaysBudget` | string setKey, luminosityErgS | `Budget`: The 'budget' form of 'radius_luminosity_log_radius_light_days' (virial), with the three parts of the uncertainty. The first argument is a calibration set, by key. |
| `Agn.RadiusLuminosityLogRadiusLightDaysU` | string setKey, luminosityErgS | `Uncertain`: The 'u' form of 'radius_luminosity_log_radius_light_days' (virial), with the standard deviation and the warning. The first argument is a calibration set, by key. |
| `Agn.RestFrameLagDays` | lagObservedDays, redshift | `double`: The rest frame lag in days of an observed lag in days at a redshift. |
| `Agn.RestFrameLagDaysU` | lagObservedDays, redshift | `Uncertain`: The 'u' form of 'rest_frame_lag_days' (virial), with the standard deviation and the warning. |
| `Agn.ReverberationLogMassMsun` | widthKind, lagDays, lineWidthKmS | `double`: The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*'. |
| `Agn.ReverberationLogMassMsunU` | widthKind, lagDays, lineWidthKmS | `Uncertain`: The 'u' form of 'reverberation_log_mass_msun' (virial), with the standard deviation and the warning. Enums: 'width_kind' is 'RM_AGN_WIDTH_*'. |
| `Agn.SalpeterTimeYr` | eddingtonRatio | `double`: The Salpeter time in years of an Eddington ratio. |
| `Agn.SalpeterTimeYrU` | eddingtonRatio | `Uncertain`: The 'u' form of 'salpeter_time_yr' (eddington), with the standard deviation and the warning. |
| `Agn.SiiClass` | logSiiHa, logOiiiHb | `int` (class code): The class ('RM_AGN_CLASS_*') in the [S II] diagram. |
| `Agn.SingleEpochLogMassMsun` | line, lineWidthKmS, luminosityErgS | `double`: The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s. |
| `Agn.SingleEpochLogMassMsunBudget` | line, lineWidthKmS, luminosityErgS | `Budget`: The 'budget' form of 'single_epoch_log_mass_msun' (virial), with the three parts of the uncertainty. Enums: 'line' is 'RM_AGN_LINE_*'. |
| `Agn.SingleEpochLogMassMsunU` | line, lineWidthKmS, luminosityErgS | `Uncertain`: The 'u' form of 'single_epoch_log_mass_msun' (virial), with the standard deviation and the warning. Enums: 'line' is 'RM_AGN_LINE_*'. |
| `Agn.SphereOfInfluenceAngleArcsec` | massMsun, velocityDispersionKmS, distanceMpc | `double`: The angle in arcsec of the sphere of influence at a distance in Mpc. |
| `Agn.SphereOfInfluenceAngleArcsecU` | massMsun, velocityDispersionKmS, distanceMpc | `Uncertain`: The 'u' form of 'sphere_of_influence_angle_arcsec' (scaling), with the standard deviation and the warning. |
| `Agn.SphereOfInfluenceRadiusPc` | massMsun, velocityDispersionKmS | `double`: The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s. |
| `Agn.SphereOfInfluenceRadiusPcU` | massMsun, velocityDispersionKmS | `Uncertain`: The 'u' form of 'sphere_of_influence_radius_pc' (scaling), with the standard deviation and the warning. |
| `Agn.VirialLogMassMsun` | string setKey, lineWidthKmS, luminosityErgS | `double`: The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s. |
| `Agn.VirialLogMassMsunBudget` | string setKey, lineWidthKmS, luminosityErgS | `Budget`: The 'budget' form of 'virial_log_mass_msun' (virial), with the three parts of the uncertainty. The first argument is a calibration set, by key. |
| `Agn.VirialLogMassMsunU` | string setKey, lineWidthKmS, luminosityErgS | `Uncertain`: The 'u' form of 'virial_log_mass_msun' (virial), with the standard deviation and the warning. The first argument is a calibration set, by key. |
| `Agn.VirialProductMsun` | lagDays, lineWidthKmS | `double`: The virial product in solar masses of a lag in days and a line width in km/s. |
| `Agn.VirialProductMsunU` | lagDays, lineWidthKmS | `Uncertain`: The 'u' form of 'virial_product_msun' (virial), with the standard deviation and the warning. |
| `Agn.XrayBolometricCorrection` | luminosityBolErgS | `double`: The X-ray bolometric correction of a bolometric luminosity in erg/s. |
| `Agn.XrayBolometricCorrectionBudget` | luminosityBolErgS | `Budget`: The 'budget' form of 'xray_bolometric_correction' (bolometric), with the three parts of the uncertainty. |
| `Agn.XrayBolometricCorrectionU` | luminosityBolErgS | `Uncertain`: The 'u' form of 'xray_bolometric_correction' (bolometric), with the standard deviation and the warning. |
| `Agn.XrayLfPerDexMpc3` | logLuminosity210KevErgS, redshift | `double`: The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift. |
| `Agn.XrayLfPerDexMpc3U` | logLuminosity210KevErgS, redshift | `Uncertain`: The 'u' form of 'xray_lf_per_dex_mpc3' (lf), with the standard deviation and the warning. |
| `Agn.XrayLuminosityErgS` | fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex | `double`: The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index. |
| `Agn.XrayLuminosityErgSU` | fluxErgSCm2, luminosityDistanceMpc, redshift, photonIndex | `Uncertain`: The 'u' form of 'xray_luminosity_erg_s' (xray), with the standard deviation and the warning. |

## Functions left out

- `accretion_rate_msun_yr_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_msun_yr_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_msun_yr_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_msun_yr_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_msun_yr_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_msun_yr_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_thin_disc_msun_yr_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_thin_disc_msun_yr_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_thin_disc_msun_yr_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_thin_disc_msun_yr_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_thin_disc_msun_yr_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `accretion_rate_thin_disc_msun_yr_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_expected_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_expected_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_expected_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_expected_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_expected_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_expected_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `alpha_ox_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `binned_density`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_lf_per_dex_mpc3_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_lf_per_dex_mpc3_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_lf_per_dex_mpc3_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_lf_per_dex_mpc3_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_lf_per_dex_mpc3_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_lf_per_dex_mpc3_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_constant_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_constant_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_constant_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_continuum_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_continuum_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_continuum_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_continuum_erg_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_continuum_erg_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_continuum_erg_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_power_law_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_power_law_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_power_law_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_xray_erg_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_xray_erg_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `bolometric_luminosity_xray_erg_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `combined_class_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `combined_class_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `combined_class_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `combined_class_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `combined_class_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `combined_class_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `demarcation_excess_dex_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `demarcation_excess_dex_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `demarcation_excess_dex_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `demarcation_log_ratio_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `demarcation_log_ratio_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `demarcation_log_ratio_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `dimensionless_accretion_rate_thin_disc_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `dimensionless_accretion_rate_thin_disc_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `dimensionless_accretion_rate_thin_disc_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `dimensionless_accretion_rate_thin_disc_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `dimensionless_accretion_rate_thin_disc_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `dimensionless_accretion_rate_thin_disc_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `double_power_law_mag_parameters`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `double_power_law_per_dex_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `double_power_law_per_dex_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `double_power_law_per_dex_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `double_power_law_per_mag_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `double_power_law_per_mag_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `double_power_law_per_mag_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_accretion_rate_msun_yr_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_accretion_rate_msun_yr_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_accretion_rate_msun_yr_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_accretion_rate_msun_yr_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_accretion_rate_msun_yr_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_accretion_rate_msun_yr_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_erg_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_erg_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_erg_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_opacity_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_opacity_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_opacity_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_opacity_erg_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_opacity_erg_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_luminosity_opacity_erg_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_ratio_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_ratio_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_ratio_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_ratio_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_ratio_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `eddington_ratio_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_density_cm3_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_density_cm3_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_density_cm3_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_density_cm3_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_density_cm3_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_density_cm3_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_scattering_opacity_cm2_g_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_scattering_opacity_cm2_g_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_scattering_opacity_cm2_g_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_scattering_opacity_cm2_g_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_scattering_opacity_cm2_g_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_scattering_opacity_cm2_g_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_temperature_oiii_k_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_temperature_oiii_k_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_temperature_oiii_k_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_temperature_oiii_k_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_temperature_oiii_k_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `electron_temperature_oiii_k_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `gaussian_sum_velocities`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `hbeta_log_radius_light_days_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `hbeta_log_radius_light_days_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `hbeta_log_radius_light_days_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `hbeta_log_radius_light_days_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `hbeta_log_radius_light_days_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `hbeta_log_radius_light_days_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `host_log_mass_msun_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `host_log_mass_msun_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `host_log_mass_msun_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_balmer_msun_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_balmer_msun_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_balmer_msun_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_balmer_msun_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_balmer_msun_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_balmer_msun_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_oiii_msun_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_oiii_msun_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_oiii_msun_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_oiii_msun_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_oiii_msun_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `ionised_gas_mass_oiii_msun_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `irac_agn_selected_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `irac_agn_selected_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `irac_agn_selected_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `irac_agn_selected_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `irac_agn_selected_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `irac_agn_selected_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_cavity_power_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_cavity_power_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_cavity_power_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_10_kev_from_mir_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_10_kev_from_mir_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_10_kev_from_mir_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_10_kev_from_mir_erg_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_10_kev_from_mir_erg_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_10_kev_from_mir_erg_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_kev_erg_s_hz_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_kev_erg_s_hz_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_kev_erg_s_hz_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_kev_erg_s_hz_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_kev_erg_s_hz_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_luminosity_2_kev_erg_s_hz_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_luminosity_k_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_luminosity_k_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_luminosity_k_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_luminosity_v_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_luminosity_v_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_luminosity_v_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_mass_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_mass_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_bulge_mass_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_fundamental_plane_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_fundamental_plane_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_fundamental_plane_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_fundamental_plane_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_fundamental_plane_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_fundamental_plane_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_stellar_mass_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_stellar_mass_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_stellar_mass_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_velocity_dispersion_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_velocity_dispersion_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_mass_msun_from_velocity_dispersion_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_radio_core_luminosity_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_radio_core_luminosity_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_radio_core_luminosity_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_radio_core_luminosity_erg_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_radio_core_luminosity_erg_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `log_radio_core_luminosity_erg_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_after_growth_msun_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_after_growth_msun_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_after_growth_msun_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_after_growth_msun_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_after_growth_msun_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_after_growth_msun_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_outflow_rate_msun_yr_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_outflow_rate_msun_yr_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_outflow_rate_msun_yr_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_outflow_rate_msun_yr_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_outflow_rate_msun_yr_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `mass_outflow_rate_msun_yr_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `nii_class_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `nii_class_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `nii_class_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `nii_class_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `nii_class_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `nii_class_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `oi_class_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `oi_class_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `oi_class_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `oi_class_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `oi_class_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `oi_class_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `one_over_va_density`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_kinetic_power_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_kinetic_power_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_kinetic_power_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_kinetic_power_erg_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_kinetic_power_erg_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_kinetic_power_erg_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_max_velocity_km_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_max_velocity_km_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_max_velocity_km_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_max_velocity_km_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_max_velocity_km_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_max_velocity_km_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_momentum_rate_dyn_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_momentum_rate_dyn_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_momentum_rate_dyn_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_momentum_rate_dyn_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_momentum_rate_dyn_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `outflow_momentum_rate_dyn_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `power_law_band_ratio_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `power_law_band_ratio_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `power_law_band_ratio_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `profile_velocities`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_loudness_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_loudness_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_loudness_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_loudness_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_loudness_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_loudness_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_luminosity_w_hz_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_luminosity_w_hz_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_luminosity_w_hz_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_luminosity_w_hz_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_luminosity_w_hz_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radio_luminosity_w_hz_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radius_luminosity_log_radius_light_days_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radius_luminosity_log_radius_light_days_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `radius_luminosity_log_radius_light_days_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `rest_frame_lag_days_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `rest_frame_lag_days_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `rest_frame_lag_days_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `reverberation_log_mass_msun_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `reverberation_log_mass_msun_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `reverberation_log_mass_msun_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `reverberation_log_mass_msun_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `reverberation_log_mass_msun_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `reverberation_log_mass_msun_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `salpeter_time_yr_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `salpeter_time_yr_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `salpeter_time_yr_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `salpeter_time_yr_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `salpeter_time_yr_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `salpeter_time_yr_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sii_class_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sii_class_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sii_class_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sii_class_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sii_class_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sii_class_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `single_epoch_log_mass_msun_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `single_epoch_log_mass_msun_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `single_epoch_log_mass_msun_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `single_epoch_log_mass_msun_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `single_epoch_log_mass_msun_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `single_epoch_log_mass_msun_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_angle_arcsec_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_angle_arcsec_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_angle_arcsec_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_angle_arcsec_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_angle_arcsec_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_angle_arcsec_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_radius_pc_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_radius_pc_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_radius_pc_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_radius_pc_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_radius_pc_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `sphere_of_influence_radius_pc_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_log_mass_msun_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_log_mass_msun_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_log_mass_msun_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_product_msun_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_product_msun_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_product_msun_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_product_msun_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_product_msun_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `virial_product_msun_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_bolometric_correction_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_bolometric_correction_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_bolometric_correction_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_lf_per_dex_mpc3_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_lf_per_dex_mpc3_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_lf_per_dex_mpc3_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_lf_per_dex_mpc3_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_lf_per_dex_mpc3_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_lf_per_dex_mpc3_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_luminosity_erg_s_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_luminosity_erg_s_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_luminosity_erg_s_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_luminosity_erg_s_with_f32`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_luminosity_erg_s_with_i64`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.
- `xray_luminosity_erg_s_with_ratio`: left out because its inputs are arrays or its result is a record that this assembly does not map; use the C library for it.

## Release notes

- Unreleased: first version. All plain, `U`, `Budget` and `Batch` forms of the functions of the C header, except
  the functions of the section above.

## Technical notes

### Example

The gate runs this example and compares its output with the block under it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
