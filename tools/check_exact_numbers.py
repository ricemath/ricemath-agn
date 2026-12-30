"""Gate check of spec/exact.md section 2: no rounded decimal text for an exact number in src/.

Run with `python3 -I tools/check_exact_numbers.py` (standard library only).
Options: `--self-test` runs the built-in cases; `--src DIR` and `--spec DIR` change the folders.
"""
import math
import re
import sys
from fractions import Fraction
from pathlib import Path

SOURCE_TABLES = ("constants.tsv", "settings.tsv", "calibrations/shipped.tsv")
ID_CHAR = re.compile(r"[A-Za-z0-9_]")
MARK = re.compile(r"//\s*exact-ok:\s*\S")
BEGIN = re.compile(r"//\s*exact-ok-begin:\s*\S")
END = re.compile(r"//\s*exact-ok-end\b")


def _end_line(text: str, i: int) -> int:
    j = text.find("\n", i)
    return len(text) if j < 0 else j


def _end_block(text: str, i: int) -> int:
    depth, j = 1, i + 2
    while depth and j < len(text):
        if text.startswith("/*", j):
            depth, j = depth + 1, j + 2
        elif text.startswith("*/", j):
            depth, j = depth - 1, j + 2
        else:
            j += 1
    return j


def _end_escaped(text: str, j: int) -> int:
    """Index of the next unescaped double quote from `j`."""
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    return j


def _end_prefixed(text: str, i: int) -> int | None:
    """End of a raw or byte string that starts at `i`, or None."""
    m = re.match(r'(b?)(r?)(#*)"', text[i:i + 40])
    if m is None or not (m.group(1) or m.group(2)):
        return None
    start = i + m.end()
    if m.group(2) != "r":
        return _end_escaped(text, start) + 1
    stop = '"' + m.group(3)
    j = text.find(stop, start)
    return len(text) if j < 0 else j + len(stop)


def _end_quote(text: str, i: int) -> int:
    """End of a character literal or a lifetime that starts at `i`."""
    n = len(text)
    if i + 1 < n and text[i + 1] == "\\":
        j = text.find("'", i + 3)
        return n if j < 0 else j + 1
    if i + 2 < n and text[i + 2] == "'":
        return i + 3
    j = i + 1
    while j < n and ID_CHAR.match(text[j]):
        j += 1
    return j


def _span(text: str, i: int) -> int | None:
    """End of the comment, string or quote item that starts at `i`, or None."""
    c = text[i]
    prev_id = i > 0 and ID_CHAR.match(text[i - 1]) is not None
    if text.startswith("//", i):
        return _end_line(text, i)
    if text.startswith("/*", i):
        return _end_block(text, i)
    if c in "rb" and not prev_id:
        return _end_prefixed(text, i)
    if c == '"':
        return _end_escaped(text, i + 1) + 1
    if c == "'" and not prev_id:
        return _end_quote(text, i)
    return None


def mask(text: str) -> str:
    """Replace comments, strings, character literals and lifetimes by spaces (newlines stay)."""
    out = list(text)
    i = 0
    while i < len(text):
        j = _span(text, i)
        if j is None:
            i += 1
            continue
        for k in range(i, min(j, len(text))):
            if out[k] != "\n":
                out[k] = " "
        i = max(j, i + 1)
    return "".join(out)


def _skip_ident(code: str, i: int) -> int:
    while i < len(code) and ID_CHAR.match(code[i]):
        i += 1
    return i


def _skip_digits(code: str, i: int) -> int:
    while i < len(code) and (code[i].isdigit() or code[i] == "_"):
        i += 1
    return i


def _has_fraction_dot(code: str, i: int) -> bool:
    """True when the `.` at `i` starts a fraction part (not a range, not a method call)."""
    if i >= len(code) or code[i] != ".":
        return False
    nxt = code[i + 1] if i + 1 < len(code) else ""
    if nxt == ".":
        return False
    return not (nxt and ID_CHAR.match(nxt) and not nxt.isdigit() and nxt != "_")


