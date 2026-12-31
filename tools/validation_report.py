"""Validation report: how each public function was checked, with which source, how close.

Usage (first write target/validation_diffs.txt with `cargo run --example validation_diff`):
  python3 -I tools/validation_report.py --diffs target/validation_diffs.txt --write
      write docs/validation-report.json, docs/validation-report.md and docs/validation-gaps.tsv
  python3 -I tools/validation_report.py --diffs target/validation_diffs.txt --check
      fail when a function is in neither file or a file is not current

The functions are the files of spec/functions/. The points are the rows of tests/data/*.tsv that
name the function (a file with no function column belongs to the one function that cites it).
The largest difference is printed by examples/validation_diff.rs (cargo run --example).
Options: --root DIR (repository), --diffs FILE (output of the example; required).
"""

import argparse
import json
import re
import sys
from pathlib import Path

# Relative limit of the value comparison for each data file; the test file holds the literal.
VALUE_LIMITS = {
    "bolometric": "1e-12", "diagnostics": "1e-12", "eddington": "1e-12", "lf": "1e-12",
    "outflow": "1e-12", "scaling": "1e-13", "thin_disc": "1e-12", "virial": "1e-12",
    "xray_radio": "1e-12",
}
ORACLE_TEXT = "mpmath, 50 digits"


def read_functions(root: Path) -> dict[str, dict[str, str]]:
    """Name -> {key: value} of each spec/functions/*.yaml (top-level lines only)."""
    found = {}
    for path in sorted((root / "spec" / "functions").glob("*.yaml")):
        data = {}
        for line in path.read_text(encoding="utf-8").splitlines():
            if ": " in line and not line.startswith(" "):
                key, value = line.split(": ", 1)
                data[key] = value.strip()
        found[data["name"]] = data
    return found


def read_rows(root: Path) -> dict[str, tuple[bool, list[list[str]]]]:
    """Stem -> (has a function column, the first three fields of each row)."""
    files = {}
    for path in sorted((root / "tests" / "data").glob("*.tsv")):
        lines = path.read_text(encoding="utf-8").splitlines()
        header = lines[0].split("\t")
        files[path.stem] = ("function" in header, [ln.split("\t")[:3] for ln in lines[1:]])
    return files


def read_diffs(diffs_file: str) -> dict[str, str]:
    """Read the lines `function<TAB>difference` of the example, or of a file."""
    text = Path(diffs_file).read_text(encoding="utf-8")
    return dict(line.split("\t") for line in text.splitlines() if line)


def count_points(
    name: str, files: dict[str, tuple[bool, list[list[str]]]], cited: dict[str, list[str]],
) -> tuple[int, list[str]]:
    """Count the rows that name the function; name the data files that hold them."""
    points, stems = 0, []
    for stem, (has_column, rows) in files.items():
        if has_column:
            count = sum(1 for row in rows if name in row[:2])
        else:
            count = len(rows) if cited.get(stem) == [name] else 0
        if count:
            points += count
            stems.append(stem)
    return points, stems


def build(
    root: Path, diffs_file: str,
) -> tuple[list[dict[str, object]], list[tuple[str, str]]]:
    """Build the entries of the report and the gaps."""
    functions = read_functions(root)
    files = read_rows(root)
    diffs = read_diffs(diffs_file)
    cited: dict[str, list[str]] = {}
    for name, data in functions.items():
        for stem in re.findall(r"tests/data/(\w+)\.tsv", data.get("tests", "")):
            cited.setdefault(stem, []).append(name)
    entries, gaps = [], []
    for name, data in functions.items():
        points, stems = count_points(name, files, cited)
        tests = data.get("tests", "")
        found = re.search(r"(tests/\w+\.rs)", tests)
        test_file = found.group(1) if found else "no test file"
        if not points:
            if name.endswith("_batch"):
                reason = ("batch call: compared bit for bit with the plain function "
                          "in tests/batch.rs")
            else:
                reason = f"no row of tests/data names this function; checked in {test_file}"
            gaps.append((name, reason))
            continue
        stem = stems[0]
        limit = VALUE_LIMITS[stem]
        if f"< {limit}" not in (root / "tests" / f"{stem}.rs").read_text(encoding="utf-8"):
            sys.exit(f"validation_report: tests/{stem}.rs has no limit {limit}")
        oracle = re.search(r"\((tools/oracle/\w+\.py)\)", tests)
        entries.append({
            "function": name,
            "points": points,
            "source": f"{oracle.group(1)} ({ORACLE_TEXT})" if oracle else "none",
            "data": [f"tests/data/{s}.tsv" for s in stems],
            "test": test_file,
            "largest_difference": float(diffs[name]) if name in diffs else None,
            "limit": float(limit),
            "limit_kind": "relative difference of the value",
        })
    listed = {e["function"] for e in entries} | {n for n, _ in gaps}
    gaps.extend(auxiliary_gaps(root, listed))
    gaps.sort()
    return entries, gaps


