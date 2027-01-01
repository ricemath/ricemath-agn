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
| go | settings_default | the name is `DefaultSettings`. |
| go | settings_get | the name is `Settings.Get`. |
| go | settings_set | the name is `Settings.Set`. |
| go | settings_set_named | the name is `Settings.SetNamed`. |
| go | settings_apply_yaml | the name is `Settings.ApplyYAML`. |
| go | settings_yaml | the name is `Settings.YAML`. |
| go | settings_info | the name is `Describe`, which returns a slice of setting information. |
| go | settings_info_count | the name is `Describe`; the returned slice carries its length. |