def _scan_number(code: str, i: int) -> tuple:
    """Scan the number token at `i`: `(end, is_decimal, suffix)`."""
    i = _skip_digits(code, i)
    decimal = False
    if _has_fraction_dot(code, i):
        decimal = True
        i = _skip_digits(code, i + 1)
    m = re.match(r"[eE][+-]?[0-9_]*[0-9]", code[i:])
    if m:
        decimal = True
        i += m.end()
    m = re.match(r"[A-Za-z_][A-Za-z0-9_]*", code[i:])
    suffix = m.group() if m else ""
    i += len(suffix)
    return i, decimal or suffix in ("f32", "f64"), suffix


def tokens(code: str):
    """Yield `(offset, text, value_text)` for each decimal literal of masked code."""
    n = len(code)
    i = 0
    while i < n:
        if not code[i].isdigit() or (i > 0 and ID_CHAR.match(code[i - 1])):
            i += 1
            continue
        start = i
        if code[i] == "0" and i + 1 < n and code[i + 1] in "xob":
            i = _skip_ident(code, i + 2)
            continue
        after_dot = i > 0 and code[i - 1] == "." and not (i > 1 and code[i - 2] == ".")
        if after_dot:
            i = _skip_ident(code, _skip_digits(code, i))
            continue
        i, decimal, suffix = _scan_number(code, i)
        if decimal:
            text = code[start:i]
            yield start, text, text[: len(text) - len(suffix)].replace("_", "")


def cell_numbers(spec: Path) -> set:
    """The numbers in the cells of the three source tables, as `float`."""
    found = set()
    for name in SOURCE_TABLES:
        path = spec / name
        if not path.is_file():
            continue
        for line in path.read_text().splitlines():
            for cell in line.split("\t"):
                cell = cell.strip()
                try:
                    if re.fullmatch(r"[+-]?\d+/\d+", cell):
                        value = float(Fraction(cell))
                    else:
                        value = float(cell)
                except (ValueError, ZeroDivisionError, OverflowError):
                    continue
                if math.isfinite(value):
                    found.add(value)
    return found


def exact_in_binary(value_text: str) -> bool:
    try:
        value = float(value_text)
        return math.isfinite(value) and Fraction(value) == Fraction(value_text)
    except (ValueError, OverflowError):
        return False


def _before_tests(text: str) -> str:
    lines = text.split("\n")
    for k, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            return "\n".join(lines[:k])
    return text


def _marked_lines(original: list) -> set:
    marked, region = set(), False
    for k, line in enumerate(original):
        if BEGIN.search(line):
            region = True
        if region or MARK.search(line):
            marked.add(k)
        if END.search(line):
            region = False
    return marked


def _literal_ok(value_text: str, sources: set) -> bool:
    if exact_in_binary(value_text) or re.fullmatch(r"1[eE]\+?\d+", value_text):
        return True
    try:
        return float(value_text) in sources
    except ValueError:
        return False


def check_text(name: str, text: str, sources: set) -> list:
    """The messages for one file; an empty list when the file passes."""
    text = _before_tests(text)
    marked = _marked_lines(text.split("\n"))
    code = mask(text)
    messages = []
    for offset, literal, value_text in tokens(code):
        k = code.count("\n", 0, offset)
        if k in marked or _literal_ok(value_text, sources):
            continue
        messages.append(f"{name}:{k + 1}: decimal literal {literal} is not exact in binary; "
                        "use exact::ratio(p, q) or a number of a source (spec/exact.md section 1)")
    return messages


def check_tree(src: Path, spec: Path) -> list:
    sources = cell_numbers(spec)
    messages = []
    for path in sorted(src.rglob("*.rs")):
        messages += check_text(str(path), path.read_text(), sources)
    return messages


