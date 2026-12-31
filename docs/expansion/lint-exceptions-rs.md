# Lint exception cleanup

This task removes 60 exception names against the declared base, reducing the total from 161 to 101.
No baseline count increases. No public signature, formula, calibration value or fixture changes.

The Rust numerical test modules no longer need lint exceptions. Private case helpers and separate
error-case tests keep their functions below the size and complexity limits. Checked conversions handle
small counts; the shared test helper converts each bounded random draw exactly through two u32 words.
The five examples propagate errors and write to a locked stdout handle. Redundant expectations for
mathematical variable names are removed; the workspace already permits those names.

Accuracy is unchanged: the existing oracle comparisons pass at their existing tolerances, and the
scalar/SIMD batch tests and C-interface fixture replays pass their bit comparisons. The guide tests
confirm unchanged example output. Formatting, workspace clippy with SIMD, the exact-number checker,
the lint checker and a no-default-features build pass. The full gate is reserved for merge testing and
was not run in this session.

There are no new public signatures. The remaining exception files, including the C boundary and SIMD
kernels, are named by the generated lint baseline. This task leaves their existing exception counts
unchanged or lower; the continuation task owns further cleanup.
