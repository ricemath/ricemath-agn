"""Write the generated PHP files of php/ from the C header.

It writes php/src/declarations.h, php/src/Agn.php, php/src/ErrorKind.php and the function table
of php/README.md. The option --check fails when a file on disk differs.
Run: python3 -I tools/gen_php.py
"""

import importlib.util
import re
import sys
from dataclasses import dataclass, field
from itertools import starmap
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_agn.h"
SRC = ROOT / "php" / "src"
README = ROOT / "php" / "README.md"
NOT_HERE = ROOT / "php" / "not-in-this-package.tsv"
FUNCTIONS_MD = ROOT / "docs" / "pages" / "functions.md"
NOTICE = "DO NOT EDIT: written by tools/gen_php.py from capi/include/ricemath_agn.h."
ENUMS = {"line": "Line", "width_kind": "WidthKind", "band": "Band", "doublet": "Doublet"}
BOOL_RESULT = {"irac_agn_selected"}
STRUCTURAL = {"detail", "out_value", "out_values", "out_failed_index", "out_gradient", "n"}
PROPAGATE_NAMES = {"values", "std_devs", "correlation"}
OUT_KIND = {"double": "d", "int32_t": "i", "rm_agn_uncertain": "u", "rm_agn_budget": "b"}


@dataclass
class Plan:
    """The shape of one C function, read from its parameters."""

    name: str
    comment: str
    settings: bool = False
    key: str = ""
    inputs: list[tuple[str, str]] = field(default_factory=list)
    out: str = ""
    propagate: bool = False
    batch: bool = False


