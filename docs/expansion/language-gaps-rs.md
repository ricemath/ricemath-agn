# Language gap files

The checker keeps its `read_gaps(path)` and `write_gaps(path, lost, rows)` signatures.
Their path is now a folder containing sorted function names in `LANGUAGE.txt` files.
A list can only shrink after the folder is created. Unchanged languages retain their bytes.
Empty lists have no file; unknown filenames and the former shared file are errors.

The migration compared the original and new sets directly: 357 pairs before and 357
pairs after, with exact set equality. No numerical formulas or bindings changed.
The Rust regressions in `tests/language_parity.rs` cover independent updates, preserved
bytes, forbidden additions, invalid files and a real Git merge in a temporary tree.
`tests/language_functions.rs` retains source filtering, exception and export checks.
No functions of a language were added. Numerical accuracy is not applicable.

Validation: all seven Rust tests passed; both checker modes passed for 243 C functions
and 13 language folders. The Git merge regression passed without a conflict.
Ruff reported no findings. The full gate is reserved for merge testing and was not run.
