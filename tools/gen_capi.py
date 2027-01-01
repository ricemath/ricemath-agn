"""Writes capi/include/ricemath_agn.h from the exports of capi/src/.

Usage: python3 -I tools/gen_capi.py [--check]
With --check the file is not written; the exit code is 1 when the committed header differs.
"""
import re
import sys
from pathlib import Path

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
        elif (line.startswith("pub struct rm_agn_") or line.startswith("pub struct rm_ratio")) and line.endswith("{"):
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


def main():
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


if __name__ == "__main__":
    main()
