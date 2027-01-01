"""Write the Kotlin wrappers of the Java package from the Java sources.

It writes the wrapper file, the table of the replay test, the file
kotlin/not-in-this-package.tsv and the function table of kotlin/README.md.
With --check it writes nothing and fails when a file differs.
With --examples DIR it writes the examples of the page and their expected output.
"""

from __future__ import annotations

import html
import importlib.util
import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
JAVA_FILES = (
    ROOT / "java" / "generated" / "com" / "ricemath" / "agn" / "Agn.java",
    ROOT / "java" / "src" / "com" / "ricemath" / "agn" / "AgnArrays.java",
)
MAIN = ROOT / "kotlin" / "src" / "main" / "kotlin" / "com" / "ricemath" / "agn" / "kotlin"
WRAPPERS = MAIN / "Functions.kt"
TABLE = ROOT / "kotlin" / "src" / "test" / "kotlin" / "ReplayTable.kt"
TSV = ROOT / "kotlin" / "not-in-this-package.tsv"
README = ROOT / "kotlin" / "README.md"
FUNCTIONS_MD = ROOT / "docs" / "pages" / "functions.md"
SETTINGS_JAVA = ROOT / "java" / "src" / "com" / "ricemath" / "agn" / "Settings.java"
HEADER_LINE = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources."
SUFFIXES = ("_with", "_u", "_propagate", "_budget", "_batch")
KEYWORDS = {
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw",
    "true", "try", "typealias", "typeof", "val", "var", "when", "while",
}  # fmt: skip
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*public static (\S+) (\w+)\(([^)]*)\)\s*\{", re.DOTALL
)
BASIC = {
    "double": "Double", "boolean": "Boolean", "long": "Long", "String": "String", "void": "Unit",
    "double[]": "DoubleArray", "double[][]": "Array<DoubleArray>", "AgnClass[]": "Array<AgnClass>",
}  # fmt: skip
MAX_LINE = 100
IMPORTS = (
    "Agn", "AgnArrays", "AgnClass", "Band", "Budget", "Doublet", "Line", "Measured",
    "Settings", "Uncertain", "WidthKind",
)  # fmt: skip


