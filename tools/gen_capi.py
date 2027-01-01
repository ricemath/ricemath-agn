"""Writes capi/include/ricemath_agn.h from the exports of capi/src/.

Usage: python3 -I tools/gen_capi.py [--check]
With --check the file is not written; the exit code is 1 when the committed header differs.
"""
import csv
import importlib.util
import re
import subprocess
import sys
from functools import cache
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
SOURCES = ["status.rs", "types.rs", "settings.rs", "calls.rs", "calls_more.rs", "calls_u.rs", "batch.rs", "number_forms.rs", "number_forms_generated.rs"]
HEADER = ROOT / "capi" / "include" / "ricemath_agn.h"

SCALARS = {
    "i32": "int32_t", "u32": "uint32_t", "i64": "int64_t", "u64": "uint64_t",
    "usize": "size_t", "f32": "float", "f64": "double", "c_char": "char", "c_void": "void",
}


def ctype(rust):
    rust = rust.strip()
    m = re.fullmatch(r"\*(const|mut)\s+(.+)", rust)
    if m:
        inner = ctype(m.group(2))
        return f"{'const ' if m.group(1) == 'const' else ''}{inner}*"
    return SCALARS.get(rust, rust)


def comment(lines, indent=""):
    lines = list(lines)
    if not lines:
        return ""
    if len(lines) == 1:
        return f"{indent}/* {lines[0]} */\n"
    body = "".join(f"{indent} * {l}".rstrip() + "\n" for l in lines)
    return f"{indent}/*\n{body}{indent} */\n"


def doc_lines(raw):
    out = []
    for l in raw:
        if l.strip() == "# Safety":
            break
        out.append(l.replace("*/", "* /").replace("`", "'"))
    while out and not out[-1]:
        out.pop()
    return out


def parse_struct(lines, i, docs, line):
    """Parse a struct body starting after line i; return (struct, next index)."""
    match = re.match(r"pub struct (\w+)", line)
    name = match[1] if match else line
    fields, fdocs = [], []
    i += 1
    while lines[i].strip() != "}":
        f = lines[i].strip()
        if f.startswith("///"):
            fdocs.append(f[3:].strip())
        else:
            fm = re.fullmatch(r"pub (\w+): ([^,]+),", f)
            if fm:
                fields.append((doc_lines(fdocs), fm[1], ctype(fm[2])))
            fdocs = []
        i += 1
    return (doc_lines(docs), name, fields), i


def parse_func(lines, i, docs, line):
    """Parse a function signature that may span lines; return (func, next index)."""
    sig = line
    while "{" not in sig:
        i += 1
        sig += " " + lines[i].strip()
    m = re.match(r"pub unsafe extern \"C\" fn (\w+)\((.*)\) -> (\S+) \{", sig)
    if m is None:
        sys.exit(f"capi header: cannot parse signature: {sig}")
    args = []
    raw = m[2].strip().rstrip(",")
    for a in [x for x in re.split(r",\s*(?=\w+:)", raw) if x.strip()]:
        n, t = a.split(":", 1)
        args.append(f"{ctype(t)} {n.strip()}")
    return (doc_lines(docs), m[1], ctype(m[3]), args), i


EXPORT = re.compile(r"export(_with)?(_int)?!\((rm_agn_\w+)\((.*)\) => [\w:]+\);")


def parse_export(m, docs):
    """A line of the macros `export!` and `export_with!` of capi/src/calls.rs: one `double` result (`export_int!`: one `int32_t`)."""
    args = ["const void* settings"] if m[1] else []
    for a in [x for x in m[4].split(",") if x.strip()]:
        n, t = a.split(":", 1)
        args.append(f"{ctype(t.split('=>')[0])} {n.strip()}")
    args += ["int32_t* out_value" if m[2] else "double* out_value", "rm_agn_detail* detail"]
    return (doc_lines(docs), m[3], "int32_t", args)


UEXPORT = re.compile(r"export_(u|propagate|budget)!\((rm_agn_\w+)\((settings|none|\(key [\w:]+\)); ?([^;]*)(?:; ?([^)]*))?\) => [\w:]+\);")


