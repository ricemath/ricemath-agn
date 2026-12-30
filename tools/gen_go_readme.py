"""Writes the function list of go/README.md (between the two functions markers).

The units, results and ranges are the words of docs/pages/functions.md; the Go names and arguments are read
from the Go source. Usage: python3 -I tools/gen_go_readme.py [--check]
"""
import os
import re
import sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
FUNC = re.compile(r"^func ([A-Z]\w*)\(([^)]*)\)\s*(.*?)\s*\{", re.MULTILINE)


def pascal(snake):
    return "".join(p[:1].upper() + p[1:] for p in snake.split("_"))


def go_functions():
    found = {}
    for path in sorted(Path(ROOT, "go").glob("*.go")):
        if path.name.endswith("_test.go"):
            continue
        text = path.read_text(encoding="utf-8")
        for m in FUNC.finditer(text):
            found[m.group(1)] = (m.group(2).strip(), m.group(3).strip())
    return found


def doc_rows():
    rows = {}
    for line in Path(ROOT, "docs", "pages", "functions.md").read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
        m = re.match(r"^`([a-z0-9_]+)\(", cells[0]) if len(cells) >= 3 else None
        if m:
            rows.setdefault(pascal(m.group(1)), cells[1:3])
    return rows


def cell(text):
    return text.replace("|", "\\|")


def render():
    funcs = go_functions()
    rows = doc_rows()
    bases = [n for n in funcs if not (n.endswith("Propagate") and n[:-9] in funcs)
             and not (n.endswith("U") and n[:-1] in funcs)]
    out = [BEGIN, "",
           "| Go function | Result and unit | Valid range |", "|---|---|---|"]
    other = []
    for name in sorted(bases):
        args, result = funcs[name]
        forms = [f for f in (name + "U", name + "Propagate") if f in funcs]
        sig = f"`{name}({args})`"
        if name not in rows:
            other.append((name, args, result, forms))
            continue
        extra = " Also " + ", ".join(f"`{f}`" for f in forms) + "." if forms else ""
        out.append(f"| {cell(sig)}{extra} | {cell(rows[name][0])} | {cell(rows[name][1])} |")
    out += ["", "Other functions:", "", "| Go function | Result |", "|---|---|"]
    for name, args, result, forms in other:
        extra = " Also " + ", ".join(f"`{f}`" for f in forms) + "." if forms else ""
        out.append(f"| {cell(f'`{name}({args})`')}{extra} | `{cell(result)}` |")
    out += ["", END]
    return "\n".join(out)


def main():
    path = Path(ROOT, "go", "README.md")
    text = path.read_text(encoding="utf-8")
    a, b = text.find(BEGIN), text.find(END)
    if a < 0 or b < 0:
        sys.exit("go/README.md: functions markers missing")
    new = text[:a] + render() + text[b + len(END):]
    if "--check" in sys.argv:
        if new != text:
            sys.exit("go/README.md: function list differs; run python3 -I tools/gen_go_readme.py")
        return
    path.write_text(new, encoding="utf-8")


main()
