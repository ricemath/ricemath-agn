"""Writes wasm/js/calls.js and wasm/js/index.d.ts from capi/include/ricemath_agn.h.

Usage: python3 -I tools/gen_wasm_js.py [--check]
With --check nothing is written; the exit code is 1 when a committed file differs.

The names of the JavaScript functions come from the names of the C calls, so they follow the Rust
functions: `rm_agn_<name>` gives `<name>` in camelCase. The forms `_with`, `_u` and `_budget` of one name
are one JavaScript function (`_budget` is `<name>Budget`). `_propagate` and `_batch` calls are not in
this version of the package.
"""
import json
import os
import re
import sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FORMS = os.path.join(ROOT, "docs", "number-forms.tsv")
HEADER = os.path.join(ROOT, "capi", "include", "ricemath_agn.h")
OUT_JS = os.path.join(ROOT, "wasm", "js", "calls.js")
OUT_DTS = os.path.join(ROOT, "wasm", "js", "index.d.ts")

OUT_KINDS = {"float*": "f", "rm_ratio*": "r", "double*": "d", "int32_t*": "i", "rm_agn_uncertain*": "u", "rm_agn_budget*": "b",
             "rm_agn_line_velocities*": "v", "rm_agn_mag_parameters*": "p"}
ENUMS = ("GAS_LINE", "LINE", "WIDTH", "BAND", "CLASS", "DOUBLET", "WARNING")


def camel(name):
    parts = name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


SKIPPED = ("detail", "out_failed_index")
SIMPLE = {"const void*": "s", "float": "f", "rm_ratio": "r", "double": "d", "int32_t": "i", "int64_t": "q", "uint64_t": "q",
          "rm_agn_measured": "m"}
WITH_LENGTH = {"const char*": "t", "const double*": "a", "const rm_agn_gaussian_component*": "g"}


def classify(ctype, name, batch):
    """Returns (action, kind, skip_next): action is skip, out, reject or param."""
    if name in SKIPPED or (batch and name == "n"):
        return "skip", None, False
    if name == "out_value":
        return "out", OUT_KINDS[ctype], False
    if batch and name == "out_values":
        return "out", "D" if ctype == "double*" else "I", False
    if batch and ctype == "const double*":
        return "param", "A", False
    if name.startswith("out_") or (ctype == "const double*" and name in ("values", "std_devs", "correlation")):
        return "reject", None, False
    if ctype in WITH_LENGTH:
        return "param", WITH_LENGTH[ctype], ctype != "const void*"
    if ctype in SIMPLE:
        return "param", SIMPLE[ctype], False
    raise SystemExit(f"gen_wasm_js: unknown argument type {ctype} {name}")


def parse_params(text, batch=False):
    """Returns (params, out_kind). A param is [name, kind]; kinds: s d i q m t a g."""
    raw = [p.strip() for p in text.split(",")]
    params, out, i = [], None, 0
    while i < len(raw):
        m = re.match(r"(.+?)\s*(\w+)$", raw[i])
        if m is None:
            raise SystemExit(f"gen_wasm_js: cannot read argument {raw[i]}")
        ctype, name = m.group(1).replace(" *", "*").strip(), m.group(2)
        action, kind, skip_next = classify(ctype, name, batch)
        if action == "reject":
            return None, None
        if action == "out":
            out = kind
        elif action == "param":
            params.append([name, kind])
        i += 2 if skip_next else 1
    return params, out


def split_form(name):
    form = "plain"
    for suffix, f in (("_with", "with"), ("_u", "u"), ("_budget", "budget"), ("_batch", "batch")):
        if name.endswith(suffix):
            name, form = name[: -len(suffix)], f
    return name, form


def number_forms():
    """Returns the set of (function, form) that docs/number-forms.tsv allows: f32 and ratio."""
    rows = [line.split("\t") for line in Path(FORMS).read_text(encoding="utf-8").splitlines()]
    head = rows[0]
    col = {name: head.index(name) for name in ("function", "f32", "ratio")}
    return {(r[col["function"]], f) for r in rows[1:] for f in ("f32", "ratio") if r[col[f]] != "-"}


def add_number_form(calls, name, args, number_form, wanted):
    base, form = split_form(name[: -len(number_form) - 1])
    if form not in ("plain", "with") or (base, number_form) not in wanted:
        return
    params, out = parse_params(args)
    if params is not None:
        calls.setdefault(base, {})[number_form + ("_with" if form == "with" else "")] = {
            "p": params, "o": out}