def load(name: str) -> ModuleType:
    """Load a generator of tools/ as a module."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / f"{name}.py")
    if spec is None or spec.loader is None:
        message = f"cannot load tools/{name}.py"
        raise SystemExit(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def kotlin_type(java: str, nested: set[str]) -> str:
    """Return the Kotlin type of a Java type."""
    if java in BASIC:
        return BASIC[java]
    if java.endswith("[]") and java[:-2] in nested:
        return f"Array<AgnArrays.{java[:-2]}>"
    return f"AgnArrays.{java}" if java in nested else java


def ident(name: str) -> str:
    """Return a name that Kotlin accepts."""
    return f"`{name}`" if name in KEYWORDS else name


def split_params(text: str) -> list[tuple[str, str]]:
    """Return the (type, name) pairs of a Java parameter list."""
    pairs = []
    for part in " ".join(text.split()).split(","):
        if part.strip():
            kind, name = part.strip().rsplit(" ", 1)
            pairs.append((kind, name))
    return pairs


def clean_doc(raw: str) -> list[str]:
    """Return the lines of a Javadoc comment as plain text."""
    lines = [re.sub(r"^\s*\*? ?", "", line) for line in raw.strip().splitlines()]
    text = [html.unescape(line.replace("<p>", "")).rstrip() for line in lines]
    return [line.replace("*/", "* /").replace("{@", "{ @") for line in text]


def parse_java() -> tuple[dict[str, dict], set[str]]:
    """Return the methods of the Java classes, by name, and the nested record names."""
    methods: dict[str, dict] = {}
    nested: set[str] = set()
    for path in JAVA_FILES:
        text = path.read_text(encoding="utf-8")
        if path.stem == "AgnArrays":
            nested = set(re.findall(r"public record (\w+)\(", text))
        for raw, ret, name, params in METHOD.findall(text):
            entry = methods.setdefault(name, {"owner": path.stem, "forms": []})
            entry["forms"].append((ret, split_params(params), clean_doc(raw)))
    return methods, nested


def pick(entry: dict) -> tuple[str, list[tuple[str, str]], list[str], bool]:
    """Return the form with the most parameters and whether it takes settings."""
    ret, params, doc = max(entry["forms"], key=lambda form: len(form[1]))
    with_settings = bool(params) and params[-1] == ("Settings", "settings")
    return ret, params, doc, with_settings


def kdoc(doc: list[str]) -> list[str]:
    """Return the KDoc lines of a Javadoc text."""
    out = ["/**"]
    swap = "the settings, or null for the settings of the process"
    out += [f" * {line}".replace(swap, "the settings").rstrip() for line in doc]
    out.append(" */")
    return out


def wrapper(name: str, entry: dict, nested: set[str]) -> list[str]:
    """Return the Kotlin source lines of one function."""
    ret, params, doc, with_settings = pick(entry)
    shown = []
    for kind, pname in params:
        if with_settings and pname == "settings":
            shown.append("settings: Settings = Settings.defaults()")
        else:
            shown.append(f"{ident(pname)}: {kotlin_type(kind, nested)}")
    call = ", ".join(ident(pname) for _, pname in params)
    result = kotlin_type(ret, nested)
    head = f"fun {name}({', '.join(shown)}): {result} ="
    if len(head) > MAX_LINE:
        head = f"fun {name}(\n    " + ",\n    ".join(shown) + f",\n): {result} ="
    return [*kdoc(doc), head, f"    {entry['owner']}.{name}({call})", ""]


def wrappers_text(methods: dict[str, dict], nested: set[str]) -> str:
    """Return the text of the wrapper file."""
    lines = [
        HEADER_LINE,
        "// Each function calls the Java class of the same name. No calculation is done here.",
        "",
        "package com.ricemath.agn.kotlin",
        "",
        *[f"import com.ricemath.agn.{name}" for name in IMPORTS],
        "",
    ]
    for name, entry in methods.items():
        lines += wrapper(name, entry, nested)
    return "\n".join(lines).rstrip("\n") + "\n"


def table_text(methods: dict[str, dict]) -> str:
    """Return the text of the table of the replay test."""
    rows = []
    for name, entry in methods.items():
        ret, params, _, _ = pick(entry)
        kinds = [kind for kind, _ in params]
        keyed = bool(kinds) and kinds[0] == "String"
        rest = kinds[1:] if keyed else kinds
        if ret != "double" or any(kind != "double" for kind in rest):
            continue
        args = ", ".join(f"a[{i}]" for i in range(len(rest)))
        first = "k, " if keyed else ""
        text = "true" if keyed else "false"
        call = f"{name}({first}{args})"
        rows.append(f'    PlainEntry("{name}", {text}, {len(rest)}) {{ k, a -> {call} }},')
    lines = [
        HEADER_LINE,
        "// The plain functions of all doubles, for the replay test.",
        "",
        "package com.ricemath.agn.kotlin",
        "",
        "/** A plain function: its name, whether it takes a set key, and the number of numbers. */",
        "class PlainEntry(",
        "    val name: String,",
        "    val keyed: Boolean,",
        "    val count: Int,",
        "    val call: (String, DoubleArray) -> Double,",
        ")",
        "",
        "/** The plain functions. */",
        "val plainTable: List<PlainEntry> = listOf(",
        *rows,
        ")",
    ]
    return "\n".join(lines) + "\n"


def header_names() -> list[str]:
    """Return the names of the functions of the C header, without the prefix."""
    gp = load("gen_python")
    return [name for name, _, _ in gp.parse(gp.HEADER.read_text(encoding="utf-8"))]


def suffix_of(name: str, names: list[str]) -> str:
    """Return the suffix of a function name when the base function exists."""
    found = ""
    for suffix in SUFFIXES:
        if name.endswith(suffix) and name[: -len(suffix)] in names:
            found = suffix
    return found


def left_out(names: list[str], methods: dict[str, dict]) -> list[tuple[str, str]]:
    """Return the (function, reason) pairs of the functions with no Kotlin call."""
    settings = SETTINGS_JAVA.read_text(encoding="utf-8")
    out = []
    for name in names:
        suffix = suffix_of(name, names)
        if any(name.endswith(s) and name[:-len(s)] in names for s in ("_f32", "_ratio", "_i64")):
            out.append((name, "the forms of this language come with its own task"))
        elif name.startswith("settings_"):
            if f'"{name}"' not in settings:
                out.append((name, "the Java class Settings does not call this function"))
        elif suffix == "_batch":
            reason = (
                "the batch form fills arrays in one call; "
                f"call `{name[:-6]}` in a loop, the numbers are the same"
            )
            out.append((name, reason))
        elif suffix in ("_with", "_budget") or name in methods:
            continue
        elif not suffix:
            out.append((name, "the Java package has no call for this function"))
    return out


def words() -> dict[str, tuple[str, str]]:
    """Return the (result words, range words) of each function from the functions page."""
    found: dict[str, tuple[str, str]] = {}
    for line in FUNCTIONS_MD.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("| `") and len(cells) >= 3:
            found.setdefault(cells[0].strip("`").split("(")[0], (cells[1], cells[2]))
    return found


def forms_of(name: str, methods: dict[str, dict], *, with_settings: bool) -> str:
    """Return the other forms of a function, as text."""
    forms = ["settings"] if with_settings else []
    forms += [s[1:] for s in ("_u", "_propagate", "_budget") if name + s in methods]
    return ", ".join(forms) if forms else "-"


def unit_of(doc: list[str]) -> str:
    """Return the unit of the result from a documentation text."""
    for line in doc:
        match = re.match(r"Result unit: (.*)\.$", line)
        if match:
            return match.group(1)
    return "-"


def row(name: str, methods: dict[str, dict], said: dict[str, tuple[str, str]]) -> str:
    """Return one table line of a function."""
    ret, params, doc, with_settings = pick(methods[name])
    names = ", ".join(pname for _, pname in params if pname != "settings")
    unit = "class" if ret == "AgnClass" else unit_of(doc)
    result = said.get(name, (doc[0].rstrip("."), ""))[0].replace("|", "/")
    kind = {"double": "Double", "boolean": "Boolean"}.get(ret, ret)
    forms = forms_of(name, methods, with_settings=with_settings)
    return f"| `{name}({names})` | {unit} | {result} ({kind}) | {forms} |"


def is_form(name: str, methods: dict[str, dict]) -> bool:
    """Return True when a Java method is a form of another function."""
    return any(name.endswith(s) and name[: -len(s)] in methods for s in SUFFIXES[1:4])


def table_lines(methods: dict[str, dict], pairs: list[tuple[str, str]]) -> list[str]:
    """Return the lines of the function table of the page."""
    said = words()
    lines = [
        ("The C number forms are listed with their reasons in "
         "[the omitted functions](not-in-this-package.tsv)."), "",
        "| Call | Unit of the result | Result | Forms |", "|---|---|---|---|"]
    lines += [row(n, methods, said) for n in methods if not is_form(n, methods)]
    for name, reason in pairs:
        if any(
            name.endswith(s) and name[:-len(s)] in header_names()
            for s in ("_f32", "_ratio", "_i64")
        ):
            continue
        lines.append(f"| `{name}` | - | not in this package: {reason} | - |")
    done = {name for name, _ in pairs}
    for name in header_names():
        if name.startswith("settings_") and name not in done:
            text = "use the Java class `Settings`, see the Java page"
            lines.append(f"| `{name}` | - | {text} | - |")
    return lines


def derived(methods: dict[str, dict], nested: set[str]) -> dict[Path, str]:
    """Return the text of each file that this generator writes."""
    pairs = left_out(header_names(), methods)
    page = README.read_text(encoding="utf-8")
    start, end = "<!-- functions:start -->", "<!-- functions:end -->"
    a, b = page.index(start) + len(start), page.index(end)
    page = page[:a] + "\n" + "\n".join(table_lines(methods, pairs)) + "\n" + page[b:]
    return {
        WRAPPERS: wrappers_text(methods, nested),
        TABLE: table_text(methods),
        TSV: "".join(f"{name}\t{reason}\n" for name, reason in pairs),
        README: page,
    }


def write_examples(folder: Path) -> None:
    """Write the examples of the page and their expected output into a folder."""
    page = README.read_text(encoding="utf-8")
    found = re.findall(r"```kotlin\n(.*?)```\n\n```output\n(.*?)```", page, re.DOTALL)
    if not found:
        message = "the page has no example with its output"
        raise SystemExit(message)
    for number, (source, output) in enumerate(found, start=1):
        target = folder / f"ex{number}"
        target.mkdir(parents=True, exist_ok=True)
        (target / "Example.kt").write_text(f"package ex{number}\n\n{source}", encoding="utf-8")
        (target / "expected.txt").write_text(output, encoding="utf-8")


def main() -> None:
    """Write the files, or check them, or write the examples."""
    args = sys.argv[1:]
    if args[:1] == ["--examples"]:
        write_examples(Path(args[1]))
        return
    methods, nested = parse_java()
    for path, text in derived(methods, nested).items():
        if "--check" in args:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                message = f"{path.relative_to(ROOT)} differs from the generator output"
                raise SystemExit(message)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
