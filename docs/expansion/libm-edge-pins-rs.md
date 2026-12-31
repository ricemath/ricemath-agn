# Exact libm and plain API regression tests

No new public signatures. libm is fixed at `=0.2.16`, retaining disabled default features.

`tests/data/plain_api.tsv` was generated from 163 plain calls before the profile-result
checks. The pins compare shortest round-trip float text, including all fields of structured
results. They are regression results, not independent accuracy evidence. The independent
accuracy limits remain in `docs/validation-report.md`: relative 1e-12 for most modules and
1e-13 for host scaling. Seeded scale, symmetry, inverse and identity laws use these limits.

The scalar sweeps vary each numeric argument, singly and in pairs. Slice sweeps vary every
sample in representative profiles and every Gaussian field. Integer limits and invalid
slice lengths are checked separately. Metadata and C boundary aliases have explicit
coverage notes. The unchecked `linear_from_log10` conversion keeps its documented
no-error-check behavior, including NaN values and infinite bounds; its sweep checks panic
freedom separately. This does not claim accuracy at extreme inputs or independent accuracy
for metadata methods. Batch variants remain covered by the existing scalar-equivalence tests.

Sampled profiles with extreme finite coordinates can collapse percentile widths and yield
NaN asymmetry. Gaussian profiles can also collapse at extreme centres. The plain calls now
reject NaN output fields with the library error; Go and Ada apply the same check.
Ordinary finite outputs use the original arithmetic. ARM64 runs share the native pin file.

Validation: all 163 pin rows match on native x86-64 and emulated ARM64. The 22
new tests pass on both targets; the longest new ARM64 test group took under two
seconds. The existing numeric replay tests, Go profile regressions and Ada replay
(109 checks) pass. Workspace clippy and the no_std build pass. The whole gate
is reserved for merge checks and was not run in this session.

Review follow-up: regenerated `fortran/src/ricemath_agn_replay.f90` to include the
new pin TSV in its discovered file list. The Fortran replay reader skips tables
without the reference-data column headers. `tools/gen_fortran.py --check` now
passes; the 22 focused Rust pin, edge, property and API-name tests also pass.
The full gate remains a merge-test check.