def rename_inputs(calls):
    """A `_u` form can name its inputs in other words than the plain form: the plain names win."""
    for forms in calls.values():
        base = forms.get("plain") or forms.get("with")
        if not base:
            continue
        keep = [p for p in base["p"] if p[1] != "s"]
        for form in ("u", "budget"):
            own = [p for p in forms[form]["p"] if p[1] != "s"] if form in forms else keep
            if len(own) == len(keep) and [p[0] for p in own] != [p[0] for p in keep]:
                renamed = iter(keep)
                forms[form]["p"] = [p if p[1] == "s" else [next(renamed)[0], p[1]]
                                    for p in forms[form]["p"]]


def parse_header(text):
    calls = {}
    wanted = number_forms()
    names = set(re.findall(r"int32_t rm_agn_(\w+)\(", text))
    for m in re.finditer(r"int32_t rm_agn_(\w+)\((.*?)\);", text):
        name, args = m.groups()
        number_form = next((s[1:] for s in ("_f32", "_ratio", "_i64")
                            if name.endswith(s) and name[:-len(s)] in names), None)
        if number_form == "i64":
            continue  # an integer goes in through the ratio form, as a bigint
        if number_form:
            add_number_form(calls, name, args, number_form, wanted)
            continue
        if name.startswith(("settings_", "wasm_")) or name.endswith("_propagate"):
            continue
        name, form = split_form(name)
        params, out = parse_params(args, form == "batch")
        if params is not None:
            calls.setdefault(name, {})[form] = {"p": params, "o": out}
    rename_inputs(calls)
    return calls


def enums(text):
    groups = {}
    for m in re.finditer(r"#define RM_AGN_(\w+) (-?\d+)", text):
        for g in ENUMS:
            if m.group(1).startswith(g + "_"):
                key = camel(m.group(1)[len(g) + 1:].lower())
                groups.setdefault(camel(g.lower()), {})[key] = int(m.group(2))
                break
    return {(k[:1].upper() + k[1:]): v for k, v in groups.items()}


def public_names(calls):
    out = []
    for name, forms in sorted(calls.items()):
        if "plain" in forms or "with" in forms or "u" in forms:
            out.append((name, camel(name), ""))
        if "budget" in forms:
            out.append((name, camel(name) + "Budget", "budget"))
        for form, ending in (("f32", "F32"), ("ratio", "Ratio")):
            if form in forms or form + "_with" in forms:
                out.append((name, camel(name) + ending, form))
        if "batch" in forms:
            out.append((name, camel(name) + "Batch", "batch"))
    return out


def gen_js(calls, enum_groups):
    lines = ["// Generated by tools/gen_wasm_js.py from capi/include/ricemath_agn.h. Do not edit by hand.",
             'import { call } from "./runtime.js";', "",
             "/** The calls of the C interface: forms by name; each form has its arguments and result kind. */",
             "export const CALLS = " + json.dumps(calls, sort_keys=True, separators=(",", ":")) + ";", ""]
    for name, js, budget in public_names(calls):
        lines.append(f'export const {js} = (...args) => call("{name}", {json.dumps(budget)}, args);')
    lines.append("")
    for group, values in sorted(enum_groups.items()):
        lines.append(f"export const {group} = Object.freeze({json.dumps(values, sort_keys=True)});")
    return "\n".join(lines) + "\n"


TYPES = {"A": "ArrayLike<number>", "d": "number", "i": "number", "q": "number | bigint", "t": "string", "a": "ArrayLike<number>",
         "g": "GaussianComponent[]", "m": "number", "f": "number", "r": "bigint | Ratio"}
RESULT = {"f": "number", "r": "Ratio", "D": "Float64Array", "I": "Int32Array", "d": "number", "i": "number", "u": "Uncertain", "b": "BudgetResult", "v": "LineVelocities",
          "p": "MagParameters"}

