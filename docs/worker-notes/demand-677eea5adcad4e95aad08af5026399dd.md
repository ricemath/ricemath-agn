Inspect remaining lint exceptions and remove those whose code can satisfy the lint.
Keep public APIs and numeric results unchanged; update baseline parts with each fix.
Run focused checks through mw-test; the merge runner owns the full gate.
Removed broad allowances from the shared C test helper to expose the exact Clippy failures; next fix those failures and retest its consumers.
Shared-helper cleanup removes unchecked indexing, broad visibility, implicit raw-pointer borrows and float-constant comparisons; settings-test lint failures identify missing safety comments and grouped unsafe operations.
Focused Clippy now passes for config_cases, calls_u and calls_u_cases after twelve exception removals; running their Rust tests via mw-test and checking baseline joining next.
Baseline join ordering required a later-sorting task part; fixed it and reduced the total from 101 to 84. The first mw-test invocation duplicated configured Cargo flags; retry uses only test paths and package selection.
Focused Clippy passes for all four affected C test targets. mw-test needs --full for this Rust project because Python affected-test selection injects an unsupported collection option; corrected invocation is running.
All 21 affected C tests pass, focused Clippy passes with warnings denied, and parts/baseline checks pass; seventeen exceptions removed across three complete files. Preparing package verification and the scoped completion report.
Package creation succeeded and its nine batch tests passed through mw-test; final parts, baseline and whitespace checks passed. Remaining exception groups are outside the three completed files and need continuation; full gate remains for merge tests.
