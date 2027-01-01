"""Writes the generated files of the R package r/ from capi/include/ricemath_agn.h (the same function list as
tools/gen_python.py): r/R/functions.R, r/src/wrappers.c, r/src/init.c, r/src/ricemath_agn.h, r/man/functions.Rd and
r/NAMESPACE. `--check` fails when a file on disk differs. Run: python3 -I tools/gen_r.py"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_python as gp

ROOT = gp.ROOT
ENUM_PREFIX = {"Line": "LINE", "WidthKind": "WIDTH", "Band": "BAND", "Doublet": "DOUBLET"}
SETTINGS_ROUTINES = [("rmr_settings_default", 0), ("rmr_settings_apply", 4), ("rmr_settings_get", 2),
                     ("rmr_settings_set", 4), ("rmr_settings_set_named", 3), ("rmr_settings_yaml", 1),
                     ("rmr_settings_fingerprint", 1), ("rmr_settings_info_all", 0),
                     ("rmr_settings_set_fraction", 4), ("rmr_settings_validate", 1)]
HAND_EXPORTS = ["settings", "settings_from_file", "settings_from_env", "set_default_settings", "settings_yaml",
                "describe_settings", "settings_get", "settings_set", "settings_set_fraction",
                "settings_validate", "ricemath_agn_error"]


def enums(header):
    out = {}
    for kind, prefix in list(ENUM_PREFIX.items()) + [("Class", "CLASS")]:
        pairs = re.findall(r"#define RM_AGN_" + prefix + r"_([A-Z0-9_]+) (-?\d+)", header)
        out[kind] = [(n.lower(), int(v)) for n, v in pairs if not (prefix == "LINE" and n.startswith("GAS"))]
    return out


def rd(text):
    return text.replace("\\", "\\\\").replace("%", "\\%").replace("{", "\\{").replace("}", "\\}")


def c_function(spec):
    n, _comment, set_key, kinds, out, forms, has_with = spec
    vec, acc, ctype = ("REALSXP", "REAL", "double") if out == "d" else ("INTSXP", "INTEGER", "int32_t")
    head = (["blk"] if has_with else []) + (["kp", "kl"] if set_key else [])
    L = [f"SEXP rmr_{n}(SEXP st, SEXP key, SEXP args, SEXP sds, SEXP useu)", "{", f"    RMR_BEGIN({vec})"]
    L.append("    " + " ".join(f"RMR_D({k})" if kind == "d" else f"RMR_E({k})" for k, (_x, kind) in enumerate(kinds)))
    plain = ", ".join(head + [f"a{k}[i]" for k in range(len(kinds))] + ["&o", "&d"])
    name = f"rm_agn_{n}_with" if has_with else f"rm_agn_{n}"
    L += ["    RMR_LOOP", f"    RMR_PLAIN({ctype}, {acc}, {name}({plain}))"]
    if "u" in forms:
        ua = ", ".join(head + [f"rmr_m(a{k}[i], s{k}[i])" if kind == "d" else f"a{k}[i]"
                               for k, (_x, kind) in enumerate(kinds)] + ["&o", "&d"])
        L.append(f"    RMR_U(rm_agn_{n}_u({ua}))")
    else:
        L.append("    RMR_NOU")
    L += ["    RMR_END", "}", ""]
    return L


def r_function(spec):
    n, _comment, set_key, kinds, out, forms, has_with = spec
    sig = (["set_key"] if set_key else []) + [a for a, _ in kinds] + ["std_dev = NULL"]
    if has_with:
        sig.append("settings = NULL")
    names = ", ".join(f'"{a}"' for a, _ in kinds)
    knds = ", ".join(f'"{k}"' for _, k in kinds)
    args = ", ".join(a for a, _ in kinds)
    call = ("  .rmr_run(" + f"rmr_{n}, c({names}), c({knds}), list({args}), std_dev, "
            + f"{'settings' if has_with else 'NULL'}, {'set_key' if set_key else 'NULL'}, "
            + f"{'TRUE' if has_with else 'FALSE'}, {'TRUE' if 'u' in forms else 'FALSE'}, \"{out}\")")
    return [f"{n} <- function({', '.join(sig)}) {{", call, "}", ""]



def budget_function(spec):
    n, _comment, set_key, kinds, _out, _forms, has_with = spec
    head = (["blk"] if has_with else []) + (["kp", "kl"] if set_key else [])
    args = head + [f"rmr_m(a{k}[i], s{k}[i])" if kind == "d" else f"a{k}[i]"
                   for k, (_, kind) in enumerate(kinds)] + ["&o", "&d"]
    lines = [f"SEXP rmr_{n}(SEXP st, SEXP key, SEXP args, SEXP sds, SEXP useu)",
             "{", "    RMR_BEGIN(REALSXP)",
             "    SEXP parts = PROTECT(allocMatrix(REALSXP, n, 3));"]
    lines += ["    " + " ".join(f"RMR_D({k})" if kind == "d" else f"RMR_E({k})"
                               for k, (_, kind) in enumerate(kinds)),
              "    RMR_LOOP", "        rm_agn_budget o; memset(&o, 0, sizeof o);",
              f"        status = rm_agn_{n}({', '.join(args)});",
              "        if (status) { at = i + 1; break; }",
              "        REAL(val)[i] = o.value; REAL(sd)[i] = o.total;",
              "        INTEGER(wk)[i] = o.warning_kind;",
              "        SET_STRING_ELT(wi, i, o.warning_input ? mkCharLenCE(o.warning_input, (int)o.warning_input_len, CE_UTF8) : NA_STRING);",
              "        REAL(parts)[i] = o.from_inputs; REAL(parts)[n+i] = o.from_settings; REAL(parts)[2*n+i] = o.scatter;",
              "    }",
              "    if (status) { UNPROTECT(5); return rmr_error(status, &d, at); }",
              "    SEXP res = PROTECT(allocVector(VECSXP, 5));",
              "    SET_VECTOR_ELT(res, 0, val); SET_VECTOR_ELT(res, 1, sd);",
              "    SET_VECTOR_ELT(res, 2, wk); SET_VECTOR_ELT(res, 3, wi); SET_VECTOR_ELT(res, 4, parts);",
              "    UNPROTECT(6); return res;", "}", ""]
    return lines


def extra_input(typ, star, arg, index):
    kind = gp.ENUM_OF.get(arg, "d")
    if star:
        kind = "components" if typ == "rm_agn_gaussian_component" else "array"
        value = "components" if kind == "components" else f"REAL(VECTOR_ELT(args, {index}))"
    elif typ == "uint64_t":
        kind, value = "count", f"(uint64_t)asReal(VECTOR_ELT(args, {index}))"
    else:
        value = (f"asInteger(VECTOR_ELT(args, {index}))" if typ == "int32_t"
                 else f"asReal(VECTOR_ELT(args, {index}))")
    return kind, value


def extra_params(params):
    args, call, kinds = [], [], []
    settings, set_key, output = False, False, ""
    fixed = {"settings": "rmr_block(st)", "set_key": "rmr_text(key)",
             "set_key_len": "strlen(rmr_text(key))", "detail": "&d", "out_value": "&o",
             "out_failed_index": "&failed", "n": "n"}
    for param in params:
        m = re.match(r"(const )?([\w ]+?)(\*?)\s*(\w+)$", param)
        if m is None:
            message = f"Unsupported C parameter declaration: {param}"
            raise ValueError(message)
        typ, star, arg = m.group(2).strip(), m.group(3), m.group(4)
        settings |= arg == "settings"
        set_key |= arg == "set_key"
        if arg in ("out_value", "out_values"):
            output = typ
        if arg in fixed:
            call.append(fixed[arg])
        elif arg == "out_values":
            call.append("REAL(result)" if typ == "double" else "INTEGER(result)")
        elif arg.endswith("_len"):
            call.append("count" if arg == "components_len" else
                        f"(size_t)XLENGTH(VECTOR_ELT(args, {len(args)-1}))")
        else:
            kind, value = extra_input(typ, star, arg, len(args))
            args.append(arg)
            kinds.append(kind)
            call.append(value)
    return args, call, kinds, settings, set_key, output


def extra_functions(items, header):
    """Generate array and record glue directly from the C declarations."""
    rs, cs, specs = [], [], []
    for name, comment, params in items:
        if not (name.endswith("_batch") or name in (
                "profile_velocities", "gaussian_sum_velocities", "double_power_law_mag_parameters",
                "one_over_va_density", "binned_density")):
            continue
        batch = name.endswith("_batch")
        args, call, kinds, settings, set_key, output = extra_params(params)
        signature = (["set_key"] if set_key else []) + args + (["settings = NULL"] if settings else [])
        rs += [f"{name} <- function({', '.join(signature)}) {{",
               (f"  .rmr_extra(rmr_{name}, list({', '.join(args)}), c({', '.join(repr(k) for k in kinds)}), "
               f"{'settings' if settings else 'NULL'}, {'set_key' if set_key else 'NULL'}, "
               f"{str(batch).upper()}, {str(output == 'int32_t').upper()})"), "}", ""]
        cs += [f"SEXP rmr_{name}(SEXP st, SEXP key, SEXP args, SEXP unused, SEXP flag)", "{",
               "    (void)st; (void)key; (void)unused; (void)flag;",
               "    rm_agn_detail d; memset(&d, 0, sizeof d);"]
        if "components" in kinds:
            cs += ["    SEXP a = VECTOR_ELT(args, 0); size_t count = (size_t)XLENGTH(a) / 3;",
                   "    rm_agn_gaussian_component *components = (rm_agn_gaussian_component *)R_alloc(count, sizeof *components);",
                   "    for (size_t i = 0; i < count; i++) {",
                   "        components[i].flux = REAL(a)[3*i]; components[i].velocity_km_s = REAL(a)[3*i+1];",
                   "        components[i].sigma_km_s = REAL(a)[3*i+2];", "    }"]
        if batch:
            vector_index = kinds.index("array")
            cs += [f"    size_t n = (size_t)XLENGTH(VECTOR_ELT(args, {vector_index})); size_t failed = 0;",
                   f"    SEXP result = PROTECT(allocVector({'REALSXP' if output == 'double' else 'INTSXP'}, n));",
                   f"    int32_t status = rm_agn_{name}({', '.join(call)});",
                   "    if (status) { UNPROTECT(1); return rmr_error(status, &d, failed + 1); }",
                   "    UNPROTECT(1); return result;", "}", ""]
        else:
            record = re.search(
                r"typedef struct " + output + r" \{(.*?)\} " + output, header, re.DOTALL)
            if record is None:
                message = f"Missing C result record declaration: {output}"
                raise ValueError(message)
            fields = re.findall(r"(?:double|int32_t) (\w+);", record.group(1))
            fields = [f for f in fields if f != "warning_kind"]
            cs += [f"    {output} o; memset(&o, 0, sizeof o);",
                   f"    int32_t status = rm_agn_{name}({', '.join(call)});",
                   "    if (status) return rmr_error(status, &d, 0);",
                   f"    SEXP result = PROTECT(allocVector(REALSXP, {len(fields)}));",
                   f"    SEXP names = PROTECT(allocVector(STRSXP, {len(fields)}));"]
            for i, field in enumerate(fields):
                cs += [f'    REAL(result)[{i}] = o.{field}; SET_STRING_ELT(names, {i}, mkChar("{field}"));']
            cs += ["    setAttrib(result, R_NamesSymbol, names); UNPROTECT(2); return result;", "}", ""]
        specs.append((name, comment, signature))
    return rs, cs, specs

def build():
    header = gp.HEADER.read_text(encoding="utf-8")
    funcs, _specials = gp.collect(gp.parse(header))
    funcs = [f for f in funcs if all(k in ("d", "Line", "WidthKind", "Band", "Doublet") for _, k in f[3])]
    budgets = [(f[0] + "_budget", f[1], f[2], f[3], "b", ["u"], f[6])
               for f in funcs if "budget" in f[5]]
    extra_r, extra_c, extras = extra_functions(gp.parse(header), header)
    files = {}
    rl = ["# Generated by tools/gen_r.py from the C header. Do not edit by hand.", "",
          ".RMR_ENUMS <- list("]
    en = enums(header)
    rl.append(",\n".join("  " + k + " = c(" + ", ".join(f'"{a}" = {b}L' for a, b in v) + ")" for k, v in en.items()))
    rl += [")", ""]
    for f in funcs + budgets:
        rl += r_function(f)
    rl += extra_r
    files["r/R/functions.R"] = "\n".join(rl).rstrip() + "\n"
    c = ['/* Generated by tools/gen_r.py from the C header. Do not edit by hand. */', '#include "rmr.h"', ""]
    for f in funcs:
        c += c_function(f)
    for f in budgets:
        c += budget_function(f)
    c += extra_c
    files["r/src/wrappers.c"] = "\n".join(c).rstrip() + "\n"
    ini = ['/* Generated by tools/gen_r.py. Registers the routines. */', '#include "rmr.h"', "#include <R_ext/Rdynload.h>",
           ""]
    names = [(f"rmr_{f[0]}", 5) for f in funcs + budgets] + [("rmr_" + f[0], 5) for f in extras] + SETTINGS_ROUTINES
    ini += ["extern SEXP " + n + "(" + ", ".join(["SEXP"] * k or ["void"]) + ");"
            for n, k in names]
    ini += ["", "static const R_CallMethodDef methods[] = {"]
    ini += [f'    {{"{n}", (DL_FUNC)&{n}, {k}}},' for n, k in names]
    ini += ["    {NULL, NULL, 0}", "};", "", "void R_init_ricemathagn(DllInfo *dll)", "{",
            "    R_registerRoutines(dll, NULL, methods, NULL, NULL);", "    R_useDynamicSymbols(dll, FALSE);", "}"]
    files["r/src/init.c"] = "\n".join(ini) + "\n"
    files["r/src/ricemath_agn.h"] = header
    exports = [f[0] for f in funcs + budgets] + [f[0] for f in extras] + HAND_EXPORTS
    files["r/NAMESPACE"] = ("# Generated by tools/gen_r.py. Do not edit by hand.\nuseDynLib(ricemathagn, .registration = TRUE)\n"
                            + "".join(f"export({e})\n" for e in sorted(exports)))
    rdl = ["% Generated by tools/gen_r.py. Do not edit by hand.", "\\name{ricemathagn-functions}",
           "\\alias{ricemathagn-functions}"]
    rdl += [f"\\alias{{{f[0]}}}" for f in funcs + budgets] + [f"\\alias{{{f[0]}}}" for f in extras] + [f"\\alias{{{n}}}" for n in ("settings_set_fraction", "settings_validate")]
    rdl += ["\\title{Formulas for active galactic nuclei}",
            ("\\description{Each function takes vectors, an optional \\code{std_dev} (a list with one element for each "
             "numeric argument, or a vector for a single numeric argument; the result then has the columns value, "
             "std_dev and warning) and an optional \\code{settings}.}"), "\\usage{"]
    for f in funcs + budgets:
        sig = (["set_key"] if f[2] else []) + [a for a, _ in f[3]] + ["std_dev = NULL"] + (["settings = NULL"] if f[6] else [])
        rdl.append(f"{f[0]}({', '.join(sig)})")
    rdl += [f"{n}({', '.join(sig)})" for n, _, sig in extras]
    rdl += ["settings_set_fraction(s, key, num, den)", "settings_validate(s = NULL)"]
    rdl += ["}", "\\arguments{\\item{...}{The arguments are named as in the usage. A name ends with its unit.}}",
            "\\value{A numeric vector, a character vector (a class) or a data frame (with \\code{std_dev}).}",
            "\\details{"]
    rdl += [f"\\item{{\\code{{{f[0]}}}}}{{{rd(f[1])}}}" for f in funcs + budgets] + [f"\\item{{\\code{{{n}}}}}{{{rd(comment)}}}" for n, comment, _ in extras]
    rdl += ["}", "\\examples{", "eddington_luminosity_erg_s(1e8)", "}"]
    rdl = [x.replace("\\details{", "\\section{Functions}{\\describe{", 1) if x == "\\details{" else x for x in rdl]
    i = rdl.index("\\examples{")
    rdl.insert(i, "}")
    files["r/man/functions.Rd"] = "\n".join(rdl) + "\n"
    return files


def main():
    files = build()
    bad = []
    for rel, text in files.items():
        p = ROOT / rel
        if "--check" in sys.argv:
            if not p.is_file() or p.read_text(encoding="utf-8") != text:
                bad.append(rel)
        else:
            p.write_text(text, encoding="utf-8")
    if bad:
        sys.exit(", ".join(bad) + " differ from the generator output: run tools/gen_r.py")


if __name__ == "__main__":
    main()
