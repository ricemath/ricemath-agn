# C interface

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)



The C library has the functions of ricemath-agn as `rm_agn_<name>` exports. The header is
`capi/include/ricemath_agn.h`. It is made by `tools/gen_capi.py` from the sources in `capi/src/`; do not edit it by
hand. Each export gives the bits of the Rust function of the same name. The code allocates no memory, keeps no state
between calls and lets no panic cross the boundary.
The Fortran package in `fortran/` calls these exports through `iso_c_binding` (`fortran/src/ricemath_agn_c.f90` is
made by `tools/gen_fortran.py` from the header).

## Install

### Build and link

```sh
cargo build --release -p ricemath-agn-capi
```

This gives `target/release/libricemath_agn_capi.a` (static) and `libricemath_agn_capi.so` (shared; `.dylib` or `.dll`
on other systems). Compile and link a C99 program:

```sh
cc -std=c99 -Icapi/include prog.c target/release/libricemath_agn_capi.a -lm -ldl -lpthread -o prog
```

For the SIMD kernels of the batch calls, build with `--features simd` (`cargo build --release -p ricemath-agn-capi
--features simd`). The results have the same bits; only the speed changes.

## Use a prebuilt archive

The workflow `.github/workflows/c-release.yml` builds one archive for each of six targets and four more for the processor levels x86-64-v3 and x86-64-v4. It attaches the
archives and `SHA256SUMS.txt` to the release of a version tag (`v*` or `c-v*`). A start by hand builds the
archives but publishes none.

The names are `ricemath-agn-capi-<version>-<target>.tar.gz` (Linux and macOS) and `.zip` (Windows). The targets are
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin` and
`x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` (Windows on ARM). Each archive holds `include/ricemath_agn.h`, `lib/` with the static and shared library,
and the licence files.

### Which archive to take

Take the normal archive (no level in the name) unless you know that the processor has the level. It runs on each
processor of its target. The level archives end with `-<level>` before the extension, for example
`ricemath-agn-capi-0.1.0-x86_64-unknown-linux-gnu-x86-64-v3.tar.gz`. They are built without fused multiply-add, and the
fixtures are replayed on each one before it is packed, so the results have the same bits as the normal archive.
A level archive that the build machine could not run (x86-64-v4 needs AVX-512) is named in the release text.

| Archive | Targets | Use |
|---|---|---|
| normal (no suffix), recommended | the six targets above | any processor of the target |
| `-x86-64-v3` | Linux and Windows on x86-64 | processors with AVX2 and BMI2 |
| `-x86-64-v4` | Linux and Windows on x86-64 | processors with AVX-512 |

To see the level of a processor: on Linux run `grep -o -w -E 'avx2|bmi2|avx512f' /proc/cpuinfo | sort -u` (v3 needs
`avx2` and `bmi2`; v4 needs `avx512f`) or `/lib64/ld-linux-x86-64.so.2 --help | grep supported`. On Windows, the
Coreinfo tool or CPU-Z lists the AVX2 and AVX-512 flags.

The shared library carries its short name (`libricemath_agn_capi.so`, or `@rpath/libricemath_agn_capi.dylib` on macOS), not the folder where it was built. A program finds it through an rpath or a standard folder, for example `-Wl,-rpath,<folder>/lib` when it links, or a folder on `LD_LIBRARY_PATH` or `DYLD_LIBRARY_PATH` when it starts.

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing
tar -xzf ricemath-agn-capi-0.1.0-x86_64-unknown-linux-gnu.tar.gz
cc -std=c99 -I ricemath-agn-capi-0.1.0-x86_64-unknown-linux-gnu/include prog.c \
    ricemath-agn-capi-0.1.0-x86_64-unknown-linux-gnu/lib/libricemath_agn_capi.a -lm -ldl -lpthread -o prog
```

On Windows link `ricemath_agn_capi.dll.lib` and put the folder `lib` on `PATH` to load the DLL.

## Return codes

Each export returns an `int32_t` status. 0 is `RM_AGN_OK`. After a status other than 0 the outputs are unchanged
(a batch call with a bad element is the one exception, see below). The last argument of each call is a pointer to an
`rm_agn_detail`, or NULL. After an error it holds `kind` (the status), `argument` and `argument_len` (the name of
the input; static text, not zero-ended, NULL when there is none), `reason` and `reason_len`, and for a config error
`line`, `start` and `end`.

