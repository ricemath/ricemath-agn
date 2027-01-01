# Language coverage

The language packages use the same C library, but some calls have names that fit the language. The table explains those names; `*` stands for the base function name, with the spelling used by that package. Functions that still need a binding are listed in [the remaining gaps](../tools/language_gaps/). The individual package pages describe arguments and results.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with `python3 -I tools/check_language_functions.py --write`. After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished functions.

| language | function | reason |
|---|---|---|
| excel | *_with | the name is the base worksheet function with the final settings text argument; see `excel/src/runtime.ts`. |
| excel | settings_apply_yaml | the name is `RICEMATH.AGN.SETTINGS_FROM_YAML` for applying YAML to default settings; worksheets pass settings as YAML text rather than mutable C handles. |
| excel | settings_info | the WebAssembly JavaScript bridge exposes setting values, but has no binding for the C metadata records (unit, citation, locator and exact flag); `SETTINGS_DESCRIBE` lists values and standard deviations only. |
| excel | settings_info_count | the WebAssembly JavaScript bridge has no binding for the C metadata record list or its count; the row count of `SETTINGS_DESCRIBE` counts values rather than metadata records. |
| excel | settings_set_fraction | the JavaScript Settings bridge has no exact integer fraction setter; Excel numeric cells cannot preserve the C setter's full integer range. Pass exact fraction text through `SETTINGS_FROM_YAML` instead. |
| excel | settings_validate | the JavaScript Settings bridge has no binding for the standalone C validator; settings text is checked by `SETTINGS_FROM_YAML` and individual changes by the worksheet setters. |
| python | *_with | the name is the base function with the `settings=` argument; see `python/pyrmathagn/_runtime.py`. |
| python | *_u | the name is the base function with measured arguments; see `python/pyrmathagn/_runtime.py`. |
| python | *_propagate | the name is the base function with the `correlation=` argument; see `python/pyrmathagn/_runtime.py`. |
| matlab | *_with | the name is the base function with the `'settings', s` option; see `matlab/+ricemath/+agn/engine_.m`. |
| matlab | *_u | the name is the base function with measured arguments or additional outputs; see `matlab/+ricemath/+agn/engine_.m`. |
| matlab | *_propagate | the name is the base function with the `'correlation', matrix` option; see `matlab/+ricemath/+agn/engine_.m`. |
| matlab | accretion_rate_thin_disc_msun_yr_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | binned_density | The MEX element-wise dispatcher cannot reduce a count and the node and volume slices to one uncertain density result; call the C library for this aggregate operation. See `matlab/README.md`. |
| matlab | bolometric_lf_per_dex_mpc3_batch | the name is `ricemath.agn.bolometric_lf_per_dex_mpc3` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | bolometric_luminosity_constant_erg_s_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | bolometric_luminosity_continuum_erg_s_batch | the name is `ricemath.agn.bolometric_luminosity_continuum_erg_s` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | bolometric_luminosity_xray_erg_s_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | dimensionless_accretion_rate_thin_disc_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | double_power_law_mag_parameters | The MEX scalar dispatcher returns one value, not the three-field magnitude-parameter record; call the C library for this conversion. See `matlab/README.md`. |
| matlab | double_power_law_per_dex_batch | the name is `ricemath.agn.double_power_law_per_dex` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | double_power_law_per_mag_batch | the name is `ricemath.agn.double_power_law_per_mag` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | eddington_ratio_batch | the name is `ricemath.agn.eddington_ratio` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | gaussian_sum_velocities | The MEX scalar dispatcher has no marshaller for an array of Gaussian-component records or the line-velocity result record; call the C library for this aggregate operation. See `matlab/README.md`. |
| matlab | hbeta_log_radius_light_days_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | host_log_mass_msun_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | log_cavity_power_erg_s_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | log_luminosity_2_kev_erg_s_hz_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | log_mass_msun_from_fundamental_plane_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | log_radio_core_luminosity_erg_s_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | nii_class_batch | the name is `ricemath.agn.nii_class` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | oi_class_batch | the name is `ricemath.agn.oi_class` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | one_over_va_density | The MEX element-wise dispatcher cannot reduce a volume slice to one uncertain density result; call the C library for this aggregate operation. See `matlab/README.md`. |
| matlab | profile_velocities | The MEX scalar dispatcher has no marshaller for the two profile slices and the line-velocity result record; call the C library for this aggregate operation. See `matlab/README.md`. |
| matlab | radius_luminosity_log_radius_light_days_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | sii_class_batch | the name is `ricemath.agn.sii_class` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | single_epoch_log_mass_msun_batch | the name is `ricemath.agn.single_epoch_log_mass_msun` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | single_epoch_log_mass_msun_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | virial_log_mass_msun_batch | the name is `ricemath.agn.virial_log_mass_msun` with array arguments; scalar arguments are broadcast and other arguments must have the same size. Errors raise a MATLAB exception at the first bad element. |
| matlab | virial_log_mass_msun_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| matlab | xray_bolometric_correction_budget | The result is a record with three parts; use the uncertain form (two outputs) for the total. See the technical exclusions in `matlab/README.md`. |
| perl | accretion_rate_thin_disc_msun_yr_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | bolometric_lf_per_dex_mpc3_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | bolometric_luminosity_constant_erg_s_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | bolometric_luminosity_continuum_erg_s_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | bolometric_luminosity_xray_erg_s_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | dimensionless_accretion_rate_thin_disc_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | double_power_law_per_dex_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | double_power_law_per_mag_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | eddington_ratio_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | hbeta_log_radius_light_days_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | host_log_mass_msun_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | log_cavity_power_erg_s_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | log_luminosity_2_kev_erg_s_hz_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | log_mass_msun_from_fundamental_plane_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | log_radio_core_luminosity_erg_s_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | nii_class_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | oi_class_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | radius_luminosity_log_radius_light_days_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | sii_class_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | single_epoch_log_mass_msun_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | single_epoch_log_mass_msun_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | virial_log_mass_msun_batch | a call for C arrays; in Perl, call the plain function in a loop. |
| perl | virial_log_mass_msun_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | xray_bolometric_correction_budget | the C function takes a struct by value, which FFI::Platypus cannot pass the same way on each platform; use the uncertainty form with `std_dev` for the total. |
| perl | *_with | the name is the base function with the `settings` option; see `perl/lib/Math/RiceMath/Agn.pm`. |
| perl | *_u | the name is the base function with measured arguments or the `std_dev` option, dispatched through propagation; see `perl/lib/Math/RiceMath/Agn.pm`. |
| perl | *_propagate | the name is the base function with the `correlation` option; see `perl/lib/Math/RiceMath/Agn.pm`. |
| go | *_with | the name is the base function in CamelCase with a leading `Settings` argument; see `go/eddington.go` and the other formula modules. |
| java | *_with | the name is the base function overloaded with a final `Settings` argument; see `java/generated/com/ricemath/agn/Agn.java`. |
| wasm | *_with | the name is the base function in camelCase with a final `Settings` argument; see `wasm/js/runtime.js`. |
| wasm | *_u | the name is the base function in camelCase with measured arguments; see `wasm/js/runtime.js`. |
| ada | settings_default | the name is `Ricemath_Agn.Settings.Default_Settings`. |
| ada | settings_fingerprint | the name is `Ricemath_Agn.Settings.Fingerprint`; FNV-1a of the Ada YAML text, whose number formatting differs from Rust. |
| ada | settings_get | the name is `Ricemath_Agn.Settings.Get`. |
| ada | settings_set | the name is `Ricemath_Agn.Settings.Set`. |
| ada | settings_set_fraction | the name is `Ricemath_Agn.Settings.Set_Fraction`. |
| ada | settings_set_named | the name is `Ricemath_Agn.Settings.Set_Named`. |
| ada | settings_validate | the name is `Ricemath_Agn.Settings.Validate`. |
| ada | settings_apply_yaml | the name is `Ricemath_Agn.Settings.Apply_Yaml`. |
| ada | settings_yaml | the name is `Ricemath_Agn.Settings.Yaml`. |
| ada | settings_info | the name is `Ricemath_Agn.Settings.Describe`, which returns an array of setting information. |
| ada | settings_info_count | the name is `Ricemath_Agn.Settings.Describe`; the returned array carries its length. |
| excel-xll | accretion_rate_thin_disc_msun_yr_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | binned_density | C arrays and result records have no worksheet conversion in the scalar dispatcher; use the C library. |
| excel-xll | bolometric_lf_per_dex_mpc3_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | bolometric_luminosity_constant_erg_s_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | bolometric_luminosity_continuum_erg_s_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | bolometric_luminosity_xray_erg_s_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | dimensionless_accretion_rate_thin_disc_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | double_power_law_mag_parameters | C arrays and result records have no worksheet conversion in the scalar dispatcher; use the C library. |
| excel-xll | double_power_law_per_dex_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | double_power_law_per_mag_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | eddington_ratio_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | gaussian_sum_velocities | C arrays and result records have no worksheet conversion in the scalar dispatcher; use the C library. |
| excel-xll | hbeta_log_radius_light_days_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | host_log_mass_msun_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | log_cavity_power_erg_s_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | log_luminosity_2_kev_erg_s_hz_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | log_mass_msun_from_fundamental_plane_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | log_radio_core_luminosity_erg_s_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | nii_class_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | oi_class_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | one_over_va_density | C arrays and result records have no worksheet conversion in the scalar dispatcher; use the C library. |
| excel-xll | profile_velocities | C arrays and result records have no worksheet conversion in the scalar dispatcher; use the C library. |
| excel-xll | radius_luminosity_log_radius_light_days_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | sii_class_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | single_epoch_log_mass_msun_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | single_epoch_log_mass_msun_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | virial_log_mass_msun_batch | The C call uses input/output arrays and a failed-row index; the worksheet scalar dispatcher has no array-result or failed-index conversion. Fill the base worksheet formula down the rows. |
| excel-xll | virial_log_mass_msun_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| excel-xll | xray_bolometric_correction_budget | The C rm_agn_budget record separates input, settings, scatter and total uncertainty; the worksheet _U row has only value, standard deviation and warning, so cannot retain this record. |
| go | settings_default | the name is `DefaultSettings`. |
| go | settings_get | the name is `Settings.Get`. |
| go | settings_set | the name is `Settings.Set`. |
| go | settings_set_named | the name is `Settings.SetNamed`. |
| go | settings_apply_yaml | the name is `Settings.ApplyYAML`. |
| go | settings_yaml | the name is `Settings.YAML`. |
| go | settings_info | the name is `Describe`, which returns a slice of setting information. |
| go | settings_info_count | the name is `Describe`; the returned slice carries its length. |
| go | settings_set_fraction | the name is `Settings.SetFraction`. |
| go | settings_validate | the name is `Settings.Validate`. |
| go | settings_fingerprint | the value is the FNV-1a hash of the Rust config text, which lists each field in the order of the Rust tables, with the citation of each coefficient and fractions as `p/q`; `Settings.YAML` writes another text, so a hash of it would differ from the value of the C library and would not identify the same settings. |

| wasm | *_f32 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| python | *_f32 | the forms of this language come with its own task |
| python | *_ratio | the forms of this language come with its own task |
| python | *_i64 | the forms of this language come with its own task |
| go | *_f32 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_f32 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_f32 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_f32 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_f32 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_f32 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_f32 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_f32 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_f32 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_f32 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_f32 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
