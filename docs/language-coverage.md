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
| go | settings_set_fraction | the name is `Settings.SetFraction`. |
| go | settings_validate | the name is `Settings.Validate`. |
| go | settings_fingerprint | the value is the FNV-1a hash of the Rust config text, which lists each field in the order of the Rust tables, with the citation of each coefficient and fractions as `p/q`; `Settings.YAML` writes another text, so a hash of it would differ from the value of the C library and would not identify the same settings. |
