# Shared language lint

`tools/lint.sh [--all | --list | LANGUAGE ...]` checks bindings without linking the C library.
With no argument it selects languages changed in branch commits, tracked edits or untracked files.
The gate invokes `--all`; a finding or a missing tool fails the command and names the language.
Rust regressions use isolated tools and repositories, and pass without tools/ in the crate archive.
No public mathematical signatures or numerical accuracy targets change. Ada's negative erfc branch
uses the same positive argument calculation without recursion; replay fixtures check its results.
The task-authorized Ada complexity annotations preserve existing parser and replay dispatch order.
Rust and Python retain their existing gate checks. Binding builds and replay remain in their gate steps.

Validation: four lint regressions passed in 0.08 seconds, also passed with an empty HOME,
and passed from the unpacked crate with tools/ absent. Strict clippy and the configured ruff check passed.
All seven Ada runners passed: five AUnit tests, 35 Eddington rows, 169 uncertainty rows,
109 luminosity-function/outflow checks, 119 remaining-function rows, 228 virial checks and coverage.
The final `sh tools/lint.sh --all` run passed all 17 bindings in 120.09 seconds.
