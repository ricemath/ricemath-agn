# C number forms

The C generator reads `docs/number-forms.tsv` and writes the declarations,
Rust exports, example tests and `docs/c-number-forms.tsv`. The exported names
append `_f32`, `_ratio` or `_i64` to the existing C name. Real inputs use
`float`, `rm_ratio` or `int64_t`, respectively. Exact results use `rm_ratio`;
rounded results use `double`. Each call retains the C status and caller-owned
output parameters. The existing plain signatures and fixtures are unchanged.

All 303 generated example comparisons pass. Float results equal the plain
call on widened inputs rounded once to float; rounded ratio and integer
results equal the plain call on checked inputs. The exact lag example agrees
with the plain result. These comparisons establish agreement on the examples,
not an accuracy bound over the full input domain. Separate boundary tests
cover an integer above the exact double range, a zero denominator, exact
results outside the signed 64-bit ratio range and float overflow.

Bindings with aggregate inputs retain the exclusions and reasons in the
generated C manifest and the C page. Other languages defer their new forms to
their own tasks. Ada's header coverage defers only `_f32`, `_ratio` and `_i64`
names whose plain C export exists. Its negative checks still reject orphan
forms, unknown suffixes and missing existing Ada bindings.

The C tests, Ada replay, API-name tests, package-absence checks and generator
checks pass. Format, lint, ruff and workspace and SIMD Clippy checks pass.
The full gate remains a factory check under this session's execution rules.

Fortran lists all deferred names in groups by plain function, with one shared
reason per group. Coverage rejects a removed group member or an absent reason.
JavaScript uses the same paired-form rule for C header names and Rust specs;
its regression checks keep orphan forms and unknown names visible.

Excel Office.js coverage also defers paired C forms. Its Rust regression checks
all three suffixes for plain and settings-taking exports, and keeps missing
plain functions, orphan forms and unknown names visible. All eleven Excel
runtime checks and the user-page example pass after this change.