| Status | Name | Meaning |
|---|---|---|
| 0 | `RM_AGN_OK` | success |
| 1 | `RM_AGN_NULL_POINTER` | a pointer argument is NULL |
| 2 | `RM_AGN_INTERNAL` | an internal error |
| 3 | `RM_AGN_BAD_UTF8` | a text argument is not UTF-8 |
| 4 | `RM_AGN_MISALIGNED` | a pointer is not aligned |
| 5 | `RM_AGN_BUFFER_TOO_SMALL` | the buffer is too small; the needed size is given |
| 6 | `RM_AGN_LENGTH` | the length `n` of a batch call is too large for an array |
| 10 | `RM_AGN_OUT_OF_RANGE` | an argument is outside the range of the function |
| 11 | `RM_AGN_NOT_FINITE` | a result is not finite |
| 20 to 22 | `RM_AGN_BAD_STD_DEV`, `RM_AGN_BAD_CORRELATION`, `RM_AGN_UNAVAILABLE` | errors of the calls with uncertainty |
| 30 to 39 | `RM_AGN_CONFIG_*` | errors of the config text (key, set, number, range, syntax, ...) |

Read a status like this:

```c
rm_agn_detail detail;
int32_t status = rm_agn_eddington_luminosity_erg_s(-1.0, &out, &detail);
if (status != RM_AGN_OK) {
    printf("status %d, argument %.*s\n", (int)status, (int)detail.argument_len, detail.argument);
}
```

## The settings block

The settings are a block of bytes that the caller owns. Ask for its size and alignment, give memory, and fill it:

```c
size_t size = 0;
rm_agn_settings_size(&size, NULL);
void *settings = malloc(size);              /* malloc memory has the alignment of any standard type */
rm_agn_settings_default(settings, &detail); /* the default settings */
```

Use `rm_agn_settings_align` when the memory does not come from `malloc`. Each call with a `_with` ending, and each
batch call that reads a setting, takes the block as its first argument. A call only reads the block, so many
threads may read one block; a thread that changes a block needs a block of its own.

A `.yml` text goes in with `rm_agn_settings_apply_yaml(settings, text, text_len, &applied, &detail)`. The text has
the section `agn`; `applied` is the number of lines that were applied. On an error nothing changes and the detail
has the line of the wrong text:

```yaml
agn:
  constants.speed_of_light: 299792458
```

More functions for the block: `rm_agn_settings_get`, `_set`, `_set_fraction` (an exact `p/q`), `_set_named` (a
calibration set by its key), `_apply_env_text`, `_apply_env_var`, `_yaml` (writes the text of the block into a buffer
of the caller), `_fingerprint`, `_validate`, `_info_count` and `_info`. Text arguments are a pointer and a length in
bytes (UTF-8; no terminating zero needed).

## Plain calls

A plain call has the inputs as `double` (units as in `docs/pages/functions.md`: SI or no dimension when the name has
no unit; the unit is in the name otherwise, for example `mass_msun`, `luminosity_erg_s`, `line_width_km_s`), then
`double* out_value` and the detail. An enum (a line, a band) is an `int32_t` with the constants `RM_AGN_LINE_*`,
`RM_AGN_WIDTH_*`, `RM_AGN_BAND_*`; a class is an `int32_t` with `RM_AGN_CLASS_*`. The `_with` call takes the settings
block first. The calls of a calibration set take the key of the set (a pointer and a length). The `_u`, `_propagate`
and `_budget` calls give the result with a standard deviation (`rm_agn_uncertain`), a gradient or a budget; see the
header, where each export has a comment.

## Batch calls

Arrays of a catalogue are the usual input. A batch call has one pointer for each input array, one length `n` for
all of them, and a buffer of the caller for the results:

```c
int32_t rm_agn_eddington_ratio_batch(const void* settings, const double* luminosity_bol_erg_s,
    const double* mass_msun, size_t n, double* out_values, size_t* out_failed_index, rm_agn_detail* detail);
```

Result `out_values[i]` has the same bits as the plain call for element `i`. An input that is the same for the whole
array (a line, a band, the four parameters of a double power law) is one value, not an array.

Rules of every batch call:

- A pointer that is NULL while `n` is more than 0 gives `RM_AGN_NULL_POINTER`; a misaligned pointer gives
  `RM_AGN_MISALIGNED`; a length for which an array would be larger than `isize::MAX` bytes gives `RM_AGN_LENGTH`.
  The outputs are unchanged after each of these.
- With `n` equal to 0 the pointers may be NULL, the call writes nothing and returns `RM_AGN_OK`.
- An element for which the plain call gives an error gets NaN (`RM_AGN_CLASS_NONE`, which is -1, for a class). The
  other elements get their values. The call returns the status of the first such element, with its argument name in the
  detail and its index in `*out_failed_index` (a NULL pointer means the caller does not want it).
