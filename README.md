# ricemath-agn

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)


Formulas for active galactic nuclei with cited, settable constants and uncertainty.

This library holds the short formulas that a paper about active galactic nuclei (AGN) needs: Eddington quantities, black hole masses from line widths, bolometric corrections, X-ray and radio relations, scaling relations with the host galaxy, emission-line classification, outflow energetics and luminosity functions.

## Install

There is no release yet, so `cargo add ricemath-agn` does not work today. When the first release is out, you add the crate with:

```sh
cargo add ricemath-agn
```

For a system without the standard library, disable the default `std` feature in `Cargo.toml`:

```toml
ricemath-agn = { version = "0.1", default-features = false }
```

The `std` feature adds `std::error::Error` implementations for the error types; the mathematics is unchanged. The optional `simd` feature enables SIMD kernels for five batch calls.

## Quick start

This program finds a black hole mass from the H-beta line and the Eddington ratio of the nucleus.

```rust
use ricemath_agn::eddington::eddington_ratio;
use ricemath_agn::virial::{BroadLine, single_epoch_log_mass_msun};

fn main() {
    let log_mass = single_epoch_log_mass_msun(BroadLine::HBeta, 4000.0, 1.0e44).unwrap();
    let mass = 10f64.powf(log_mass);
    let ratio = eddington_ratio(4.0e45, mass).unwrap();
    println!("log10(M/Msun) = {log_mass:.2}, L_bol/L_Edd = {ratio:.3}");
}
```

It prints:

```text
log10(M/Msun) = 8.11, L_bol/L_Edd = 0.245
```

## Functions

[Task guides](docs/guide/index.md) lead from common questions to complete Rust and Python examples.

[Daily-work examples](docs/pages/examples.md) give three complete programs with units and output.

[docs/pages/functions.md](docs/pages/functions.md) lists each function with its units, its range and its result. [docs/validation-report.md](docs/validation-report.md) shows how each function was checked: the source of the expected values, the number of points and the largest difference.

## Why

For numeric inputs, `eddington_ratio` takes `f64`, `eddington_ratio_f32` takes `f32` and rounds the result one time, `eddington_ratio_u` takes measured numbers, and `eddington_ratio_ratio` takes integers and exact ratios. The ratio result is exact when the formula uses only arithmetic operations and whole powers; for other formulas it rounds each input ratio once to `f64`. A 64-bit integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`.

```rust
use ricemath_agn::eddington::{eddington_ratio, eddington_ratio_f32, eddington_ratio_ratio, eddington_ratio_u};
use ricemath_agn::{Measured, Settings};

let plain = eddington_ratio(1.0e45, 1.0e8).unwrap();
let single_round = eddington_ratio_f32(1.0e45_f32, 1.0e8_f32).unwrap();
let measured = eddington_ratio_u(&Settings::DEFAULT, Measured::exact(1.0e45), Measured::exact(1.0e8)).unwrap();
let exact_inputs = eddington_ratio_ratio(1_000_000_000_000_i64, 100_000_000_i64).unwrap();
```

Most papers in this field write these formulas again, with the constants typed by hand. Then two papers that use
"the same" relation can differ, and a reader cannot see why. This library does three things about that:

1. **You can see and change each constant.** A function holds only the form of a formula. Each number that a
   paper measured, fitted or chose is a setting with its citation. You change it as an attribute in your program,
   in a section `agn:` of a `.yml` file, or with a `RICEMATH_AGN_*` line of a `.env` file.
2. **Each result can have its uncertainty.** Each number is measured (a value and a standard deviation) or
   exact. The simple call uses plain numbers. One more call gives the standard deviation of the result, and for an
   estimate from a fitted relation you get the parts apart: from your inputs, from the coefficients of the
   relation, and the intrinsic scatter.
3. **It is small.** Rust, `no_std`, no memory allocation, two dependencies: `libm` (the elementary functions) and `ricemath-core` (fraction and measured-value types). Packages for Python, JavaScript, R, Java (`java/README.md`), Fortran, Perl (see `perl/README.md`), C# (`csharp/`), COBOL (see `cobol/README.md`), Ada (see `ada/README.md`), Go (see `go/README.md`), Excel (an XLL add-in, `excel-xll/`; Office.js, `excel/`) and other
   languages use the same core, so each language gives the same numbers.

The library also runs on small processors without an operating system (tested build: ARM Cortex-M4F and M7, Rust target `thumbv7em-none-eabihf`).

The library can write its full settings as text, with the citation of each value, and a short fingerprint of
them. You can print the fingerprint in a paper or attach the text, so that a reader can repeat the calculation.

## Whole columns in one call

For the columns of a catalogue, the module `batch` has calls that take one slice for each input and write the
results into a slice that you give. Each result has the same bits as the call for one row.

```rust
use ricemath_agn::Settings;
use ricemath_agn::batch::eddington_ratio_batch;
use ricemath_agn::eddington::eddington_ratio;

let luminosity = [1.0e45, 3.0e46, 2.0e44]; // bolometric, erg/s
let mass = [1.0e8, 2.0e9, 5.0e6]; // solar masses
let mut ratio = [0.0; 3];
eddington_ratio_batch(&Settings::DEFAULT, &luminosity, &mass, &mut ratio).unwrap();
assert_eq!(ratio[1], eddington_ratio(3.0e46, 2.0e9).unwrap());
```

A row with a bad value gets NaN, and the call returns the index of the first such row with its error.
`docs/pages/functions.md` lists the batch calls.

To give a value and a standard deviation and get both back, read
[numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md).

### The feature `simd`

The cargo feature `simd` is off by default. Turn it on in `Cargo.toml`:

```toml
ricemath-agn = { version = "0.1", features = ["simd"] }
```

With it, five batch calls (`eddington_ratio_batch`, `bolometric_luminosity_continuum_erg_s_batch`,
`nii_class_batch`, `sii_class_batch`, `oi_class_batch`) use AVX2 kernels on a processor that has AVX2, and NEON
kernels on ARM64. Your code does not change. The results do not change either: each result has the same bits
as the call for one row, with or without the feature. Without the feature the crate has no `unsafe` code.
`batch_kernel()` tells which kernel runs. `docs/benchmarks.md` has the measured times and the command that
repeats them.

## Licence

MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.

## Excel

The folder `excel/` has the same formulas as Excel (Office.js) custom functions in the namespace `RICEMATH.AGN`. See `excel/README.md`.

The MATLAB and GNU Octave package `ricemath.agn` (`matlab/`) has the same functions; see `matlab/README.md`.

The [bibliography](https://github.com/ricemath/ricemath-agn/blob/main/docs/pages/bibliography.md) names the source of each function.

The `Measured` type (a number with a standard deviation) is shared by the ricemath libraries; a value of it goes into any of them with no conversion.

## Release notes

No version is released yet. The main parts of the first version:

- The Eddington, virial mass, bolometric, X-ray and radio, scaling, line class, outflow and luminosity function modules, with the plain, uncertain and batch forms.
- Settings that hold each cited constant, read from code, a `.yml` file or `RICEMATH_AGN_*` variables.
- Packages for Python, JavaScript, R, Java, Go, Ada, Fortran, COBOL, Perl, C#, MATLAB and Excel.

The full list is in [CHANGELOG.md](CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
