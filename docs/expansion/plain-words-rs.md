# Plain words for function pages, first part

This task adds no public signatures and changes no numerical calculation.
The page has a distinct short explanation for each of the 48 assigned names.
The text is based on the existing function comments and library documentation.
There is no numerical accuracy change to measure.

The coverage check includes public source functions and specification groups.
Generated single precision and exact ratio forms share their base explanation.
Forms of names awaiting a later part wait with their base name.
Both later-part lists retain all requested names: none lacks a page on this base.

`tests/plain_words.rs` checks the named sections, the word limit and the checker.
The checker's self-test rejects missing, empty, copied and repeated text and checks
both generated forms and forms of deferred names. A plain function without text
still fails. The first Rust test run failed before the checker was added.

The focused Rust checks passed: the new test and the three user-page tests.
The checker passes for 467 page names. The longest new text has 35 words.
Formatting, Rust and Python lint, and the new gate step also pass.

The full gate is left to the factory. The focused checks cover the new page,
the checker and its gate step. Later parts supply the remaining explanations.