- The call reads no global state: threads that each have a settings block (or that share one block that nobody
  changes) and buffers of their own give the same bits as one thread.

| Export | Inputs (arrays) | Other inputs | Result |
|---|---|---|---|
| `rm_agn_virial_log_mass_msun_batch` | `line_width_km_s`, `luminosity_erg_s` | calibration set key (pointer, length) | log10 mass in solar masses |
| `rm_agn_single_epoch_log_mass_msun_batch` | `line_width_km_s`, `luminosity_erg_s` | settings, `line` (`RM_AGN_LINE_*`) | log10 mass in solar masses |
| `rm_agn_eddington_ratio_batch` | `luminosity_bol_erg_s`, `mass_msun` | settings | ratio, no unit |
| `rm_agn_bolometric_luminosity_continuum_erg_s_batch` | `luminosity_erg_s` (lambda L_lambda) | settings, `band` (`RM_AGN_BAND_*`) | erg/s |
| `rm_agn_nii_class_batch` | `log_nii_ha`, `log_oiii_hb` | settings | `int32_t` class |
| `rm_agn_sii_class_batch` | `log_sii_ha`, `log_oiii_hb` | settings | `int32_t` class |
| `rm_agn_oi_class_batch` | `log_oi_ha`, `log_oiii_hb` | settings | `int32_t` class |
| `rm_agn_double_power_law_per_dex_batch` | `log_luminosity` | `log_luminosity_star`, `phi_star`, `gamma_1`, `gamma_2` | per dex (unit of `phi_star`) |
| `rm_agn_double_power_law_per_mag_batch` | `absolute_magnitude` | `magnitude_star`, `phi_star_per_mag`, `alpha`, `beta` | per magnitude |
| `rm_agn_bolometric_lf_per_dex_mpc3_batch` | `log_luminosity_bol_erg_s`, `redshift` | settings | Mpc^-3 dex^-1 |

For the argument order see the header: the settings (or the key) come first, then the enums, the arrays, the single
values, `n`, the results, `out_failed_index` and the detail.

## Example

The program `capi/examples/batch.c` makes a settings block, applies a `.yml` text, calls two batch calls, and shows a
bad element and a length error.

```c
#include "ricemath_agn.h"
...
rm_agn_settings_default(settings, &detail);
rm_agn_settings_apply_yaml(settings, yaml, strlen(yaml), &applied, &detail);
rm_agn_eddington_ratio_batch(settings, luminosity_bol_erg_s, mass_msun, N, ratio, &failed, &detail);
```

Build and run it:

```sh
cargo build -p ricemath-agn-capi
cc -std=c99 -Icapi/include capi/examples/batch.c target/debug/libricemath_agn_capi.a -lm -ldl -lpthread -o batch
./batch
```

Its output starts with `settings default: ok`, `settings yaml: ok` and `lines applied: 1`; the rest is in
`capi/examples/batch.expected`.

## Java

The Java package `com.ricemath.agn` (`java/`) calls this interface with the Foreign Function and Memory API (Java 22 or later, no dependency). Its functions are generated from this header by `tools/gen_java.py`; see `java/README.md`.

## Excel XLL add-in

`excel-xll/` links the static library of this C interface into an XLL file for Excel (Windows, 64-bit). A function with arrays or structures is left out and named in `excel-xll/README.md`.

## Perl

`perl/` is the distribution `Math::RiceMath::Agn`. It opens `libricemath_agn_capi` with FFI::Platypus and uses the
functions of this header, with the settings parser of the C library. The `_budget` and `_batch` forms and the functions
with array or struct arguments are not in Perl; `perl/README.md` gives the reason for each.

## C#

The C# assembly `Ricemath.Agn` (`csharp/`) calls this C library with `LibraryImport`; see `csharp/README.md`.

The Excel (Office.js) package in `excel/` has an Excel function for each plain and `_u` call of this header; `excel/README.md` names the others with the reason.

## COBOL

`cobol/` calls this interface directly with `CALL "rm_agn_..."` (GnuCOBOL, `cobc -x -fstatic-call`). Only a function with a struct argument by value (the `_u` and `_budget` forms) has a wrapper, in `cobol/generated/rm_agn_cobol_shim.c`; `tools/gen_cobol.py` writes it from this header.

The MATLAB and GNU Octave package `ricemath.agn` (`matlab/`) calls this interface through one MEX gateway (`matlab/src/ricemath_agn_mex.c`); the table of the functions is generated from the header by `tools/gen_matlab.py`.

## Go

`go/` is a pure Go port: it does not call this interface. See `go/README.md`.

## Ada

