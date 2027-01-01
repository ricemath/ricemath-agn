# Perl budget and batch coverage

The shared language coverage table now records the Perl README's existing reasons
for 14 budget and 10 batch functions. Budget calls take measured structs by value;
the package documents the FFI portability limit. Batch calls take C arrays; the
package documents scalar calls in a Perl loop as the alternative.

No new signatures or numerical calculations were added. Numerical accuracy is
unchanged; this task measures documentation coverage rather than numerical error.
Other omitted C calls and number forms remain outside this task.

The Rust test `perl_budget_and_batch_reasons_close_only_documented_gaps` checks
all 24 reasons against the Perl README and checks that none remains in the Perl
gap list. It skips the repository check when the crate archive omits `perl/`.
The language checker and its five existing regression tests also pass. The full
gate is reserved for merge tests in this run.
