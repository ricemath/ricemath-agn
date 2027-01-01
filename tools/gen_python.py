"""Writes python/pyrmathagn/functions.py from capi/include/ricemath_agn.h, spec/functions/*.yaml and
spec/calibrations/shipped.tsv. `--check` fails when the file on disk differs. Run: python3 -I tools/gen_python.py"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_agn.h"
OUT = ROOT / "python" / "pyrmathagn" / "functions.py"
ENUM_OF = {"line": "Line", "width_kind": "WidthKind", "band": "Band", "doublet": "Doublet"}
SUFFIXES = ("_with", "_u", "_propagate", "_budget", "_batch")
SKIP_PREFIX = ("rm_agn_settings_",)


def parse(text):
    found = []
    for m in re.finditer(r"/\*(.*?)\*/\s*int32_t (rm_agn_\w+)\((.*?)\);", text, re.DOTALL):
        comment = " ".join(re.sub(r"^\s*\*? ?", "", l) for l in m.group(1).strip().splitlines()).strip()
        found.append((m.group(2)[7:], comment, [p.strip() for p in m.group(3).split(",")]))
    return found


OUT_KINDS = {"double": "d", "int32_t": "int", "rm_agn_uncertain": "u", "rm_agn_budget": "b"}


def _kind_of(t, star, name):
    """The kind tag of one input parameter, or None when it is not simple."""
    if star:
        return None
    if t == "double":
        return "d"
    if t == "rm_agn_measured":
        return "m"
    if t == "int32_t" and name in ENUM_OF:
        return ENUM_OF[name]
    return None


def classify(params):
    """Returns (settings, set_key, kinds, out) or None when a parameter is not simple."""
    settings, set_key, kinds, out = False, None, [], None
    skip = False
    for p in params:
        if skip:
            skip = False
            continue
        m = re.match(r"(const )?([\w ]+?)(\*?)\s*(\w+)$", p)
        assert m, p
        t, star, name = m.group(2).strip(), m.group(3), m.group(4)
        if name == "settings":
            settings = True
        elif name in ("set_key", "curve_key"):
            set_key, skip = name, True
        elif name == "out_value":
            out = OUT_KINDS.get(t)
        elif name != "detail":
            kind = _kind_of(t, star, name)
            if kind is None:
                return None
            kinds.append((name, kind))
    return settings, set_key, kinds, out


def yaml_of(name):
    path = ROOT / "spec" / "functions" / (name + ".yaml")
    data = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            if ":" in line and not line.startswith(" "):
                k, v = line.split(":", 1)
                data[k.strip()] = v.strip()
    return data


def calibrations():
    rows = {}
    lines = (ROOT / "spec" / "calibrations" / "shipped.tsv").read_text(encoding="utf-8").splitlines()[1:]
    for line in lines:
        f = line.split("\t")
        cite = f"{f[5]}, {f[6]}"
        got = rows.setdefault(f[0], [])
        if cite not in got:
            got.append(cite)
    return {k: "; ".join(v) for k, v in sorted(rows.items())}


def example_args(kinds):
    out = []
    for name, kind in kinds:
        if kind in ENUM_OF.values():
            out.append(f"{name}=pyrmathagn.{kind}(0)")
        else:
            out.append(f"{name}=1.0")
    return ", ".join(out)


def number_form(name, names):
    """Whether this is a deferred number form of an existing plain function."""
    return any(name.endswith(s) and name[:-len(s)] in names for s in ("_f32", "_ratio", "_i64"))


NUMBER_FORMS = (("f32", "_f32", 3), ("ratio", "_ratio", 5), ("i64", "_i64", 6))


def number_rows():
    """The rows of docs/number-forms.tsv: function -> {form: the cell}. A `-` cell means no such form."""
    path = ROOT / "docs" / "number-forms.tsv"
    lines = path.read_text(encoding="utf-8").splitlines()
    head = lines[0].split("\t")
    col = {"f32": head.index("f32"), "ratio": head.index("ratio"), "i64": head.index("integer")}
    rows = {}
    for line in lines[1:]:
        f = line.split("\t")
        rows[f[1]] = {k: f[i] if i < len(f) else "-" for k, i in col.items()}
    return rows


def number_forms_of(n, has_with, names, rows):
    """The number forms that the C header has for this function and the list allows."""
    stem = n + ("_with" if has_with else "")
    row = rows.get(stem, {})
    return [k for k, suffix, _ in NUMBER_FORMS
            if stem + suffix in names and row.get(k, "-") not in ("-", "")] + (
        ["exact"] if row.get("ratio") == "exact" else [])


def collect(items):
    """Splits the header into (generated functions, hand-written names)."""
    names = {n for n, _, _ in items}
    byname = {n: (c, p) for n, c, p in items}
    bases = [n for n, _, _ in items if n.startswith("settings_") is False and not any(
        n.endswith(s) and n[: -len(s)] in names for s in SUFFIXES)]
    funcs, specials = [], []
    rows = number_rows()
    for n in bases:
        comment, params = byname[n]
        info = classify(params)
        if info is None or info[3] not in ("d", "int"):
            specials.append(n)
            continue
        _settings_plain, set_key, kinds, out = info
        has_with = n + "_with" in names
        forms = ["settings"] if has_with else []
        forms += [tag for s, tag in (("_u", "u"), ("_propagate", "propagate"), ("_budget", "budget"))
                  if n + s in names]
        forms += number_forms_of(n, has_with, names, rows)
        funcs.append((n, comment, set_key, kinds, out, forms, has_with))
    return funcs, specials


def head_lines():
    L = ['"""Generated by tools/gen_python.py from the C header. Do not edit by hand."""',
         "from collections.abc import Mapping, Sequence",
         "from typing import Final",
         "",
         "from ._runtime import Band, Budget, Class, Doublet, Func, Line, Uncertain, WidthKind",
         "from .settings import Settings, SettingValue",
         "",
         "Number = float | int | tuple[float, float] | Uncertain",
         "Matrix = Sequence[Sequence[float]] | None",
         "", "CALIBRATIONS: Final[dict[str, str]] = {"]
    for k, v in calibrations().items():
        L.append(f"    {k!r}: {v!r},")
    L += ["}", "", "", "def calibrations() -> dict[str, str]:",
          '    """The keys of the calibration sets that the library ships, each with its citation."""',
          "    return CALIBRATIONS.copy()", "", ""]
    return L


def signature(set_key, kinds, has_with, forms):
    """Returns (sig, call_args, full) for one function."""
    sig = ["set_key: str"] if set_key else []
    call_args = []
    for name, kind in kinds:
        sig.append(f"{name}: Number" if kind in ("d", "m") else f"{name}: {kind}")
        call_args.append(name)
    kw = []
    if has_with:
        kw.append("settings: Settings | Mapping[str, SettingValue] | None = None")
    if "u" in forms or "propagate" in forms:
        kw.append("correlation: Matrix = None")
    if "budget" in forms:
        kw.append("budget: bool = False")
    return sig, call_args, ", ".join(sig + (["*"] + kw if kw else []))


def docstring(n, comment, set_key, kinds, forms):
    y = yaml_of(n)
    doc = [comment]
    if y.get("unit"):
        doc.append(f"Units: arguments as named; result unit {y['unit']}.")
    if y.get("equation"):
        doc.append(f"Formula: {y['equation']}.")
    doc.append(f"Source: record {y.get('record', 'see spec/functions/' + n + '.yaml')}; "
               f"the Rust function ricemath_agn::{y.get('module', '')}::{n}.")
    if "u" in forms:
        doc.append("An argument that is (value, std_dev) or has .std_dev gives an Uncertain result "
                   "(value, std_dev, warning). `correlation=` takes the matrix of the inputs.")
    if "budget" in forms:
        doc.append("`budget=True` gives a Budget: value, from_inputs, from_settings, scatter, total.")
    ex = (set_key and "set_key=KEY, " or "") + example_args(kinds)
    doc.append(f"Example: pyrmathagn.{n}({ex})")
    return '    """' + "\n\n    ".join(d.replace('"""', "'''") for d in doc if d) + '"""'


