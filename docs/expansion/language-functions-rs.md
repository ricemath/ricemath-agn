# Language function parity and C names

The Rust harness skips repository checks before starting Python when the crate archive has no `tools/` directory. A checkout with that directory still requires the checker and a successful Python process. The package-boundary regression exercises the absent-tools case; the focused harness also passes with Python blocked.

No mathematical signatures or numerical algorithms changed. The checker compares the C header with source names in the thirteen language folders named by the task, and compares the header with `rm_` symbols in the compiled C library. It keeps the individual language coverage tests.

Rust regression tests in `tests/language_functions.rs` cover removed functions, stale gaps, monotonic gap writes, exception reasons, source filtering, and both directions of C export mismatches. These checks compare names, so numerical accuracy is not applicable. They use synthetic names and a locally compiled C library, without numerical fixtures.

The supplied source-word scan can find internal references as well as public declarations. Individual language coverage and replay tests remain necessary. The user table documents verified naming differences. Remaining bindings exceed fifteen plain function names across all packages, so they remain in the gap list for follow-up tasks, as the task permits. No new numerical binding, replay fixture or mathematical method was added. The full gate is reserved for merge tests in this run.
