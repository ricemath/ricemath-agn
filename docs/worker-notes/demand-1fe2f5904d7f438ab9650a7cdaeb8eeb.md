I will resolve the retained language parity test failures in the packaged crate.
I will read the required repository rules and preserve the existing parity checks.
I will run focused Rust tests through mw-test where available; the full gate belongs to merge tests.
The four parity tests unconditionally start Python, while the crate archive excludes tools/. Existing repository tests skip absent tooling; I will apply that package boundary while retaining hard failures in a checkout.
Added a regression that invokes the test helper from a directory without tools/. mw-test incorrectly passes pytest's --collect-only to Cargo, so I am using the focused offline locked Cargo test directly.
The new Rust regression failed with FileNotFoundError before the fix. The helper now returns before starting Python only when tools/ is absent and asserts the checker exists otherwise; all original parity assertions remain.
All five focused Rust tests pass in 0.24 seconds; checker self-test and normal coverage both report 243 functions in 13 languages. Next I will exercise the harness with package-style tools absent and verify actual C exports.
The package-style Rust harness passes all five tests with Python blocked. Negative probes confirm missing checker and blocked Python still fail when tools/ exists. The built C library export comparison passes for 243 functions and 13 languages. Full gate remains reserved for merge tests.