PASSING = {
    "exact binary": "fn f() -> f64 { 2.0 + 0.5 + 1.5 + 0.125 + 1e3 + 1_000.5 + 3f64 + 2.5e3 }",
    "power of ten": "const A: f64 = 1e44; const B: f64 = 1E7;",
    "integer, hex, octal, binary": "let a = 10_000; let b = 0x1e3; let c = 0o17; let d = 0b101u8;",
    "tuple index": "let a = pair.0; let b = pair.0.1; let c = x.1e3;",
    "range": "for i in 1..2 { } for j in 0..=3 { }",
    "method on an integer": "let a = 1.max(2); let b = 2.pow(3);",
    "comment": "let a = 2.0; // 0.1 and 0.3333333333333333",
    "block comment": "/* 0.1 /* 0.2 */ 0.3 */ let a = 1;",
    "string": 'let s = "0.1 and 1e-7"; let r = r#"0.2"#; let b = b"0.3";',
    "character and lifetime": "fn f<'a>(x: &'a str) { let c = '0'; let d = '\\n'; let e = '\\''; }",
    "number of a source": "const G: f64 = 6.6743e-11; const C: f64 = 299792458.0;",
    "line mark": "let tol = 1e-9; // exact-ok: stop limit of the iteration",
    "region": "// exact-ok-begin: table of tools/oracle/x.py\nconst T: [f64; 1] = [0.1];\n// exact-ok-end",
    "tests at the end": "fn f() {}\n#[cfg(test)]\nmod tests { const A: f64 = 0.1; }",
}
FAILING = {
    "long fraction": ("fn f() -> f64 { 0.3333333333333333 }", "0.3333333333333333"),
    "short decimal": ("let a = 0.1;", "0.1"),
    "exponent": ("let a = 2.5e-3;", "2.5e-3"),
    "negative power of ten": ("let a = x * 1e-7;", "1e-7"),
    "float suffix": ("let a = 0.1f32;", "0.1f32"),
    "suffix on a power of ten": ("let a = 1e44f64 + 0.7f64;", "0.7f64"),
    "underscore": ("let a = 1_0.3_3;", "1_0.3_3"),
    "mark without reason": ("let a = 0.1; // exact-ok:", "0.1"),
    "after a region": ("// exact-ok-begin: g\nlet a = 0.1;\n// exact-ok-end\nlet b = 0.7;", "0.7"),
    "a string before": ('let s = "x"; let a = 0.3;', "0.3"),
}
DECIMAL_FORMS = ("1.0", "2.5e3", "1_000.5", "3f64")
OTHER_FORMS = ("7", "0x1e3", "pair.0", "1..2", "1.max(2)", "5u8")


def _found(form: str) -> list:
    return [t for _, t, _ in tokens(mask("let a = " + form + ";"))]


def _self_test_messages(sources: set) -> list:
    bad = []
    for label, text in PASSING.items():
        result = check_text("t.rs", text, sources)
        if result:
            bad.append(f"should pass, does not: {label}: {result}")
    for label, (text, literal) in FAILING.items():
        result = check_text("t.rs", text, sources)
        if len(result) != 1 or literal not in result[0] or not result[0].startswith("t.rs:"):
            bad.append(f"should fail on {literal}: {label}: {result}")
    source = "fn f() {\n    let x = 1.0;\n    let y = 0.3333333333333333;\n}\n"
    line_case = check_text("a/b.rs", source, sources)
    if not (len(line_case) == 1 and line_case[0].startswith("a/b.rs:3: decimal literal 0.3333333333333333")):
        bad.append(f"the message does not name file, line and literal: {line_case}")
    bad += [f"token form {f} gives {_found(f)}" for f in DECIMAL_FORMS if _found(f) != [f]]
    bad += [f"{f} is not a decimal literal but gives {_found(f)}" for f in OTHER_FORMS if _found(f)]
    return bad


def self_test() -> int:
    bad = _self_test_messages({6.6743e-11, 299792458.0})
    for message in bad:
        print("self-test: " + message)
    if bad:
        return 1
    print("check_exact_numbers: self-test ok")
    return 0


def main(argv: list) -> int:
    if "--self-test" in argv:
        return self_test()
    src, spec = Path("src"), Path("spec")
    for flag in ("--src", "--spec"):
        if flag in argv:
            value = Path(argv[argv.index(flag) + 1])
            src, spec = (value, spec) if flag == "--src" else (src, value)
    messages = check_tree(src, spec)
    for message in messages:
        print(message)
    if messages:
        print(f"check_exact_numbers: {len(messages)} decimal literal(s) stop the gate")
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