def parse_uexport(m, docs):
    """A line of the macros `export_u!`, `export_propagate!` and `export_budget!` of capi/src/calls_u.rs."""
    kind, name, lead, extras, inputs = m.groups()
    args = {"settings": ["const void* settings"], "none": []}.get(lead)
    if args is None:
        args = ["const char* set_key", "size_t set_key_len"]
    for e in [x for x in extras.split(",") if x.strip()]:
        args.append(f"int32_t {e.split('=>')[0].strip()}")
    if kind == "propagate":
        args += ["const double* values", "const double* std_devs", "const double* correlation",
                 "rm_agn_uncertain* out_value", "double* out_gradient"]
    else:
        args += [f"rm_agn_measured {i.strip()}" for i in (inputs or "").split(",") if i.strip()]
        args.append("rm_agn_budget* out_value" if kind == "budget" else "rm_agn_uncertain* out_value")
    args.append("rm_agn_detail* detail")
    return (doc_lines(docs), name, "int32_t", args)


BEXPORT = re.compile(r"export_batch(_class)?!\((rm_agn_\w+)\((settings|none|key); ?([^;]*); ?([^;]*); ?([^)]*)\) => [\w:]+\);")


def parse_bexport(m, docs):
    """A line of the macros `export_batch!` and `export_batch_class!` of capi/src/batch.rs."""
    cls, name, lead, enums, inputs, scalars = m.groups()
    args = {"settings": ["const void* settings"], "none": [],
            "key": ["const char* set_key", "size_t set_key_len"]}[lead]
    for e in [x for x in enums.split(",") if x.strip()]:
        args.append(f"int32_t {e.split('=>')[0].strip()}")
    args += [f"const double* {i.strip()}" for i in inputs.split(",") if i.strip()]
    args += [f"double {s.strip()}" for s in scalars.split(",") if s.strip()]
    args += ["size_t n", "int32_t* out_values" if cls else "double* out_values",
             "size_t* out_failed_index", "rm_agn_detail* detail"]
    return (doc_lines(docs), name, "int32_t", args)


def parse(text):
    consts, structs, funcs = [], [], []
    docs = []
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i].strip()
        if line.startswith("///"):
            docs.append(line[3:].strip())
            i += 1
            continue
        m = re.fullmatch(r"pub const (RM_AGN_\w+): i32 = (-?\d+);", line)
        if m:
            consts.append((doc_lines(docs), m[1], m[2]))
        elif (line.startswith(("pub struct rm_agn_", "pub struct rm_ratio"))) and line.endswith("{"):
            st, i = parse_struct(lines, i, docs, line)
            structs.append(st)
        elif EXPORT.fullmatch(line):
            funcs.append(parse_export(EXPORT.fullmatch(line), docs))
        elif UEXPORT.fullmatch(line):
            funcs.append(parse_uexport(UEXPORT.fullmatch(line), docs))
        elif BEXPORT.fullmatch(line):
            funcs.append(parse_bexport(BEXPORT.fullmatch(line), docs))
        elif line.startswith('pub unsafe extern "C" fn rm_agn_'):
            fn, i = parse_func(lines, i, docs, line)
            funcs.append(fn)
        if not line.startswith("#"):
            docs = []
        i += 1
    return consts, structs, funcs


def build():
    consts, structs, funcs = [], [], []
    for name in SOURCES:
        c, s, fn = parse((ROOT / "capi" / "src" / name).read_text(encoding="utf-8"))
        consts += c
        structs += s
        funcs += fn
    out = [
        (
            "/* ricemath_agn.h: C interface of ricemath-agn.\n"
            " * Generated by tools/gen_capi.py from capi/src/. Do not edit by hand.\n"
            " * Each function returns an int32_t status: 0 is success. Text arguments are a pointer and a\n"
            " * length in bytes (UTF-8, no terminating zero needed).\n */\n"
        ),
        (
            "#ifndef RICEMATH_AGN_H\n#define RICEMATH_AGN_H\n\n#include <stddef.h>\n#include <stdint.h>\n\n"
            '#ifdef __cplusplus\nextern "C" {\n#endif\n\n'
        ),
    ]
    for doc, name, value in consts:
        out.append(comment(doc) + f"#define {name} {value}\n\n")
    for doc, name, fields in structs:
        out.append(comment(doc) + "typedef struct " + name + " {\n")
        for fdoc, fname, ft in fields:
            out.append(comment(fdoc, "    ") + f"    {ft} {fname};\n")
        out.append(f"}} {name};\n\n")
    for doc, name, ret, args in funcs:
        out.append(comment(doc))
        out.append(f"{ret} {name}(" + (", ".join(args) if args else "void") + ");\n\n")
    out.append("#ifdef __cplusplus\n}\n#endif\n\n#endif /* RICEMATH_AGN_H */\n")
    return "".join(out)


