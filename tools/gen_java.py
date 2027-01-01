"""Writes java/generated/com/ricemath/agn/Agn.java from capi/include/ricemath_agn.h and spec/functions/*.yaml.
It uses the header parser of tools/gen_python.py. `--check` fails when the file on disk differs.
Run: python3 -I tools/gen_java.py"""
import html
import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "java" / "generated" / "com" / "ricemath" / "agn" / "Agn.java"
_spec = importlib.util.spec_from_file_location("gen_python", ROOT / "tools" / "gen_python.py")
assert _spec is not None and _spec.loader is not None
gp = importlib.util.module_from_spec(_spec)
sys.modules["gen_python"] = gp
_spec.loader.exec_module(gp)

JAVA_ENUM = {"Line": "Line", "WidthKind": "WidthKind", "Band": "Band", "Doublet": "Doublet"}
RESERVED = {"class", "int", "long", "double", "new", "default", "package", "final", "static", "var", "enum"}


def esc(text):
    return html.escape(text.replace("{@", "{ @"), quote=False)


def ident(name):
    return name + "_" if name in RESERVED else name


def params(set_key, kinds, measured):
    out = ["String setKey"] if set_key else []
    for name, kind in kinds:
        if kind in ("d", "m"):
            out.append(f"{'Measured' if measured else 'double'} {ident(name)}")
        else:
            out.append(f"{JAVA_ENUM[kind]} {ident(name)}")
    return out


def values(kinds):
    items = [ident(name) if kind in ("d", "m") else f"{ident(name)}.code()" for name, kind in kinds]
    return "new Object[] {" + ", ".join(items) + "}"


def kind_letters(kinds):
    return "".join("d" if k in ("d", "m") else "i" for _, k in kinds)


def javadoc(n, comment, y, set_key, kinds, measured, extra, ret, settings):
    lines = ["    /**", f"     * {esc(comment)}", "     *"]
    if y.get("unit"):
        lines.append(f"     * <p>Result unit: {esc(y['unit'])}.")
    if y.get("equation"):
        lines.append(f"     * <p>Formula: {esc(y['equation'])}.")
    lines.append(f"     * <p>Source: record {esc(y.get('record', 'see spec/functions/' + n + '.yaml'))}.")
    lines.append("     *")
    if set_key:
        lines.append("     * @param setKey the key of the calibration set")
    for name, kind in kinds:
        what = "the number with its standard deviation" if measured and kind in ("d", "m") else "the argument"
        lines.append(f"     * @param {ident(name)} {what} (see the name for the unit)")
    for pname, text in extra:
        lines.append(f"     * @param {pname} {text}")
    if settings:
        lines.append("     * @param settings the settings, or null for the settings of the process")
    lines.append(f"     * @return {ret}")
    lines.append("     */")
    return lines


def method(n, comment, spec, form, with_settings, y):
    _, _, set_key, kinds, out, _, has_with = spec
    measured = form in ("u", "budget", "propagate")
    ps = params(set_key, kinds, measured)
    extra = []
    suffix = {"plain": "", "u": "_u", "budget": "_budget", "propagate": "_propagate"}[form]
    if form == "propagate":
        ps.append("double[][] correlation")
        extra.append(("correlation", "the correlation matrix of the numbers, one row for each number"))
    if with_settings:
        ps.append("Settings settings")
    st = "settings" if with_settings else ("Settings.defaults()" if has_with else "null")
    wi = "true" if has_with else "false"
    sk = "setKey" if set_key else "null"
    vals = values(kinds)
    if form == "plain":
        integer = out == "int"
        ret_type = "double"
        call = f'Native.plain("{n}", {wi}, {st}, {sk}, "{kind_letters(kinds)}", {vals}, {str(integer).lower()})'
        if integer:
            if n == "irac_agn_selected":
                ret_type, expr = "boolean", f"((Integer) {call}) != 0"
            else:
                ret_type, expr = "AgnClass", f"AgnClass.of((Integer) {call})"
        else:
            expr = f"(Double) {call}"
        ret = "the result"
    elif form == "u":
        ret_type, ret = "Uncertain", "the value, the standard deviation and a warning (or null)"
        expr = f'Native.uncertain("{n}", {wi}, {st}, {sk}, "{kind_letters(kinds)}", {vals})'
    elif form == "budget":
        ret_type, ret = "Budget", "the three parts of the uncertainty and their total"
        expr = f'Native.budget("{n}", {wi}, {st}, {sk}, "{kind_letters(kinds)}", {vals})'
    else:
        ret_type, ret = "Uncertain", "the value, the standard deviation and a warning (or null)"
        expr = f'Native.propagate("{n}", {wi}, {st}, {sk}, "{kind_letters(kinds)}", {vals}, correlation)'
    L = javadoc(n, comment, y, set_key, kinds, measured, extra, ret, with_settings)
    L.append(f"    public static {ret_type} {n}{suffix}({', '.join(ps)}) {{")
    L.append(f"        return {expr};")
    L.append("    }")
    L.append("")
    return L


