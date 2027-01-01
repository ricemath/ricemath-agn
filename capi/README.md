# C interface

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

See [the C API](../docs/c-api.md) for building and using the library.

## Number types

Plain calls take `double`. The `_f32` form takes `float` for real inputs and writes a `float`, calculated in double precision and rounded once. Classification results keep their integer code; overflow is an error.

The `_ratio` form takes `rm_ratio { int64_t num; int64_t den; }` for each real input. A zero denominator is an error. The exact lag formula writes an `rm_ratio` and refuses results whose numerator or denominator does not fit in `int64_t`. Other formulas round noninteger ratios once to `double` and retain the plain result type. Reduced integer inputs must fit exactly in `double`.

The `_i64` form takes `int64_t` for each real input and gives the same result type as `_ratio`. It is necessary because C converts `int64_t` to `double` silently, including above 2^53. An `int32_t` fits without loss. Rounded formulas refuse integers that double cannot hold exactly; the exact lag formula preserves them.

```c
float single;
rm_ratio exact;
rm_agn_rest_frame_lag_days_f32(30.0f, 0.5f, &single, NULL); /* status 0, single = 20 */
rm_agn_rest_frame_lag_days_ratio((rm_ratio){30, 1}, (rm_ratio){1, 2}, &exact, NULL); /* status 0, exact = {20, 1} */
rm_agn_rest_frame_lag_days_i64(30, 1, &exact, NULL); /* status 0, exact = {15, 1} */
```

Output storage stays unchanged after an error. Settings, calibration keys, enumerations and detail records keep their present C types. The [C form index](../docs/c-number-forms.tsv) records every shared-index row. Integer examples use the nearest integer when the list example is fractional.

The following shared-index functions have no added scalar C forms:

- `batch_kernel`, `force_scalar_kernel`, `virial_log_mass_msun_batch`, `single_epoch_log_mass_msun_batch`, `eddington_ratio_batch`, `bolometric_luminosity_continuum_erg_s_batch`, `nii_class_batch`, `sii_class_batch`, `oi_class_batch`, `double_power_law_per_dex_batch`, `double_power_law_per_mag_batch`, `bolometric_lf_per_dex_mpc3_batch`, `fraction`, `named_set_value`, `linear_from_log10`, `log10_from_linear`: the present C binding has no plain call.
- `xray_bolometric_correction`, `bolometric_luminosity_xray_erg_s`: f32 and ratio: generator cannot encode a successful example above solar luminosity within its i64 limit.
- `double_power_law_mag_parameters`, `one_over_va_density`, `binned_density`, `profile_velocities`, `gaussian_sum_velocities`: the present C list or structure binding cannot carry these forms without conversion storage.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