def header_main():
    text = build()
    if "--check" in sys.argv:
        try:
            old = HEADER.read_text(encoding="utf-8")
        except OSError:
            old = None
        if old != text:
            sys.exit("capi header: capi/include/ricemath_agn.h differs from the exports; "
                     "run python3 -I tools/gen_capi.py")
        print("capi header: up to date")
        return
    HEADER.parent.mkdir(parents=True, exist_ok=True)
    HEADER.write_text(text, encoding="utf-8")
    print(f"wrote {HEADER}")


NOTE = "// @generated by tools/gen_capi.py. Do not edit.\n"


@cache
def load(name: str) -> ModuleType:
    """Load a sibling generator without depending on the invocation path."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / f"{name}.py")
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load generator {name}")
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


def bindings() -> dict[str, tuple[str, list[list[str]]]]:
    """Return existing C signatures, excluding generated forms."""
    capi = load("gen_capi")
    found = {}
    for source in ("calls.rs", "calls_more.rs"):
        for _, name, _, args in capi.parse((ROOT / "capi/src" / source).read_text())[2]:
            found[name[7:]] = (source[:-3], [a.rsplit(" ", 1) for a in args])
    return found


def emit(row: dict[str, str], source: str, args: list[list[str]], kind: str) -> str:
    """Write one full export; retain the original ABI for nonnumeric arguments."""
    name = row["function"]
    exact = row["ratio"] == "exact" and kind != "f32"
    output = next(t for t, n in args if n == "out_value")[:-1]
    result_type = (
        "rm_ratio"
        if exact
        else (
            "f32"
            if kind == "f32" and output == "double"
            else "i32"
            if output == "int32_t"
            else "f64"
        )
    )
    types = {
        "double": {"f32": "f32", "ratio": "rm_ratio", "i64": "i64"}[kind],
        "int32_t": "i32",
        "size_t": "usize",
        "const void*": "*const c_void",
        "const char*": "*const c_char",
    }
    inputs = [(t, n) for t, n in args if n not in ("out_value", "detail")]
    params = [f"{n}: {types[t]}" for t, n in inputs]
    params += [f"out_value: *mut {result_type}", "detail: *mut rm_agn_detail"]
    lines = [
        f"/// Number form of `rm_agn_{name}`.",
        "///",
        "/// # Safety",
        "/// Pointers have the same validity and alignment requirements as the plain call.",
        "#[unsafe(no_mangle)]",
        f'pub unsafe extern "C" fn rm_agn_{name}_{kind}(',
        *[f"    {p}," for p in params],
        ") -> i32 {",
        "    // SAFETY: the caller supplies valid pointers as required by the plain C boundary.",
        "    unsafe {",
        "        guard(detail, || {",
        "            let output = out(out_value)?;",
    ]
    for t, n in inputs:
        if t == "double" and not exact:
            expr = (
                f"f64::from({n})"
                if kind == "f32"
                else f"checked_real({n}.num, {n}.den)?"
                if kind == "ratio"
                else f"checked_real({n}, 1)?"
            )
            lines.append(f"            let {n} = {expr};")
    if exact:
        real = [
            f"({n}.num, {n}.den)" if kind == "ratio" else n
            for t, n in inputs
            if t == "double"
        ]
        lines += [
            f"            let value = ricemath_agn::{row['module']}::{name}_ratio({', '.join(real)})",
            "                .map_err(|e| failure_of_error(&e))?;",
            "            let num = i64::try_from(value.numer()).map_err(|_| Failure::code(RM_AGN_OUT_OF_RANGE))?;",
            "            let den = i64::try_from(value.denom()).map_err(|_| Failure::code(RM_AGN_OUT_OF_RANGE))?;",
            "            *output = rm_ratio { num, den };",
        ]
    else:
        call = ", ".join([n for _, n in inputs] + ["&raw mut value", "detail"])
        lines += [
            f"            let mut value = {'0_i32' if output == 'int32_t' else '0.0_f64'};",
            f"            let status = crate::{source}::rm_agn_{name}({call});",
            "            if status != 0 {",
            "                return Err(Failure { status, detail: if detail.is_null() { rm_agn_detail::new(status) } else { *detail } });",
            "            }",
        ]
        if kind == "f32" and output == "double":
            lines += [
                "            if !value.is_finite() || value.abs() > f64::from(f32::MAX) {",
                "                return Err(Failure::code(RM_AGN_NOT_FINITE));",
                "            }",
                "            *output = value as f32;",
            ]
        else:
            lines += ["            *output = value;"]
    return "\n".join([*lines, "            Ok(())", "        })", "    }", "}", ""])


def example_leads(row: dict[str, str]) -> list:
    """Translate the shared Rust example into C argument expressions."""
    rust = load("gen_number_forms")
    examples = rust.split_top(row["example"])
    funcs = {f.name: f for f in rust.read_module(row["module"])}
    params = funcs[row["function"]].params
    leads = []
    for p, ex in zip(params, examples, strict=True):
        if p.kind == "real":
            value = rust.number(ex)
            leads.append(("real", value))
        elif p.type == "&Settings":
            leads.append(("settings", "s.as_ptr().cast()"))
        elif ex.startswith("&"):
            key = f"({ex[1:]}).key"
            if "Demarcation::" in ex:
                key = f"(match {ex[1:]} {{ Demarcation::Hyperbola(c) => c.key, Demarcation::Line(c) => c.key }})"
            key = key.replace("crate::", "ricemath_agn::")
            leads.extend([("same", f"{key}.as_ptr().cast()"), ("same", f"{key}.len()")])
        else:
            variants = {
                "HBeta": 1,
                "HAlpha": 0,
                "MgII": 2,
                "CIV": 3,
                "LineDispersion": 1,
                "Fwhm": 0,
                "Angstrom5100": 0,
                "Angstrom3000": 1,
                "Angstrom1350": 2,
                "Sii": 0,
                "Oii": 1,
                "Hbeta": 0,
                "Halpha": 1,
                "Oiii5007": 2,
            }
            enum_value = str(variants[ex.rsplit("::", 1)[1]]) if "::" in ex else ex
            leads.append(("same", enum_value))
    return leads


def test(row: dict[str, str], args: list[list[str]], kind: str, forms: str) -> str:
    """Generate a call using the shared list example, and compare with its plain call."""
    name = row["function"]
    leads = example_leads(row)
    calls = []
    exact = row["ratio"] == "exact" and kind != "f32"
    is_int = any(t == "int32_t*" and n == "out_value" for t, n in args)
    for typ, ex in leads:
        if typ != "real":
            calls.append(ex)
        elif kind == "f32":
            calls.append(f"{float(ex)!r}_f32")
        elif kind == "ratio":
            if abs(ex.numerator) >= 2**63 or ex.denominator >= 2**63:
                return ""
            calls.append(f"rm_ratio {{ num: {ex.numerator}, den: {ex.denominator} }}")
        elif ex.denominator != 1 or abs(ex.numerator) >= 2**63:
            # An integer form uses exact integer inputs derived by rounding the list example.
            calls.append(str(round(ex)))
        else:
            calls.append(str(ex.numerator))
    plain = [
            f"f64::from({call})"
            if typ == "real" and kind == "f32"
            else f"({call}).num as f64 / ({call}).den as f64"
            if typ == "real" and kind == "ratio"
            else f"{call}_f64"
            if typ == "real"
            else call
        for (typ, _ex), call in zip(leads, calls, strict=True)
    ]
    init = (
        "rm_ratio { num: 0, den: 1 }"
        if exact
        else "0_i32"
        if is_int
        else "0.0_f32"
        if kind == "f32"
        else "0.0_f64"
    )
    check = "assert_eq!(status, plain_status);"
    if kind == "f32" and not is_int:
        check = "if plain_status == 0 && expected.abs() > f64::from(f32::MAX) { assert_eq!(status, 11); } else { assert_eq!(status, plain_status); }"
    compare = (
        "assert_eq!(result.num as f64 / result.den as f64, expected);"
        if exact
        else "assert_eq!(result, expected as f32);"
        if kind == "f32" and not is_int
        else "assert_eq!(result, expected);"
    )
    return "\n".join(
        [
            f"#[test]\nfn {name}_{kind}_example() {{",
            "    let mut s = [0_u128; 1024];",
            "    let mut detail = rm_agn_detail::new(0);",
            f"    let mut result = {init};",
            f"    let mut expected = {'0_i32' if is_int else '0.0_f64'};",
            "    // SAFETY: all pointers refer to live, aligned caller storage or static keys.",
            "    unsafe {",
            "        assert_eq!(settings::rm_agn_settings_default(s.as_mut_ptr().cast(), &mut detail), 0);",
            f"        let status = forms::rm_agn_{name}_{kind}({', '.join(calls)}, &mut result, &mut detail);",
            f"        let plain_status = {forms}::rm_agn_{name}({', '.join(plain)}, &mut expected, &mut detail);",
            f"        {check}",
            f"        if status == 0 {{ {compare} }}",
            "    }",
            "}",
            "",
        ]
    )


def exclusion(binding) -> str:
    """Explain why the existing binding cannot carry scalar number forms."""
    reason = ""
    if binding is None:
        reason = "the present C binding has no plain call"
    elif any(
        t
        not in (
            "double",
            "int32_t",
            "size_t",
            "const char*",
            "const void*",
            "double*",
            "int32_t*",
            "rm_agn_detail*",
        )
        or (
            t.endswith("*")
            and n
            not in (
                "settings",
                "set_key",
                "set_key_len",
                "curve_key",
                "out_value",
                "detail",
            )
        )
        for t, n in binding[1]
    ):
        reason = "the present C list or structure binding cannot carry these forms without conversion storage"
    elif not any(t == "double" for t, _ in binding[1]):
        reason = "no scalar real parameter in the present C binding"
    return reason


def number_forms_main() -> None:
    """Write the exports, coverage manifest and generated example tests, or check them."""
    known = bindings()
    source = [
        NOTE,
        "//! C number forms from the shared index.\n",
        '#![expect(clippy::multiple_unsafe_ops_per_block, clippy::cast_possible_truncation, clippy::similar_names, reason = "checked C numeric boundary")]\n',
        "use core::ffi::{c_char, c_void};\nuse crate::number_forms::{checked_real, rm_ratio};\nuse crate::settings::{guard, out};\n",
        "use crate::status::{Failure, RM_AGN_NOT_FINITE, RM_AGN_OUT_OF_RANGE, failure_of_error};\n",
        "use crate::types::rm_agn_detail;\n",
    ]
    tests = [
        NOTE,
        "//! Example calls generated from the shared number-form index.\n",
        '#![expect(clippy::borrow_as_ptr, clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::multiple_unsafe_ops_per_block, reason = "generated C example comparisons and caller storage")]\n',
        "use ricemath_agn::*; use ricemath_agn::diagnostics::Demarcation;\nuse ricemath_agn_capi::{number_forms::rm_ratio, number_forms_generated as forms, calls, calls_more, settings, types::rm_agn_detail};\n",
    ]
    report = ["module\tfunction\tf32\tratio\ti64\treason\n"]
    missing = []
    with (ROOT / "docs/number-forms.tsv").open() as file:
        for row in csv.DictReader(file, delimiter="\t"):
            name = row["function"]
            binding = known.get(name)
            reason = exclusion(binding)
            cells = []
            for kind, column in (
                ("f32", "f32"),
                ("ratio", "ratio"),
                ("i64", "integer"),
            ):
                if row[column] == "-" or reason or binding is None:
                    cells.append("-")
                else:
                    cells.append(f"rm_agn_{name}_{kind}")
                    source.append(emit(row, binding[0], binding[1], kind))
                    tests.append(test(row, binding[1], kind, binding[0]))
            report.append(
                "\t".join([row["module"], name, *cells, reason or row["reason"]]) + "\n"
            )
            if reason and any(row[c] != "-" for c in ("f32", "ratio", "integer")):
                missing.append(f"- `{name}`: {reason}.")
    files = {
        "capi/src/number_forms_generated.rs": "".join(source),
        "capi/tests/number_forms_generated.rs": "".join(tests),
        "docs/c-number-forms.tsv": "".join(report),
    }
    for path, text in list(files.items()):
        if path.endswith(".rs"):
            formatted = re.sub(r"(?<![\w.])\d{5,}", lambda m: f"{int(m[0]):_}", text)
            run = subprocess.run(
                ["/usr/bin/env", "rustfmt", "--edition", "2024", "--emit", "stdout"],
                input=formatted,
                text=True,
                capture_output=True,
                check=True,
            )
            files[path] = run.stdout
    for path, text in files.items():
        target = ROOT / path
        if "--check" in sys.argv:
            if not target.exists() or target.read_text() != text:
                sys.exit(f"C number forms: {path} is stale")
        else:
            target.write_text(text)
    print("C number forms: current")



def main():
    number_forms_main()
    header_main()


if __name__ == "__main__":
    main()