def batches():
    """Batch parameter shapes are read from the C header, including shared scalar inputs."""
    for name, comment, arguments in gp.parse(gp.HEADER.read_text(encoding="utf-8")):
        if not name.endswith("_batch"):
            continue
        inputs = []
        output = None
        for argument in arguments:
            field = argument.split()[-1].lstrip("*")
            if field in ("settings", "set_key_len", "n", "out_failed_index", "detail"):
                continue
            if field == "out_values":
                output = "AgnClass[]" if "int32_t" in argument else "double[]"
                continue
            kind = ("String" if field == "set_key" else "double[]" if "double*" in argument
                    else JAVA_ENUM[gp.ENUM_OF[field]] if "int32_t" in argument else "double")
            inputs.append((field, kind))
        if output is None:
            message = f"batch {name} has no out_values parameter"
            raise ValueError(message)
        yield name, comment, inputs, output, any("settings" in a for a in arguments)


def batch_method(name, comment, inputs, output, has_settings, with_settings):
    parameters = [f"{kind} {field}" for field, kind in inputs] + [f"{output} out_values"]
    if with_settings:
        parameters.append("Settings settings")
    lines = ["    /**", f"     * {esc(comment)}",
             "     * <p>Writes every row; a failed row is NaN or AgnClass.NONE.",
             "     * @throws AgnException on a native error; failedIndex() names the first failed row",
             "     * @throws IllegalArgumentException when array lengths differ"]
    for field, _ in inputs:
        lines.append(f"     * @param {field} the input (see its name for the unit)")
    lines.append("     * @param out_values caller-owned output, with the same length as each input array")
    if with_settings:
        lines.append("     * @param settings settings, or null for the settings of the process")
    lines += ["     */", f"    public static void {name}({', '.join(parameters)}) {{"]
    kinds = "".join("a" if k == "double[]" else "d" if k == "double" else "i"
                    for f, k in inputs if f != "set_key")
    values = ", ".join(f if k in ("double[]", "double") else f + ".code()"
                       for f, k in inputs if f != "set_key")
    key = "set_key" if any(f == "set_key" for f, _ in inputs) else "null"
    settings = "settings" if with_settings else "null"
    if key != "null":
        lines.append('        java.util.Objects.requireNonNull(set_key, "set_key");')
    lines += [f'        Native.batch("{name}", {str(has_settings).lower()}, {settings}, {key},',
              f'                "{kinds}", new Object[] {{{values}}}, out_values);', "    }", ""]
    return lines


def build():
    items = gp.parse(gp.HEADER.read_text(encoding="utf-8"))
    funcs, _ = gp.collect(items)
    L = ["// Generated by tools/gen_java.py from the C header. Do not edit by hand.",
         "package com.ricemath.agn;", "",
         "/** The functions of the library. One static method for each function and each form. */",
         "public final class Agn {",
         "    private Agn() {",
         "    }", ""]
    for spec in funcs:
        n, comment, *_, forms, has_with = spec
        y = gp.yaml_of(n)
        L += method(n, comment, spec, "plain", False, y)
        if has_with:
            L += method(n, comment, spec, "plain", True, y)
        for form in ("u", "propagate", "budget"):
            if form in forms:
                L += method(n, comment, spec, form, False, y)
                if has_with:
                    L += method(n, comment, spec, form, True, y)
    for n, comment, inputs, output, has_settings in batches():
        L += batch_method(n, comment, inputs, output, has_settings, False)
        if has_settings:
            L += batch_method(n, comment, inputs, output, has_settings, True)
    L[-1:] = ["}"]
    return "\n".join(L) + "\n"


