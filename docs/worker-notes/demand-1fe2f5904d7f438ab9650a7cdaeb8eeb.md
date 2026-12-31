Continue the language parity implementation and resolve the retained package-test and formatting findings.
Read repository rules and protected specifications before changing code.
Use focused tests through mw-test; leave the full gate to merge checks as required.
Preserve the acceptance criteria and existing language coverage checks.
Reproduced and fixed rustfmt's reported assertion layout; fmt, Ruff, checker self-test and coverage now pass. The first mw-test path invocation misidentified Rust as pytest; retrying with an explicit Cargo command.
