<!-- user-page -->
# @ricemath/agn

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

Formulas for active galactic nuclei (black hole mass, bolometric luminosity, Eddington ratio, line
classes and more) for JavaScript and TypeScript. The mathematics is the Rust crate `ricemath-agn`,
built as WebAssembly. You get plain JavaScript values: numbers, objects and typed arrays, never
memory addresses. The same functions are in the Fortran package (`fortran/README.md`).

## Install

```bash
npm install @ricemath/agn
```

The package holds its WebAssembly file (`ricemath_agn.wasm`). Call `init()` with no argument and it loads
that file: in Node with `node:fs/promises`, in a browser with `fetch`. No build step is needed.

```javascript
import { init, eddingtonRatio } from "@ricemath/agn";

await init(); // loads ricemath_agn.wasm from the package
console.log(eddingtonRatio(1e45, 1e8));
```

The package reads no environment. When you want your own settings, give it the text of a config file or
of environment lines. You can also give `init` the bytes of the module yourself (`init(bytes)`). In Node:

```javascript
await init(readFileSync(new URL("./ricemath_agn.wasm", import.meta.url)));      // the module, from bytes
const settings = Settings.fromEnvText(Object.entries(process.env).map(([k, v]) => `${k}=${v}`).join("\n"));
```

## Example

```js
import { readFileSync } from "node:fs";
import { init, eddingtonRatio, Settings } from "@ricemath/agn";

await init(readFileSync(new URL("./ricemath_agn.wasm", import.meta.url)));

// Plain arguments, or one object with the Rust argument names.
console.log(eddingtonRatio(1e45, 1e8).toPrecision(6));
console.log(eddingtonRatio({ luminosity_bol_erg_s: 1e45, mass_msun: 1e8 }).toPrecision(6));

// An argument {value, stdDev} gives an uncertain result.
const u = eddingtonRatio({ luminosity_bol_erg_s: { value: 1e45, stdDev: 1e44 }, mass_msun: 1e8 });
console.log(u.value.toPrecision(6), u.stdDev.toPrecision(3), u.warning);

// Your own settings, from the text of a .env file (here a literal).
const settings = Settings.fromEnvText("RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT=3e8\n");
console.log(settings.get("constants.speed_of_light"));
console.log(eddingtonRatio({ luminosity_bol_erg_s: 1e45, mass_msun: 1e8, settings }).toPrecision(6));
settings.free();

// An error is an exception with kind, argument name and reason.
try {
  eddingtonRatio(-1, 1e8);
} catch (e) {
  console.log(e.kind, e.argument);
}
```

```text
0.0795504
0.0795504
0.0795504 0.00796 null
{"value":300000000,"stdDev":0}
0.0794953
OutOfRange luminosity_bol_erg_s
```

## Names

- Each Rust function `eddington_ratio` is `eddingtonRatio`. The `_with` form is the same function with a
  `settings` argument (an object of the class `Settings`, as a last plain argument or as the key `settings`).
- An argument `{value, stdDev}` calls the `_u` form and returns `{value, stdDev, warning}`.
  `warning` is null or `{kind: "nearLimit" | "outsideCalibration", input}`.
- `name + "Budget"` gives the three sources of uncertainty and their total.
- `name + "Batch"` takes arrays and gives a `Float64Array` (or an `Int32Array` for classes). An error has
  the `index` of the first wrong element.
- A code (line, band, class, doublet) is a number. The objects `Line`, `GasLine`, `Width`, `Band`, `Class`,
  `Doublet` and `Warning` name them.
- The calls `_propagate` (correlations and gradients) are not in this version.

## Number types

Each function takes and gives a plain JavaScript `number`. Two more forms exist for the functions that
have them. Add the ending to the name.

- `nameF32` takes numbers and rounds each one to single precision (`Math.fround`) before the call. Its result is
  a single-precision number.
