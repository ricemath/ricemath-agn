# Repository rules

Read README.md and PLAN.md first. CLAUDE.md points here.
Keep the crate `no_std`. Licence: MIT OR Apache-2.0.
Copyright (c) 2026 Kevin J. Rice. Do not change the licence text.
Read only sources recorded in PROVENANCE.md; record each new source before using it.
Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
A new public function comes with its entry in docs/bibliography/functions.toml and its method section in docs/methods/. Run `python3 -I tools/bibliography.py --write`; the gate runs `--check`. Write "the formula is published in ...", never that a paper makes a work public domain.
Do not read, download, run or copy Numerical Recipes, GSL or other GPL/LGPL code.
Write Rust code from the mathematics; never port upstream code.
Never type fixture values: generate them with tools/oracle/ generators.
A citation has a source, locator and read value (direct, via or none).
Write `missing` for any locator that was not read.
A row names its files and starts with a failing Rust test; keep changes scoped.
New files belong in folders. Use Rust tests; this crate has no pytest tests.
Generated reports go in docs/ (for example docs/validation-report.json), never the root.
Code and comments contain no private paths, hosts, secrets or development branches.
Do not publish or push. Keep tools/gate.sh green; its final line is GATE GREEN.
Run builds with nice -n 10 and cargo -j 2, --offline and --locked.
Run no other project's tests. Pin every CI action by its full commit hash.

## Lint

The crate has lint standard v1 (`tools/lint/`; `tools/lint/check_lints.py` checks it in the gate). New code in src/ has no `[i]` index, no `unwrap`, no `panic` and no `#[allow]`. An exception is an `expect` with a reason, and its line in `tools/lint/baseline.txt` (`python3 -I tools/lint/check_lints.py --write` makes the file). A new Python file has no ruff finding (`tools/lint/ruff-baseline.toml` lists the old findings only). The gate sets `CLIPPY_CONF_DIR` to `tools/lint`; set it the same way for a clippy run by hand.

## Rules of this library

These rules go before the rules above when the two differ.

Read spec/settings.md, spec/uncertainty.md and spec/exact.md before the first change. Do not change these three files.
An exact number is a fraction of two integers (`exact::ratio`) and never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal in src/.
`f64` only. All transcendental mathematics goes through `libm`. No other dependency.
No memory allocation: the caller gives the work memory. No file, network, clock or environment access.
The crate keeps `forbid(unsafe_code)` unless the cargo feature `simd` is on. The one exception is `mod simd;` in src/lib.rs (`expect(unsafe_code)`), which holds the SIMD kernels; each `unsafe` block there has a SAFETY comment. tests/unsafe_policy.rs checks this.
`unsafe` is allowed only in the C interface crate capi/, only at the C boundary, and each `unsafe` block has a
`// SAFETY:` comment. capi/include/ricemath_agn.h is written by tools/gen_capi.py; the gate fails when it differs.
A function holds the form of a formula. A number that a paper measured, fitted or chose is never in the
code of a function: it is a field of `Settings` or a coefficient of a calibration set, with its citation.
Units: an argument with no unit in its name is SI or has no dimension. Each other unit is in the name
(`mass_msun`, `luminosity_erg_s`, `fwhm_km_s`, `radius_kpc`, `wavelength_angstrom`, `time_yr`).
`log_` before a quantity in a name means log10 of it.
Each function has the forms of spec/uncertainty.md section 2. A doc comment shows the plain call first.
Calibration sets: follow spec/calibrations/README.md. Ship a set only when your reading of its source is
equal to the planner record. Never write a constant of a paper from memory.
Write neutral words about sources. Never write that a paper has an error; write the two readings.
Each field of `Settings` has a line in spec/settings.tsv. Each coefficient of a shipped calibration set has
a line in spec/calibrations/shipped.tsv. tests/settings_data.rs compares these files with the code.
A function specification is spec/functions/<name>.yaml with the keys name, signature, formula, units, range,
errors, settings, derivatives and citation. Other data files in spec/ end in .tsv or .md, never in .yaml.
A fetched document goes to docs/sources/ and is never in the package. Copy no sentence and no whole table.
User documentation: docs/pages/functions.md, docs/pages/settings.md and docs/pages/calibrations.md.
A task writes docs/expansion/<topic>-rs.md: its new signatures, the measured accuracy, what it left out.
README.md is for users of the library: plain words, examples that run, nothing about the development work.
excel-xll/ is the Excel XLL add-in (C over the static C library). Its lists, dispatch code and user page are written by tools/gen_excel_xll.py (`--check` in the gate); edit the generator, not the output. Its tests are excel-xll/tests/host_test.c and tests/excel_xll_coverage.rs.

## The COBOL package (cobol/)

`cobol/` is the GnuCOBOL package: CALL paragraphs for each function of the C header, with the same names, settings and errors as `python/`. `tools/gen_cobol.py` writes `cobol/generated/`, `cobol/copy/rmagn_status.cpy`, `cobol/copy/rmagn_constants.cpy` and `cobol/README.md` from the C header; the gate fails when a file differs. COBOL parses no settings text: the C library does. `cobol/tests/*.cob` replay `tests/data` and `spec/config_cases.tsv`; `tests/cobol_coverage.rs` reads the C header. A missing `cobc` is an error in the gate.
Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency. `tools/check_core_snapshot.py` checks the copy against its SNAPSHOT file in the gate.
The folders kotlin/, php/, swift/ and vb/ each have a package, its tests, its page and its own `gate.sh`; a task of one language changes only its folder and its generator in tools/.

## One file for each writer

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with `python3 -I tools/check_language_functions.py --write`. After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished functions.

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
