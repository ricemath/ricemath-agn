# Office.js budget, batch and settings coverage

The existing numerical base names now also have their C header `_BUDGET` and `_BATCH` forms in the `RICEMATH.AGN` namespace. The generated Excel README lists their signatures. Budgets take standard deviations after the plain inputs and return value, from_inputs, from_settings, scatter, total and note. Batches take ranges in the array positions of the C signature and return a column.

The added settings signatures are `SETTINGS_GET(key, [config_text])`, `SETTINGS_SET(key, value, [std_dev], [config_text])`, `SETTINGS_SET_NAMED(key, set_key, [config_text])` and `SETTINGS_FINGERPRINT([config_text])`. Setters return independent YAML text. The fingerprint is decimal text to preserve all 64 bits.

Replay tests use the generated `tests/data/plain_api.tsv` inputs and expected results for every added numerical form, with relative tolerance 1e-12 (absolute tolerance 1e-12 for values below one). Tests also compare budget uncertainty parts with the existing uncertain form, and replay numeric settings from `spec/config_cases.tsv`. Batch tests cover empty ranges, blanks and unequal lengths. The Office.js suite has 11 passing tests; TypeScript and the README example pass.

The coverage table identifies the existing YAML function name for applying text to default settings. Four C calls remain unavailable through the JavaScript Settings bridge: metadata records, their count, the exact integer fraction setter and the standalone validator. Exact fraction text can be supplied to the existing YAML parser. The numerical Rust implementation and C header are unchanged.
