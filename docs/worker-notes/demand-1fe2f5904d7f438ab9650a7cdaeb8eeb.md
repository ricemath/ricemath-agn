Continue the language parity implementation and resolve the retained package-test and formatting findings.
Read repository rules and protected specifications before changing code.
Use focused tests through mw-test; leave the full gate to merge checks as required.
Preserve the acceptance criteria and existing language coverage checks.
Reproduced and fixed rustfmt's reported assertion layout; fmt, Ruff, checker self-test and coverage now pass. The first mw-test path invocation misidentified Rust as pytest; retrying with an explicit Cargo command.
The C export check passes for the existing shared library, and focused Clippy passes with warnings denied. mw-test prepends cargo test --offline, so the focused invocation now supplies only --locked, jobs, package and test target.
mw-test cannot run this Rust target: it appends pytest's --collect-only to cargo test. Use the equivalent focused cargo invocation to verify the regressions; full gate remains reserved for merge checks.
Finished: corrected the reported rustfmt layout; all five language_functions Rust regressions pass, as do formatting, focused Clippy, Ruff, checker self-test, coverage and shared-library export checks. Full gate was not run, per the merge-check-only instruction.