def auxiliary_gaps(root: Path, listed: set[str]) -> list[tuple[str, str]]:
    """Record metadata methods and C boundary aliases outside the numeric specifications."""
    register = "".join(p.read_text(encoding="utf-8") for p in sorted(
        (root / "docs/bibliography/functions.d").glob("*.toml")))
    joined = root / "docs/bibliography/functions.toml"
    if joined.is_file():
        register += joined.read_text(encoding="utf-8")
    header = "".join(p.read_text(encoding="utf-8") for p in sorted(
        (root / "capi/include").glob("*.h")))
    names = {n.rsplit("::", 1)[-1] for n in re.findall(r'^\["([^"\n]+)"\]', register, re.MULTILINE)}
    names |= set(re.findall(r"rm_agn_(\w+)\s*\(", header))
    forms = ("_u", "_propagate", "_f32", "_batch", "_exact", "_with", "_budget", "_u_with")
    plain = {n for n in names if not any(n.endswith(f) and n[:-len(f)] in names for f in forms)}
    return [(n, "C boundary alias; exercised in capi/tests/calls.rs" if n.startswith("settings_")
             else "no independent numeric oracle rows; regression coverage is in "
                  "tests/plain_api.rs or tests/batch.rs; edge coverage in tests/edge_inputs.rs")
            for n in sorted(plain - listed)]


def render(entries: list[dict[str, object]], gaps: list[tuple[str, str]]) -> tuple[str, str, str]:
    """Return the text of the JSON file, the Markdown file and the gaps file."""
    report = json.dumps({"functions": entries}, indent=2, sort_keys=True) + "\n"
    lines = [
        "# Validation report", "",
        "Written by `tools/validation_report.py`. Each function with test data against an",
        "independent source has the number of points, the source of the expected values, the",
        "largest relative difference that `examples/validation_diff.rs` measures and the limit",
        "of the test. A function with no such data is in",
        "[validation-gaps.tsv](validation-gaps.tsv).", "",
        "| Function | Points | Source | Largest difference | Limit |", "|---|---|---|---|---|",
    ]
    for e in entries:
        diff = e["largest_difference"]
        shown = "not measured" if diff is None else f"{diff:.1e}"
        lines.append(f"| `{e['function']}` | {e['points']} | {e['source']} | {shown} "
                     f"| {e['limit']:.0e} |")
    tsv = "# function\treason\n" + "".join(f"{n}\t{r}\n" for n, r in gaps)
    return report, "\n".join(lines) + "\n", tsv


def check_listed(root: Path, paths: dict[str, Path]) -> None:
    """Fail with the names of the functions that are in neither file."""
    functions = read_functions(root)
    try:
        report = json.loads(paths["json"].read_text(encoding="utf-8"))
        listed = {e["function"] for e in report["functions"]}
        gaps = paths["tsv"].read_text(encoding="utf-8").splitlines()[1:]
    except (OSError, ValueError, KeyError) as error:
        sys.exit(f"validation_report: cannot read the report files: {error}")
    listed |= {ln.split("\t")[0] for ln in gaps}
    missing = sorted(set(functions) - listed)
    if missing:
        sys.exit("validation_report: in neither file: " + ", ".join(missing))


def main() -> None:
    """Write the files, or check them."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    parser.add_argument("--diffs", required=True)
    args = parser.parse_args()
    root = Path(args.root)
    docs = root / "docs"
    paths = {"json": docs / "validation-report.json", "md": docs / "validation-report.md",
             "tsv": docs / "validation-gaps.tsv"}
    if args.check:
        check_listed(root, paths)
    entries, gaps = build(root, args.diffs)
    texts = dict(zip(("json", "md", "tsv"), render(entries, gaps), strict=True))
    if args.check:
        stale = [str(paths[k].relative_to(root)) for k in texts
                 if not paths[k].exists() or paths[k].read_text(encoding="utf-8") != texts[k]]
        if stale:
            sys.exit("validation_report: not current (run --write): " + ", ".join(stale))
        return
    for key, text in texts.items():
        paths[key].write_text(text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
