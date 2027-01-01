# Review gate scope

Review selection recognizes language folders, generators, language gate parts, gap files and lint files. It follows the existing NEEDS relationships in both directions for changed packages and keeps their prerequisites. Test-only changes keep Rust steps. Documentation-only changes keep repository checks. Unknown paths, source changes and C interface changes keep the whole gate.

Scoped scripts expose gate parts individually and preserve their subshell boundaries. Repository checks remain selected. Assignment parsing distinguishes setup from commands with environment assignments, so an omitted language command cannot escape its step.

No library signatures or numeric formulas change. Accuracy measurements do not apply. The Rust integration tests exercise ownership, CLI fallback and script generation. The selector self-test checks each language, prerequisites, Rust-only and documentation-only scopes, shell syntax and unknown-file fallback. These focused tests complete in less than one minute. The whole merge gate is unchanged and is reserved for the factory.