- `nameRatio` takes each real argument as a `bigint` or as `{ num, den }` with `bigint` parts. You can mix both.
  A whole number goes in as a `bigint`. A `bigint` that is not in the range of a 64-bit integer is an error.
  A plain `number` is an error: it cannot hold a large integer exactly. The library also refuses an integer that
  a double cannot hold exactly (for example 2^53 + 1), and a denominator of 0. An exact result is `{ num, den }`;
  each other result is a `number`.

```js
eddingtonRatio(1e38, 1e8);
eddingtonRatioF32(1e38, 1e8);
eddingtonRatioRatio(4000000000000000000n, 100000000n);
eddingtonRatioRatio({ num: 8000000000000000000n, den: 2n }, 100000000n);
restFrameLagDaysRatio({ num: 30n, den: 1n }, { num: 1n, den: 2n });
```

```text
7.955036943367221e-9
7.955036629425649e-9
3.182014777346889e-28
3.182014777346889e-28
{ num: 20n, den: 1n }
```

A value above the range of `f32` is an error (`eddingtonRatioF32(1e45, 1e8)` throws `OutOfRange`).
A whole number has no form of its own: pass it as a `bigint` to `nameRatio`. The `_with` forms use the
`settings` argument, as for the plain function.

The list `docs/number-forms.tsv` says which functions have no such form. The reasons, in short:

- A function with a list, a structure or a measured value as input has no `F32` or `Ratio` form, because
  the C library has none (an argument that is a list or a record needs memory that the library does not
  allocate). Example: `gaussianSumVelocities`.
- `fractionF32`: the function has no real parameter, so no form exists in the C library.
- `fractionF32` is not in the C library (see above). The other names below are also not in the C library,
  because an argument is a list or the result is a record: `doublePowerLawMagParametersF32`,
  `doublePowerLawMagParametersRatio`, `oneOverVaDensityF32`, `oneOverVaDensityRatio`, `binnedDensityF32`,
  `binnedDensityRatio`, `profileVelocitiesF32` and `profileVelocitiesRatio`.
- A function with no real number, or whose output is a batch, has no form. Example: the `Batch` functions.
- The functions `xrayBolometricCorrection` and `bolometricLuminosityXrayErgS` have no `F32` or `Ratio` form:
  the list has no example that the integer range can hold.
- `namedSetValue`, `linearFromLog10` and `log10FromLinear` have no `F32` or `Ratio` form: a measured value
  is their input or output.

## Settings

`new Settings()` has the defaults. `get(key)`, `set(key, value, stdDev)`, `setNamed(key, setKey)`,
`Settings.fromYaml(text)`, `Settings.fromEnvText(text)`, `yaml()` and `fingerprint()` (a `bigint`).
Call `free()` when a `Settings` object is no longer used.

## Errors and memory

An `AgnError` has `kind` (for example `OutOfRange`, `BadStdDev`, `UnknownKey`), `argument`, `reason`
and, for config text, `line`. The memory of each call goes back after the call, also after an error:
`memoryBlocks()` counts the blocks that are not back (the blocks of your `Settings` objects included).

## Types

`index.d.ts` has the types of all functions and is checked with `tsc --strict`.

The same library is available in C# (`csharp/README.md`).

Licence: MIT OR Apache-2.0.

## Other languages

The same functions are in an Excel XLL add-in over the C library (`excel-xll/README.md`) with the same names in capitals (`RMAGN_` first), the same settings and the same errors.
The same library is also available for Java: see `java/README.md`.

The same library is also in Perl: see `perl/README.md`.

The Excel (Office.js) package `excel/` uses this package: see `excel/README.md`.

See also the COBOL package for GnuCOBOL in `cobol/README.md`: the same functions, settings and errors.
See also the Ada library in `ada/README.md`: the same settings and error kinds, with the Eddington functions.

The MATLAB and GNU Octave package has the same function names and settings: see `matlab/README.md`.

The Go package `agn` (`go/README.md`) is pure Go and does not use this module; it has the same functions, settings and errors.

## Release notes

- 0.1.0-dev: first version. Each function with its uncertain forms, the settings and the errors. Nothing is released yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
