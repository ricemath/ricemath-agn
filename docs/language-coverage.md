# Language coverage

The language packages use the same C library, but some calls have names that fit the language. The table explains those names; `*` stands for the base function name, with the spelling used by that package. Functions that still need a binding are listed in [the remaining gaps](../tools/language_gaps/). The individual package pages describe arguments and results.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with `python3 -I tools/check_language_functions.py --write`. After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished functions.

| language | function | reason |
|---|---|---|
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
| perl | *_with | the name is the base function with the `settings` option; see `perl/lib/Math/RiceMath/Agn.pm`. |
| perl | *_u | the name is the base function with measured arguments or the `std_dev` option, dispatched through propagation; see `perl/lib/Math/RiceMath/Agn.pm`. |
| perl | *_propagate | the name is the base function with the `correlation` option; see `perl/lib/Math/RiceMath/Agn.pm`. |
| go | *_with | the name is the base function in CamelCase with a leading `Settings` argument; see `go/eddington.go` and the other formula modules. |
| java | *_with | the name is the base function overloaded with a final `Settings` argument; see `java/generated/com/ricemath/agn/Agn.java`. |
| excel | *_with | the name is the base worksheet function with the final settings text argument; see `excel/src/runtime.ts`. |
| wasm | *_with | the name is the base function in camelCase with a final `Settings` argument; see `wasm/js/runtime.js`. |
| wasm | *_u | the name is the base function in camelCase with measured arguments; see `wasm/js/runtime.js`. |
| ada | settings_default | the name is `Ricemath_Agn.Settings.Default_Settings`. |
| ada | settings_get | the name is `Ricemath_Agn.Settings.Get`. |
| ada | settings_set | the name is `Ricemath_Agn.Settings.Set`. |
| ada | settings_set_named | the name is `Ricemath_Agn.Settings.Set_Named`. |
| ada | settings_validate | the name is `Ricemath_Agn.Settings.Validate`. |
| ada | settings_apply_yaml | the name is `Ricemath_Agn.Settings.Apply_Yaml`. |
| ada | settings_yaml | the name is `Ricemath_Agn.Settings.Yaml`. |
| ada | settings_info | the name is `Ricemath_Agn.Settings.Describe`, which returns an array of setting information. |
| ada | settings_info_count | the name is `Ricemath_Agn.Settings.Describe`; the returned array carries its length. |
| go | settings_default | the name is `DefaultSettings`. |
| go | settings_get | the name is `Settings.Get`. |
| go | settings_set | the name is `Settings.Set`. |
| go | settings_set_named | the name is `Settings.SetNamed`. |
| go | settings_apply_yaml | the name is `Settings.ApplyYAML`. |
| go | settings_yaml | the name is `Settings.YAML`. |
| go | settings_info | the name is `Describe`, which returns a slice of setting information. |
| go | settings_info_count | the name is `Describe`; the returned slice carries its length. |