`ada/` is the Ada library `ricemath_agn`. It is written in Ada and does not call this interface. See `ada/README.md`.

## Release notes

- 0.1.0-dev: first version. The static and shared library, the header `ricemath_agn.h`, the settings block, the plain and batch calls. Nothing is released yet.

## Technical notes

### C example

`tools/gate.sh` builds it as C99, runs it and compares the output with
`capi/examples/batch.expected`.

### Excel XLL generation

`tools/gen_excel_xll.py` reads `ricemath_agn.h` and writes the lists `excel-xll/src/udf_list.h` and `excel-xll/src/udf_u_list.h`; the gate fails when a committed file differs.

### Perl tests

`python3 -I tools/gen_perl.py
--check` and the Perl tests are part of the gate.

### COBOL tests

The gate builds and runs the tests of `cobol/tests/` and the example of `cobol/README.md`.

### Go coverage

Its test `go/coverage_test.go` reads the header `capi/include/ricemath_agn.h` and fails for each function that Go lacks and that `go/README.md` does not name with a reason.

### Ada coverage

The coverage test `ada/tests/test_coverage.adb` reads this header and lists each function that the library lacks.

## Number types

The plain calls take `double`. A name ending in `_f32` takes `float` for
real inputs and writes a `float` result, calculated in double precision and
rounded once. A classification result keeps its integer code. Overflow is an error.

A name ending in `_ratio` takes `rm_ratio { int64_t num; int64_t den; }`
for each real input. A zero denominator is an error. The exact lag formula
writes an `rm_ratio`; an exact result whose numerator or denominator does not
fit in `int64_t` is an error. Other formulas round noninteger ratios once to
`double` and write the same result type as the plain call. A ratio whose
reduced value is an integer must be representable exactly as `double`.

A name ending in `_i64` takes `int64_t` for each real input and gives the same
result type as `_ratio`. This form is necessary because C converts an
`int64_t` to `double` silently, including above 2^53. An `int32_t` fits in
`_i64` without loss. Rounded formulas refuse integers that double cannot
hold exactly; the exact lag formula can preserve them.

```c
float single;
rm_ratio exact;
rm_agn_rest_frame_lag_days_f32(30.0f, 0.5f, &single, NULL); /* status 0, single = 20 */
rm_agn_rest_frame_lag_days_ratio((rm_ratio){30, 1}, (rm_ratio){1, 2}, &exact, NULL); /* status 0, exact = {20, 1} */
rm_agn_rest_frame_lag_days_i64(30, 1, &exact, NULL); /* status 0, exact = {15, 1} */
```

Output storage stays unchanged after an error. Settings blocks, calibration
keys, enumeration arguments and detail records keep their present C types.
The [C form index](../docs/c-number-forms.tsv) records every shared-index row.
Examples of integer forms use the nearest integer when a list example is fractional.
The following shared-index functions have no added scalar C forms:

- `batch_kernel`: the present C binding has no plain call.
- `force_scalar_kernel`: the present C binding has no plain call.
- `virial_log_mass_msun_batch`: the present C binding has no plain call.
- `single_epoch_log_mass_msun_batch`: the present C binding has no plain call.
- `eddington_ratio_batch`: the present C binding has no plain call.
- `bolometric_luminosity_continuum_erg_s_batch`: the present C binding has no plain call.
- `nii_class_batch`: the present C binding has no plain call.
- `sii_class_batch`: the present C binding has no plain call.
- `oi_class_batch`: the present C binding has no plain call.
- `double_power_law_per_dex_batch`: the present C binding has no plain call.
- `double_power_law_per_mag_batch`: the present C binding has no plain call.
- `bolometric_lf_per_dex_mpc3_batch`: the present C binding has no plain call.
- `xray_bolometric_correction`: f32 and ratio: generator cannot encode a successful example above solar luminosity within its i64 limit.
- `bolometric_luminosity_xray_erg_s`: f32 and ratio: generator cannot encode a successful example above solar luminosity within its i64 limit.
- `fraction`: the present C binding has no plain call.
- `double_power_law_mag_parameters`: the present C list or structure binding cannot carry these forms without conversion storage.
- `one_over_va_density`: the present C list or structure binding cannot carry these forms without conversion storage.
- `binned_density`: the present C list or structure binding cannot carry these forms without conversion storage.
- `profile_velocities`: the present C list or structure binding cannot carry these forms without conversion storage.
- `gaussian_sum_velocities`: the present C list or structure binding cannot carry these forms without conversion storage.
- `named_set_value`: the present C binding has no plain call.
- `linear_from_log10`: the present C binding has no plain call.
- `log10_from_linear`: the present C binding has no plain call.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
