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
