# R array, budget and record calls

The R generator now exposes all fourteen C uncertainty budgets, all ten C batch calls,
the five array or record calls, and the two settings helpers requested by AGN-LANGUAGE-GAPS-R-1.
The signatures are in r/man/functions.Rd and the user descriptions are in r/README.md.

The new tests in r/tests/testthat/test-gaps.R replay the existing generated fixtures in
tests/data/plain_api.tsv, bolometric.tsv, virial.tsv, scaling.tsv, xray_radio.tsv and outflow.tsv.
Observed numeric replay differences passed the relative tolerance of 1e-12.
The complete R test run reports 792 passed, zero failed and zero skipped, including the Rust bit-reference replay. Budget input and settings uncertainty
combined are also compared with the existing uncertain calls; the total is checked against its three parts.
Settings fractions replay spec/config_cases.tsv. Error tests cover length mismatches,
a failed batch row, empty arrays, invalid component shapes, counts and fractions.

No mathematics, C header, Rust result or calibration was changed. Correlated propagation
forms remain outside this task. R counts accept exact nonnegative numbers through 2^53 - 1;
settings fractions also accept signed 64-bit integer strings.