HEAD = """// Generated by tools/gen_wasm_js.py from capi/include/ricemath_agn.h. Do not edit by hand.

/** An exact ratio of two integers; `den` is not 0. */
export interface Ratio { num: bigint; den: bigint }
/** A number with a standard deviation. */
export interface Measured { value: number; stdDev: number }
/** The warning of a result. */
export interface Warning { kind: "nearLimit" | "outsideCalibration"; input: string | null }
/** An uncertain result. `warning` is null when there is none. */
export interface Uncertain { value: number; stdDev: number; warning: Warning | null }
/** The three sources of uncertainty of an estimate, and their total. */
export interface BudgetResult {
  value: number; fromInputs: number; fromSettings: number; scatter: number; total: number;
  warning: Warning | null;
}
/** The velocities of a line profile, in km/s. */
export interface LineVelocities {
  v05KmS: number; v10KmS: number; v50KmS: number; v90KmS: number; v95KmS: number;
  w80KmS: number; w90KmS: number; offsetKmS: number; asymmetry: number;
}
/** The parameters of the magnitude form. */
export interface MagParameters { phiStarPerMag: number; alpha: number; beta: number }
/** A Gaussian component of a line. */
export interface GaussianComponent { flux: number; velocity_km_s: number; sigma_km_s: number }
/** An argument that has a standard deviation. */
export interface MeasuredArg { value: number; stdDev?: number }

/** The module as bytes or a compiled module. */
export type WasmSource = BufferSource | WebAssembly.Module;
/**
 * Starts the package with the WebAssembly file `ricemath_agn.wasm`. Call it once. With no argument it
 * loads the file that is next to the package (Node: node:fs/promises; browser: fetch).
 */
export function init(source?: WasmSource): Promise<void>;
/** Gives the number of blocks of memory that are not given back (0 after each call). */
export function memoryBlocks(): number;

/** The error of a call: `kind` is the name of the status, `argument` the input and `reason` the text. */
export class AgnError extends Error {
  readonly kind: string;
  readonly status: number;
  readonly argument: string | null;
  readonly reason: string | null;
  /** The line of a config error (0 when there is none). */
  readonly line: number;
  /** The index of the first wrong element of a batch call. */
  readonly index?: number;
}

/** A set of settings. Call `free()` when it is no longer used (a finished object is freed at last). */
export class Settings {
  /** The default settings. */
  constructor();
  /** The settings after the config text in YAML. */
  static fromYaml(text: string): Settings;
  /** The settings after config text of environment lines (`NAME=value`). The package reads no environment. */
  static fromEnvText(text: string): Settings;
  get(key: string): Measured;
  set(key: string, value: number, stdDev?: number): this;
  /** Chooses the named calibration set for a key. */
  setNamed(key: string, setKey: string): this;
  /** The settings as YAML text. */
  yaml(): string;
  /** A 64-bit number that names these settings. */
  fingerprint(): bigint;
  free(): void;
}
"""


def dts_function(name, js, budget, forms):
    base = forms.get("plain") or forms.get("with")
    u = forms.get("budget") if budget == "budget" else forms.get("u")
    shown = ("plain", "with", "u", "budget")
    if budget == "batch":
        base, u, shown = forms["batch"], None, ("batch",)
    elif budget == "budget":
        base = None
    elif budget in ("f32", "ratio"):
        base, u, shown = forms.get(budget) or forms[budget + "_with"], None, (budget, budget + "_with")
    names = []
    for form in shown:
        for pname, kind in forms.get(form, {"p": []})["p"]:
            if kind != "s" and pname not in [n for n, _ in names]:
                names.append((pname, kind))
    out = []

    def sig(measured, result):
        mnames = {n for n, k in (u or {"p": []})["p"] if k == "m"}
        fields = [(n, TYPES[k] + (" | MeasuredArg" if measured and n in mnames else "")) for n, k in names]
        obj = "{ " + "; ".join(f"{n}: {t}" for n, t in fields) + "; settings?: Settings }"
        pos = ", ".join(f"{n}: {t}" for n, t in fields)
        pos = (pos + ", " if pos else "") + "settings?: Settings"
        return [f"export function {js}(args: {obj}): {result};",
                f"export function {js}({pos}): {result};"]

    if base:
        out += sig(False, RESULT[base["o"]])
    if u:
        out += sig(True, RESULT[u["o"]])
    return out


def gen_dts(calls, enum_groups):
    lines = [HEAD]
    for name, js, budget in public_names(calls):
        lines += dts_function(name, js, budget, calls[name])
    lines.append("")
    for group, values in sorted(enum_groups.items()):
        body = "; ".join(f"readonly {k}: {v}" for k, v in sorted(values.items()))
        lines.append(f"export const {group}: {{ {body} }};")
    return "\n".join(lines) + "\n"


def differs(path, content):
    p = Path(path)
    return not p.exists() or p.read_text(encoding="utf-8") != content


def main():
    text = Path(HEADER).read_text(encoding="utf-8")
    calls = parse_header(text)
    groups = enums(text)
    files = {OUT_JS: gen_js(calls, groups), OUT_DTS: gen_dts(calls, groups)}
    bad = False
    for path, content in files.items():
        if "--check" in sys.argv:
            if differs(path, content):
                print(f"gen_wasm_js: {os.path.relpath(path, ROOT)} differs from the generator output")
                bad = True
        else:
            Path(path).parent.mkdir(parents=True, exist_ok=True)
            Path(path).write_text(content, encoding="utf-8")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