README = ROOT / "java" / "README.md"
FUNCTIONS_MD = ROOT / "docs" / "pages" / "functions.md"
HAND = [
    ("profile_velocities", "double[] velocity_km_s, double[] flux", "km/s", "`LineVelocities`"),
    ("gaussian_sum_velocities", "GaussianComponent[] components", "km/s", "`LineVelocities`"),
    ("double_power_law_mag_parameters", "double phi_star_per_dex, double gamma_1, double gamma_2", "per mag",
     "`MagParameters`"),
    ("one_over_va_density", "double[] accessible_volumes_mpc3, double bin_width", "Mpc^-3", "`Uncertain`"),
    ("binned_density", "long count, double[] nodes, double[] accessible_volumes_mpc3", "Mpc^-3", "`Uncertain`"),
]


def words():
    """Name -> (result words, range words) from the tables of docs/pages/functions.md."""
    found = {}
    for line in FUNCTIONS_MD.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("| `") and len(cells) >= 3:
            name = cells[0].strip("`").split("(")[0]
            found.setdefault(name, (cells[1], cells[2]))
    return found


def cell(text):
    return text.replace("|", "/")


def table():
    items = gp.parse(gp.HEADER.read_text(encoding="utf-8"))
    funcs, _ = gp.collect(items)
    said = words()
    rows = ["| Call | Unit of the result | Result | Valid range | Forms |", "|---|---|---|---|---|"]
    for n, comment, set_key, kinds, out, forms, has_with in funcs:
        y = gp.yaml_of(n)
        names = ", ".join(([ "setKey" ] if set_key else []) + [ident(k) for k, _ in kinds])
        res, rng = said.get(n, (comment.rstrip("."), ""))
        unit = y.get("unit") or ("class" if out == "int" else "")
        result = {"d": "double", "int": "`AgnClass`"}[out]
        if n == "irac_agn_selected":
            result = "boolean"
        form = ", ".join(forms) if forms else "-"
        rows.append(f"| `{n}({names})` | {cell(unit or '-')} | {cell(res)} ({result}) | {cell(rng or '-')} | {form} |")
    for n, sig, unit, result in HAND:
        names = ", ".join(p.split(" ")[-1] for p in sig.split(", "))
        res, rng = said.get(n, ("see the Javadoc of `AgnArrays`", ""))
        rows.append(f"| `{n}({names})` | {unit} | {cell(res)} ({result}) | {cell(rng or '-')} | - |")
    return rows


def batch_lines():
    return [f"| `{name}({', '.join(f for f, _ in inputs)}, out_values)` | {output} | "
            f"{'settings' if settings else '-'} |"
            for name, _, inputs, output, settings in batches()]


def readme_text():
    text = README.read_text(encoding="utf-8")
    for tag, lines in (("functions", table()), ("batch", ["| Call | Output array | Forms |", "|---|---|---|", *batch_lines()])):
        start, end = f"<!-- {tag}:start -->", f"<!-- {tag}:end -->"
        a, b = text.index(start) + len(start), text.index(end)
        text = text[:a] + "\n" + "\n".join(lines) + "\n" + text[b:]
    return text


def main():
    text = build()
    if "--check" in sys.argv:
        if README.read_text(encoding="utf-8") != readme_text():
            sys.exit("java/README.md differs from the generator output: run tools/gen_java.py")
    elif README.is_file():
        README.write_text(readme_text(), encoding="utf-8")
    if "--check" in sys.argv:
        if not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUT.relative_to(ROOT)} differs from the generator output: run tools/gen_java.py")
        return
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
