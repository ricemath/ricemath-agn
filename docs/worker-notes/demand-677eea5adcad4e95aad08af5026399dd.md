Inspect remaining lint exceptions and remove those whose code can satisfy the lint.
Keep public APIs and numeric results unchanged; update baseline parts with each fix.
Run focused checks through mw-test; the merge runner owns the full gate.
Removed broad allowances from the shared C test helper to expose the exact Clippy failures; next fix those failures and retest its consumers.
