# Source records and daily-work examples

No public signatures changed. The two tracked source PDFs were removed after their
SHA-256 values were recomputed and compared with the earlier source register.
Their citations, addresses, recorded terms and previous reading locators remain
in the provenance parts. No new reading of an external source was needed.
No tests read a PDF; existing constant and calibration records remain unchanged.

The examples page contains complete programs for a broad-line mass and Eddington
ratio, a host-relation mass and angular sphere of influence, and a ratio with
measurement uncertainty. The programs already existed in `examples/`.
`tools/oracle/daily_examples.py` generates the page from their source and stdout;
`tests/library_rules.rs` executes all three and compares the whole rendered page,
including the displayed code and output. Thus the measured documentation output
difference is zero, character for character. This is an output consistency check,
not a new independent numerical accuracy measurement.

The focused Rust tests run in less than one second after compilation. The source
check also requires both removed files to retain links and SHA-256 records.
The repository test is excluded from the crate package, like the other tests
that need documentation and tools outside the package.

This change adds no formulas or calibrations. The full project gate is left to
merge tests as required by the work packet's execution instructions.
