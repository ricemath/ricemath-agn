I will audit the 45 named functions against the existing uncertainty forms and number-form reasons.
I will obey the exact-derivative policy and preserve the plain results and settings.
I will make scoped repairs where needed and run focused Rust tests through mw-test.
The whole gate is reserved for merge testing by the launcher.
The numeric settings variants already have analytic forms. The diagnostics list incorrectly points three task classifiers and combined_class_with at nonexistent forms; I will replace these with the discrete-class reason and add a Rust regression test.
The initial mw-test calls failed because affected-test collection passed pytest's --collect-only to Cargo. The wrapper supports --full to disable selection while retaining explicitly named Rust test targets; the focused regression is now running with that option.
The regression failed as expected before the correction. The four classifier settings reasons are now corrected; bibliography, complete number-form generation, lint, exact-number and spec checks pass. The combined test command named absent readme_for_users/sverif targets; I will rerun with the existing doc_examples/user_pages targets instead.
The corrected lists retain every existing numeric analytic form. Formatting and ruff pass; the selected Rust targets and diagnostics clippy are running. No Rust library source or language export changed, and the full gate remains for merge testing.
Completed: all 14 selected Rust targets passed through mw-test --full (21 s); diagnostics clippy passed. All 38 numeric variants are indexed to existing analytic forms, all classifier omissions have valid reasons, and the regression first failed then passed. Merge testing must run the reserved full gate.