def budget_lines(n, set_key, sig, call_args, has_with):
    bsig = ", ".join(sig + ["*", "settings: Settings | Mapping[str, SettingValue] | None = None"] if has_with else sig)
    first = "(" + "".join(a + ", " for a in call_args) + ")"
    return [f"def {n}_budget({bsig}) -> Budget:",
            f'    """The three parts of the uncertainty of `{n}` and their total."""',
            "    return _F_{n}.call({first}, {sk}, {st}, None, True)".format(
                n=n, first=first, sk="set_key" if set_key else "None", st="settings" if has_with else "None"),
            "", ""]


def function_lines(spec):
    n, comment, set_key, kinds, out, forms, has_with = spec
    sig, call_args, full = signature(set_key, kinds, has_with, forms)
    ret = {"d": "float | Uncertain", "int": "Class"}[out]
    if n == "irac_agn_selected":
        ret = "bool"
    fkinds = tuple("d" if k in ("d", "m") else k for _, k in kinds)
    fout = "d" if out == "d" else ("bool" if n == "irac_agn_selected" else "enum:Class")
    corr = "correlation" if ("u" in forms or "propagate" in forms) else "None"
    L = [f"def {n}({full}) -> {ret}:", docstring(n, comment, set_key, kinds, forms),
         "    return _F_{n}.call(({args}), {sk}, {st}, {corr}, {bd})".format(
             n=n, args="".join(a + ", " for a in call_args), sk="set_key" if set_key else "None",
             st="settings" if has_with else "None", corr=corr, bd="budget" if "budget" in forms else "False"),
         "", f"_F_{n} = Func({n!r}, {fkinds!r}, {bool(set_key)!r}, {tuple(forms)!r}, {fout!r})", "", ""]
    names = [n]
    if "budget" in forms:
        L += budget_lines(n, set_key, sig, call_args, has_with)
        names.append(n + "_budget")
    return L, names


def build():
    items = parse(HEADER.read_text(encoding="utf-8"))
    funcs, specials = collect(items)
    # The forms of this language come with its own task. Keep collect() complete
    # so other binding generators can record their own omitted C forms.
    names = {n for n, _, _ in items}
    specials = [n for n in specials if not number_form(n, names)]
    L = head_lines()
    names_out = ["calibrations"]
    for spec in funcs:
        lines, names = function_lines(spec)
        L += lines
        names_out += names
    L.append("PUBLIC: Final[tuple[str, ...]] = " + repr(tuple(sorted(names_out))))
    L.append("SPECIAL: Final[tuple[str, ...]] = " + repr(tuple(sorted(specials))))
    return "\n".join(L).rstrip() + "\n"


def main():
    text = build()
    if "--check" in sys.argv:
        if not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUT.relative_to(ROOT)} differs from the generator output: run tools/gen_python.py")
        return
    OUT.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
