<!-- user-page -->
# RICEMATH.AGN for Excel (Office.js)

This package gives the formulas of the ricemath AGN library as Excel custom functions in the namespace
`RICEMATH.AGN`. It uses the WebAssembly build of the library. The same names, settings and errors are in the
Python and JavaScript packages.

## Install

1. Build the WebAssembly file from the source folder: `sh wasm/build.sh`. It makes `wasm/ricemath_agn.wasm`.
2. Copy the folder `excel/` and the file `ricemath_agn.wasm` into your add-in project.
3. Load the manifest `excel/generated/manifest.xml` in Excel. The file `excel/generated/functions.json` names each function.
4. In the code of your add-in, call `await start(bytes)` once, then `register(CustomFunctions)`.

## Example

```js
import fs from "node:fs";
import { start, functions } from "@ricemath/agn-excel";

await start(fs.readFileSync("ricemath_agn.wasm"));
const f = (id, ...args) => functions.get(id)(...args);
console.log(f("EDDINGTON_RATIO", 1e45, 1e8));
console.log(f("EDDINGTON_RATIO_U", 1e45, 1e8, 1e44, 0));
try {
  f("EDDINGTON_RATIO", -1, 1e8);
} catch (e) {
  console.log(e.code, e.message);
}
```

```text
0.0795503694336722
[[0.0795503694336722,0.007955036943367222,""]]
#NUM! OutOfRange (luminosity_bol_erg_s)
```

## Read an error

A wrong input gives `#NUM!` (a number outside the range of the function, or not finite) or `#VALUE!` (a missing
argument, wrong type of argument, or wrong config text). The message names the error kind and the argument, for
example `OutOfRange (luminosity_bol_erg_s)`. The add-in does not stop: only that cell shows the error.

## Give an uncertainty

A function with the ending `_U` takes the plain inputs, then one standard deviation for each measured input in the
same order. It gives one row with three cells: `value`, `std_dev` and `note`. `note` is empty, or says
`nearLimit` or `outsideCalibration` with the name of the input. The rules are in `spec/uncertainty.md`. An input with
standard deviation 0 is exact. Give the result a range of 3 cells (a dynamic array).

## Settings

A function that uses a constant of a paper takes an optional last argument: config text. A text with a colon is YAML
(see `docs/pages/settings.md`), for example `agn:\n  constants.speed_of_light: 3e8`. A text of lines `NAME=value`
is the environment form with the names `RICEMATH_AGN_*`. The parser is the one of the C library.
Excel cannot read a file, so give the text of the file in a cell.

| Function | Result |
|---|---|
| `RICEMATH.AGN.SETTINGS_DEFAULT()` | the default settings as YAML text |
| `RICEMATH.AGN.SETTINGS_FROM_YAML(config_text)` | the settings after YAML text, as YAML text |
| `RICEMATH.AGN.SETTINGS_FROM_ENV(env_text)` | the settings after lines `NAME=value`, as YAML text |
| `RICEMATH.AGN.SETTINGS_SET_DEFAULT(config_text)` | sets the settings of each function that has no settings argument; an empty text goes back to the defaults |
| `RICEMATH.AGN.SETTINGS_YAML([config_text])` | writes the settings as YAML text |
| `RICEMATH.AGN.SETTINGS_DESCRIBE([config_text])` | rows of key, value and standard deviation |

## Functions

Units are in the names of the inputs. A range of cells is a list of numbers.

| Function | Result | Valid range |
|---|---|---|
@FUNCTIONS@

## Functions that are not in Excel

@NOTWRITTEN@

## Release notes

- 0.1.0: first version. Plain and `_U` functions, settings from YAML and from environment text.