def load_python_generator() -> ModuleType:
    """Load tools/gen_python.py, which holds the header parser."""
    path = ROOT / "tools" / "gen_python.py"
    spec = importlib.util.spec_from_file_location("gen_python", path)
    if spec is None or spec.loader is None:
        message = f"cannot load {path}"
        raise RuntimeError(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_python"] = module
    spec.loader.exec_module(module)
    return module


GP = load_python_generator()


def input_kind(ctype: str, star: str, name: str) -> str | None:
    """Return the kind letter of one input parameter, or None when it is not supported."""
    if star == "*" and ctype == "double":
        return "a"
    if star:
        return None
    if ctype == "double":
        return "d"
    if ctype == "rm_agn_measured":
        return "m"
    if ctype == "int32_t" and name in ENUMS:
        return "e"
    return None


def add_input(plan: Plan, ctype: str, star: str, pname: str) -> bool:
    """Add one input to the plan; return False when its type is not supported."""
    kind = input_kind(ctype, star, pname)
    if kind is not None:
        plan.inputs.append((pname, kind))
    return kind is not None


def plan_of(name: str, comment: str, params: list[str]) -> Plan | None:
    """Return the plan of a function, or None when a parameter is not supported."""
    plan = Plan(name, comment)
    skip = False
    for text in params:
        if skip:
            skip = False
            continue
        match = re.match(r"(?:const )?([\w ]+?)\s*(\*?)\s*(\w+)$", text)
        if match is None:
            return None
        ctype, star, pname = match.group(1).strip(), match.group(2), match.group(3)
        if pname == "settings":
            plan.settings = True
        elif pname in ("set_key", "curve_key"):
            plan.key, skip = pname, True
        elif pname == "out_value":
            plan.out = OUT_KIND.get(ctype, "")
        elif pname == "out_values":
            plan.out = "i" if ctype == "int32_t" else "d"
            plan.batch = True
        elif pname in PROPAGATE_NAMES:
            plan.propagate = True
        elif pname not in STRUCTURAL and not add_input(plan, ctype, star, pname):
            return None
    return plan if plan.out else None


def read_plans() -> dict[str, Plan]:
    """Return the plan of each function that this package wraps, by C name."""
    plans = {}
    for name, comment, params in GP.parse(HEADER.read_text(encoding="utf-8")):
        if name.startswith("settings_"):
            continue
        plan = plan_of(name, comment, params)
        if plan is not None:
            plans[name] = plan
    for name, plan in plans.items():
        if plan.propagate:
            plan.inputs = plans[name.removesuffix("_propagate") + "_u"].inputs
    return plans


def php_type(kind: str) -> str:
    """Return the PHP type of an input kind."""
    return {"d": "float", "m": "Measured", "a": "array", "e": ""}[kind]


def param_text(pname: str, kind: str) -> str:
    """Return the PHP parameter of one input."""
    type_name = ENUMS[pname] if kind == "e" else php_type(kind)
    return f"{type_name} ${pname}"


def value_text(pname: str, kind: str) -> str:
    """Return the PHP expression that gives the value of one input to the native call."""
    return f"${pname}->value" if kind == "e" else f"${pname}"


def result_type(plan: Plan) -> str:
    """Return the PHP type of the result of a method."""
    if plan.batch:
        return "array"
    if plan.name in BOOL_RESULT:
        return "bool"
    return {"d": "float", "i": "AgnClass", "u": "Uncertain", "b": "Budget"}[plan.out]


def doc_lines(plan: Plan) -> list[str]:
    """Return the doc comment of a method."""
    text = plan.comment.replace("*/", "* /")
    unit = GP.yaml_of(re.sub(r"(_with|_u|_propagate|_budget|_batch)$", "", plan.name)).get("unit")
    lines = ["    /**", f"     * {text}"]
    if unit:
        lines += ["     *", f"     * Result unit: {unit}."]
    if plan.propagate:
        lines += ["     *", "     * @param list<list<float>>|null $correlation one row each"]
    if plan.batch:
        lines += ["     *", "     * @return list<float|AgnClass> one result for each element"]
    lines.append("     */")
    return lines


def call_text(plan: Plan, with_name: str) -> str:
    """Return the PHP expression that calls the native layer for one method."""
    values = ", ".join(starmap(value_text, plan.inputs))
    key = "$set_key" if plan.key else "null"
    settings = "$settings ?? Settings::defaults()" if plan.settings else "null"
    head = f"'rm_agn_{plan.name}', {settings}, {key}, [{values}]"
    flag = "true" if plan.out == "i" else "false"
    if plan.batch:
        call = f"Native::batch({head}, {flag})"
        if plan.out == "i":
            call = f"array_map(static fn (int $c): AgnClass => AgnClass::from($c), {call})"
        return call
    if plan.propagate:
        return f"Native::propagate({head}, $correlation)"
    if plan.out in ("u", "b"):
        return f"Native::{'uncertain' if plan.out == 'u' else 'budget'}({head})"
    wname = f"'rm_agn_{with_name}'" if with_name else "null"
    given = "$settings" if with_name else settings
    call = f"Native::plain('rm_agn_{plan.name}', {wname}, {given}, {key}, [{values}], {flag})"
    if plan.out != "i":
        return call
    return f"{call} !== 0" if plan.name in BOOL_RESULT else f"AgnClass::from({call})"


def method_lines(plan: Plan, with_name: str) -> list[str]:
    """Return the lines of one wrapper method."""
    params = list(starmap(param_text, plan.inputs))
    if plan.key:
        params.insert(0, "string $set_key")
    if plan.propagate:
        params.append("?array $correlation = null")
    if plan.settings or with_name:
        params.append("?Settings $settings = null")
    head = f"    public static function {plan.name}({', '.join(params)}): {result_type(plan)}"
    body = f"        return {call_text(plan, with_name)};"
    return [*doc_lines(plan), head, "    {", body, "    }", ""]


def is_form_of_other(name: str, plans: dict[str, Plan]) -> bool:
    """Return True for a `_with` function, which is a form of its base method."""
    return name.endswith("_with") and name.removesuffix("_with") in plans


def build_agn(plans: dict[str, Plan]) -> str:
    """Return the text of php/src/Agn.php."""
    lines = ["<?php", f"// {NOTICE}", "declare(strict_types=1);", "",
             "namespace RiceMath\\Agn;", "",
             "/** The functions of the library: one static method for each function and form. */",
             "final class Agn", "{", "    private function __construct()", "    {", "    }", ""]
    for name, plan in plans.items():
        if is_form_of_other(name, plans):
            continue
        with_name = name + "_with" if name + "_with" in plans else ""
        lines += method_lines(plan, with_name)
    lines[-1:] = ["}"]
    return "\n".join(lines) + "\n"


def camel(text: str) -> str:
    """Return the CamelCase form of an UPPER_SNAKE name."""
    return "".join(part.capitalize() for part in text.split("_"))


def build_error_kind(header: str) -> str:
    """Return the text of php/src/ErrorKind.php."""
    head = header.split("RM_AGN_WARNING_NONE", 1)[0]
    codes = re.findall(r"#define RM_AGN_(\w+) (\d+)", head)
    lines = ["<?php", f"// {NOTICE}", "declare(strict_types=1);", "",
             "namespace RiceMath\\Agn;", "",
             "/** The kind of an error: the status code of the C library. */",
             "enum ErrorKind: int", "{"]
    lines += [f"    case {camel(n)} = {v};" for n, v in codes]
    lines += ["    /** The C library cannot be loaded. */", "    case Library = -1;",
              "    /** A status code that this version does not know. */",
              "    case Unknown = -2;", "",
              "    /** Return the kind of a status code. */",
              "    public static function fromStatus(int $status): self", "    {",
              "        return self::tryFrom($status) ?? self::Unknown;", "    }", "}"]
    return "\n".join(lines) + "\n"


def build_declarations(header: str) -> str:
    """Return the C declarations for FFI::cdef: no preprocessor line, each type one time."""
    text = re.sub(r"#ifdef __cplusplus.*?#endif", "", header, flags=re.DOTALL)
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [ln.rstrip() for ln in text.splitlines() if not ln.lstrip().startswith("#")]
    # A text field is a void pointer: PHP then gives a pointer, not a string read up to a zero byte.
    lines = [ln.replace("const char*", "const void*") if ln[:1] == " " else ln for ln in lines]
    body = re.sub(r"\n{2,}", "\n", "\n".join(lines)).strip()
    return f"/* {NOTICE} */\n/* One declaration for each type and function. */\n{body}\n"


def words() -> dict[str, tuple[str, str]]:
    """Return name -> (result words, range words) from the tables of docs/pages/functions.md."""
    found: dict[str, tuple[str, str]] = {}
    for line in FUNCTIONS_MD.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("| `") and len(cells) >= 3:
            found.setdefault(cells[0].strip("`").split("(", 1)[0], (cells[1], cells[2]))
    return found


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return text.replace("|", "/")


SETTINGS_ROWS = (
    ("settings_size", "Settings::defaults()", "the size of the block (used by `defaults`)"),
    ("settings_align", "Settings::defaults()", "the alignment of the block (used by `defaults`)"),
    ("settings_default", "Settings::defaults()", "the default settings (Settings)"),
    ("settings_get", "get(key)", "the value and standard deviation of a key (Measured)"),
    ("settings_set", "set(key, value, stdDev)", "sets a key to a number with a standard deviation"),
    ("settings_set_fraction", "setFraction(key, num, den)", "sets a key to an exact fraction"),
    ("settings_set_named", "setNamed(key, setKey)", "sets a key to the value of a calibration set"),
    ("settings_apply_yaml", "applyYaml(yaml)", "applies YAML text (gives the number of keys set)"),
    ("settings_validate", "validate()", "checks the settings; throws an error when not valid"),
)


def left_out() -> list[tuple[str, str]]:
    """Return the (function, reason) lines of php/not-in-this-package.tsv."""
    rows = NOT_HERE.read_text(encoding="utf-8").splitlines() if NOT_HERE.is_file() else []
    return [tuple(r.split("\t", 1)) for r in rows if "\t" in r]  # type: ignore[misc]


def table_row(plan: Plan, said: dict[str, tuple[str, str]], forms: str) -> str:
    """Return one line of the function table."""
    base = re.sub(r"(_with|_u|_propagate|_budget|_batch)$", "", plan.name)
    unit = GP.yaml_of(base).get("unit") or ("class" if plan.out == "i" else "-")
    result, valid = said.get(base, (plan.comment.rstrip("."), "-"))
    kind = "list of results" if plan.batch else {"d": "float", "i": "AgnClass", "u": "Uncertain",
                                                 "b": "Budget"}[plan.out]
    if plan.name in BOOL_RESULT:
        kind = "bool"
    names = ([plan.key] if plan.key else []) + [p for p, _ in plan.inputs]
    call = f"{plan.name}({', '.join(names)})"
    return f"| `{call}` | {cell(unit)} | {cell(result)} ({kind}) | {cell(valid or '-')} | {forms} |"


def build_table(plans: dict[str, Plan]) -> list[str]:
    """Return the lines of the function table."""
    said = words()
    rows = [
        ("The C number forms are listed with their reasons in "
         "[the omitted functions](not-in-this-package.tsv)."), "",
        "| Call | Unit of the result | Result | Valid range | Forms |", "|---|---|---|---|---|"]
    for name, plan in plans.items():
        if is_form_of_other(name, plans) or name.endswith(("_u", "_propagate", "_budget")):
            continue
        extra = [t for t, s in (("settings", "_with"), ("u", "_u"), ("propagate", "_propagate"),
                                ("budget", "_budget")) if name + s in plans]
        rows.append(table_row(plan, said, ", ".join(extra) or "-"))
    for name, plan in plans.items():
        if name.endswith("_batch"):
            rows.append(table_row(plan, said, "batch"))
    rows += [f"| `{n}({c})` | - | {cell(r)} | - | settings |" for n, c, r in SETTINGS_ROWS]
    rows += [f"| `{n}` | - | not in this package: {cell(r)} | - | - |" for n, r in left_out()
             if not GP.number_form(n, {f[0] for f in GP.parse(HEADER.read_text(encoding="utf-8"))})]
    return rows


def readme_text(plans: dict[str, Plan]) -> str:
    """Return php/README.md with the function table between the two marker comments."""
    text = README.read_text(encoding="utf-8")
    start, end = "<!-- functions:start -->", "<!-- functions:end -->"
    if start not in text or end not in text:
        return text
    a, b = text.index(start) + len(start), text.index(end)
    return text[:a] + "\n" + "\n".join(build_table(plans)) + "\n" + text[b:]


def outputs() -> dict[Path, str]:
    """Return the text of each generated file."""
    header = HEADER.read_text(encoding="utf-8")
    plans = read_plans()
    return {
        SRC / "declarations.h": build_declarations(header),
        SRC / "Agn.php": build_agn(plans),
        SRC / "ErrorKind.php": build_error_kind(header),
        README: readme_text(plans),
    }


def main() -> None:
    """Write the files, or with --check compare them."""
    check = "--check" in sys.argv
    for path, text in outputs().items():
        if check:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                message = f"{path.relative_to(ROOT)} differs: run tools/gen_php.py"
                sys.exit(message)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
