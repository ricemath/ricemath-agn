<!-- user-page -->
# ricemath-agn for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

This page is for Visual Basic (VB.NET) on .NET 10 or newer. Visual Basic calls the assembly `Ricemath.Agn`
of the C# package: there is no second wrapper. VBA in Office is not covered. For Excel, use the page
[Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md).

## What it does

`ricemath-agn` has formulas for active galactic nuclei: black hole mass, accretion, line classes and
luminosity functions. Each number that a paper measured or chose is a setting with a citation, so you can say
which numbers you used.

## Install

You need the .NET SDK 10 and a Rust toolchain. Build the C library from the source folder:

```sh
cargo build --release -p ricemath-agn-capi
```

Add a project reference to the C# assembly in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/Ricemath.Agn.csproj" />
</ItemGroup>
```

Set `RICEMATH_AGN_CAPI_DIR` to the folder with the built C library, for example `target/release`. The file is
`libricemath_agn_capi.so` (`ricemath_agn_capi.dll` on Windows, `libricemath_agn_capi.dylib` on macOS). This is
the same as on the page [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md).
The assembly has no package dependency.

## A first call

```vb
Imports System
Imports System.Globalization
Imports Ricemath.Agn

Namespace Example
    Public Module Program
        Public Sub Main()
            Dim ratio As Double = Agn.EddingtonRatio(1.0E+46, 1.0E+8)
            Console.WriteLine("Eddington ratio: " & ratio.ToString("G6", CultureInfo.InvariantCulture))

            Dim u As Uncertain = Agn.EddingtonRatioU(New Measured(1.0E+46, 2.0E+45), New Measured(1.0E+8, 1.0E+7))
            Console.WriteLine("With uncertainty: " & u.Value.ToString("G6", CultureInfo.InvariantCulture) &
                              " +- " & u.StdDev.ToString("G3", CultureInfo.InvariantCulture))

            Try
                Agn.EddingtonRatio(-1.0, 1.0E+8)
            Catch e As AgnException
                Console.WriteLine("Error kind: " & e.Kind & ", argument: " & e.Argument)
            End Try
        End Sub
    End Module
End Namespace
```

```output
Eddington ratio: 0.795504
With uncertainty: 0.795504 +- 0.178
Error kind: OutOfRange, argument: luminosity_bol_erg_s
```

## Errors

A function that gets an input that the library refuses throws `AgnException`. Catch it with `Catch e As AgnException`.
`e.Kind` names the error (`OutOfRange`, `NotFinite`, `BadStdDev`, `BadCorrelation`, `UnknownKey` and so on),
`e.Argument` names the input, and `e.Reason` gives the words. The program does not stop.

## Results with a standard deviation

Each function with an uncertain form has a method with the suffix `U`. Give each input as
`New Measured(value, stdDev)`. A plain `Double` is an exact number. The result is `Uncertain`. It has `Value`,
`StdDev`, `Warning` and `WarningInput`. `Warning` is `None`, `NearLimit` or `OutsideCalibration`, and
`WarningInput` names the input that caused it. A method with the suffix `Budget` gives `Budget`, which splits the
uncertainty into `FromInputs`, `FromSettings` and `Scatter`, and gives `Total`.

## Arrays

A method with the suffix `Batch` takes arrays of the same length and gives an array.

## Functions

Each name below is a method of `Agn` in the assembly. The full table, with all inputs and results, is in the
table of [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md). The names and the
units are the same. See also `docs/pages/functions.md`.

<!-- functions:start -->
| Method | Inputs | Result |
|---|---|---|
| `Agn.EddingtonLuminosityErgS` | massMsun | `Double`: Eddington luminosity in erg/s. |
| `Agn.EddingtonRatio` | luminosityBolErgS, massMsun | `Double`: Eddington ratio. |
| `Agn.EddingtonRatioU` | luminosityBolErgS, massMsun | `Uncertain`: Eddington ratio with its standard deviation. |
| `Agn.EddingtonRatioBatch` | luminosityBolErgS(), massMsun() | `Double()`: Eddington ratio for each pair. |
| `Agn.AccretionRateMsunYr` | luminosityBolErgS | `Double`: Accretion rate in Msun/yr. |
| `Agn.AlphaOx` | luminosity2500ErgSHz, luminosity2KevErgSHz | `Double`: Optical to X-ray spectral index. |
| `Agn.DoublePowerLawPerDex` | logLuminosity, logLuminosityStar, phiStar, gamma1, gamma2 | `Double`: Double power law per dex. |
| `Agn.HbetaLogRadiusLightDaysBudget` | luminosity5100ErgS | `Budget`: Log radius in light days of the H-beta region, with the parts of the uncertainty. |
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
