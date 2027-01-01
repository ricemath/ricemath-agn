# Excel XLL language gaps

The add-in now exposes these worksheet signatures:

- `RMAGN_SETTINGS_SET(key, value, [std_dev])`: update a numeric default, returning zero.
- `RMAGN_SETTINGS_SET_FRACTION(key, num, den)`: update an exact fractional default, returning zero. The two integers are text cells, parsed as signed 64-bit integers and checked by the C library.
- `RMAGN_SETTINGS_SET_NAMED(key, set_key)`: select a default calibration or constants set, returning zero.
- `RMAGN_SETTINGS_VALIDATE([settings])`: validate defaults with optional configuration text, returning zero.
- `RMAGN_SETTINGS_FINGERPRINT([settings])`: return the settings fingerprint as 16 hexadecimal characters.

The C host tests replay the generated numeric, fractional and named settings examples in `tests/data/plain_api.tsv`. Numeric results and standard deviations match those fixtures exactly. The host tests also replay all numeric and named defaults in `spec/settings.tsv`, compare fingerprints bit for bit with the C API, and check failures and signed integer boundaries against the C API. Existing reference formula and configuration replays remain in the host test.

The XLL interface retains its scalar formula dispatcher and its value/standard-deviation/warning uncertainty row. The 29 assigned C array and record calls have individual technical explanations in `docs/language-coverage.md` and the generated XLL user page. Batch callers can fill the scalar worksheet formula down rows; C budget records cannot retain their separated uncertainty components in the existing `_U` result row. The C library remains available for the array and record interfaces.
