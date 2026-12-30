# Register of sources and methods

Every public function shows where its method comes from and how it works inside. A gap stays visible until it is closed.
`python3 -I tools/bibliography.py --write` makes the generated files; `--check` (run by `tools/gate.sh`) fails, with the
name and what to write, when the register and the code disagree.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report,
  dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`,
  `edition`, `doi`, `url`; `checked` = where the publication data were checked and the date, or `"no"`. A register check of the
  publication data does not prove that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain
  accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` = list of
  `{ work, locator, read, via, role }`, `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind` is `published`, `textbook`, `derived`, `definition`, `algorithm`, `constants` or `same-as`
    (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols
  and units, the steps that the code really does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` (this folder): the names at the start; it only gets shorter.
- A spec file may have a line `work: <key>`; its `read` may not say more than the register.

## A function is complete when

- it is `definition` or `derived`, with the definition or a full derivation from stated starting equations in its section; or
- it has another kind with one ref that has a locator and `read` direct or via; or
- it is same-as a complete function. Fitted coefficients cannot be derived.

A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap list unless a full derivation
makes it `derived` (then the work is `see-also`).

## Written files

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the Sources block of
`docs/pages/functions.md` and one line of `README.md` are written by the tool. Do not edit them by hand.

## Gaps of this part

A function whose only named source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the
owner's decision of 2026-12-25" and a comment with the same words beside its code. No function of the nine modules of part 1 is
in that case. The functions of the other modules were written in part 2; no reason "next part" is left. A function whose default set or work is not in the register stays in the gap list with that reason.
