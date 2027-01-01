I will inspect the MATLAB generator and existing coverage before changing bindings.
I will implement or document the 32 named functions without changing Rust or the C header.
I will add replay coverage in the language folder and regenerate the MATLAB gap list.
I will run focused checks only; the full gate belongs to merge tests.
The README already gives technical exclusions for budget and record calls; batch calls map to existing array-aware functions. I will expose the three settings operations and verify the mappings with replay tests.
Added the Rust coverage regression before implementation. The first focused-test invocation used the wrong mw-test syntax; retrying with the test path directly.
Added 29 explicit MATLAB coverage rows from existing README exclusions and array mappings, plus wrappers and MEX dispatch for fingerprint, validation and exact fraction assignment. Regenerated the README and gap list.
- 2027-01-01T01:47:11Z launcher: no commit for 61 s; 217 s elapsed. Files changed so far: docs/language-coverage.md, docs/worker-notes/demand-3bf72dcea67c492ea35edbae32e380b0.md, matlab/+ricemath/+agn/settings_fingerprint.m, matlab/+ricemath/+agn/settings_set_fraction.m, matlab/+ricemath/+agn/settings_validate.m, matlab/README.md, matlab/src/ricemath_agn_mex.c, tests/matlab_language_gaps.rs, tools/language_gaps/matlab.txt.
The shared checker passes and removes exactly the task gaps. mw-test adds unsupported pytest flags to Cargo, so focused Rust validation will use Cargo directly after recording that wrapper limitation. C library build is in progress.
The Rust coverage test, checker self-test, generated-file check and lint baseline pass. The new Octave replay found that the core rejects int64 maxima as fractions; I will use a supported large exact integer and assert rejection of unsupported values. Moved the MEX build output under ignored target/.
Corrected the fraction edge test to the documented 2^53 bound, including an int64 value one above it to detect accidental rounding. Ruff passes; formatting needed one Rust line adjustment. Running the full MATLAB folder tests next.
MATLAB replay found oracle rows for unshipped virial calibrations; limited the alias replay to the first shipped-set row. The folder suite also exposes an existing coverage assertion for _with; investigating the exact predicate while retaining its removal self-test.
