"""Tests of the number forms (f32, integer, ratio) of pyrmathagn. Run: python3 -I -m unittest discover -s python/tests"""

import ast
import ctypes
import re
import sys
import unittest
from fractions import Fraction
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))

import pyrmathagn as _agn
from pyrmathagn import _ffi, functions

agn: Any = _agn

try:
    import numpy

    F32 = numpy.float32
except (
    ImportError
):  # the package never needs numpy; a class with the same type name stands in for it
    F32 = type("float32", (float,), {"__module__": "numpy"})

FORM_COLUMNS = {"f32": "f32", "ratio": "ratio", "i64": "integer"}
# Functions of the list that this binding does not carry in a number form, each with its reason.
NOT_HERE = {
    "profile_velocities": "the argument is a list: the C library has no form for it",
    "gaussian_sum_velocities": "the argument is a list: the C library has no form for it",
    "one_over_va_density": "the argument is a list: the C library has no form for it",
    "binned_density": "the argument is a list: the C library has no form for it",
    "double_power_law_mag_parameters": "the result is a structure: the C library has no form for it",
    "named_set_value": "read through Settings.get; no number form",
    "linear_from_log10": "written in Python; no C symbol",
    "log10_from_linear": "written in Python; no C symbol",
    "fraction": "no real parameter",
}


def read_rows():
    lines = (
        (ROOT / "docs" / "number-forms.tsv").read_text(encoding="utf-8").splitlines()
    )
    head = lines[0].split("\t")
    rows = {}
    for line in lines[1:]:
        cells = line.split("\t") + [""] * len(head)
        rows[cells[1]] = dict(zip(head, cells, strict=False))
    return rows


def funcs():
    for name in functions.PUBLIC:
        f = getattr(functions, "_F_" + name, None)
        if f is not None:
            yield name, f


def stem_of(name, func):
    return name + ("_with" if "settings" in func.forms else "")


def parse_example(text, func):
    """(set_key, values) from the Rust example of the list, or None when it has no plain numbers."""
    parts, depth, cur = [], 0, ""
    for ch in text:
        depth += ch in "([{"
        depth -= ch in ")]}"
        if ch == "," and depth == 0:
            parts.append(cur.strip())
            cur = ""
        else:
            cur += ch
    parts.append(cur.strip())
    if parts and parts[0].startswith("&Settings"):
        parts = parts[1:]
    key = None
    if func.set_key:
        ids = re.findall(r"[A-Z][A-Z0-9_]{5,}", parts[0]) if parts else []
        if not ids:
            return None
        key, parts = ids[-1].lower(), parts[1:]
    values = []
    for kind, part in zip(func.kinds, parts, strict=False):
        if kind == "d":
            try:
                values.append(float(eval_number(part)))
            except (ValueError, SyntaxError):
                return None
        else:
            values.append(0)
    if len(values) != len(func.kinds) or len(parts) != len(func.kinds):
        return None
    return key, values


def eval_number(text):
    tree = ast.parse(text.replace("_", ""), mode="eval").body

    def go(node):
        if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)):
            return node.value
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -go(node.operand)
        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
            return go(node.left) / go(node.right)
        raise ValueError(text)

    return go(tree)


def call(func, key, values, settings=None):
    return func.call(tuple(values), key, settings, None, False)


def near(a, b, rel):
    return abs(float(a) - float(b)) <= rel * max(abs(float(b)), 1e-300)


class Coverage(unittest.TestCase):
    def test_each_form_of_the_list_is_here_or_named(self):
        rows = read_rows()
        seen = set()
        missing = []
        for name, func in funcs():
            stem = stem_of(name, func)
            seen.add(stem)
            for form, column in FORM_COLUMNS.items():
                cell = rows.get(stem, {}).get(column, "-")
                if cell not in ("-", "") and form not in func.forms:
                    missing.append(f"{stem}: {form}")
        for stem, row in rows.items():
            base = stem.removesuffix("_with")
            if (
                stem in seen
                or base in NOT_HERE
                or stem in NOT_HERE
                or stem.endswith("_batch")
            ):
                continue
            if any(
                row[c] not in ("-", "") for c in FORM_COLUMNS.values()
            ) and base not in {n for n, _ in funcs()}:
                missing.append(f"{stem}: not in this package and not named in NOT_HERE")
        self.assertEqual(missing, [])

    def test_a_form_is_only_here_when_the_list_has_it(self):
        rows = read_rows()
        for name, func in funcs():
            for form, column in FORM_COLUMNS.items():
                if form in func.forms:
                    self.assertNotIn(
                        rows[stem_of(name, func)][column], ("-", ""), f"{name} {form}"
                    )

    def test_the_form_names_are_not_public_names(self):
        for name in set(agn.__all__) | set(functions.PUBLIC):
            for ending in ("_f32", "_ratio", "_i64"):
                if name.endswith(ending):
                    self.assertNotIn(name.removesuffix(ending), functions.PUBLIC, name)


class Forms(unittest.TestCase):
    def check_same(self, func, name, got, plain, tol):
        """A form result equals the plain result (an exact result by its float)."""
        if "exact" in func.forms:
            self.assertIsInstance(got, Fraction)
            self.assertEqual(float(got), plain)
        elif func.out == "d":
            self.assertTrue(
                near(got, plain, tol) or abs(plain) < 1e-30, (name, got, plain)
            )
        else:
            self.assertEqual(got, plain)

    def check_f32(self, func, name, key, values, ds):
        """The f32 form against the plain call of the same f32 values; 1 when it ran."""
        small = [F32(v) if i in ds else v for i, v in enumerate(values)]
        try:
            got = call(func, key, small)
        except agn.AgnError:
            return 0
        ref = call(func, key, [float(v) for v in small])
        if func.out == "d":
            self.assertTrue(
                near(got, ref, 1e-4) or abs(float(ref)) < 1e-30, (name, got, ref)
            )
        else:
            self.assertEqual(got, ref)
        return 1

    def check_ratio(self, func, name, key, values, ds, plain):
        """The ratio form of the example; 1 when it ran."""
        if any(
            Fraction(values[i]).denominator >= 2**62 or abs(values[i]) >= 2**62
            for i in ds
        ):
            return 0
        q = [Fraction(v) if i in ds else v for i, v in enumerate(values)]
        self.check_same(func, name, call(func, key, q), plain, 1e-9)
        return 1

    def check_i64(self, func, name, key, values, ds, plain):
        """The integer form of the example; 1 when it ran."""
        if not all(values[i] == int(values[i]) and abs(values[i]) < 2**53 for i in ds):
            return 0
        n = [int(v) if i in ds else v for i, v in enumerate(values)]
        self.check_same(func, name, call(func, key, n), plain, 1e-9)
        return 1

    def test_each_form_of_each_function_with_its_example(self):
        rows = read_rows()
        done = {"f32": 0, "ratio": 0, "i64": 0}
        for name, func in funcs():
            parsed = parse_example(rows[stem_of(name, func)]["example"], func)
            if parsed is None:
                continue
            key, values = parsed
            try:
                plain = call(func, key, values)
            except agn.AgnError:
                continue
            if func.out != "d" and not isinstance(plain, (bool, int)):
                continue
            ds = [i for i, k in enumerate(func.kinds) if k == "d"]
            with self.subTest(name=name, form="f32"):
                done["f32"] += (
                    self.check_f32(func, name, key, values, ds)
                    if "f32" in func.forms
                    else 0
                )
            with self.subTest(name=name, form="ratio"):
                done["ratio"] += (
                    self.check_ratio(func, name, key, values, ds, plain)
                    if "ratio" in func.forms
                    else 0
                )
            with self.subTest(name=name, form="i64"):
                done["i64"] += (
                    self.check_i64(func, name, key, values, ds, plain)
                    if "i64" in func.forms
                    else 0
                )
        self.assertGreater(done["f32"], 10)
        self.assertGreater(done["ratio"], 10)
        self.assertGreater(done["i64"], 3)

    def test_all_float_is_the_plain_form_with_the_same_bits(self):
        self.assertEqual(
            agn.eddington_ratio(1.0e12, 1.0e7),
            agn.eddington_ratio(1.0e12, 1.0e7, settings=None),
        )
        self.assertIs(type(agn.eddington_ratio(1.0e12, 1.0e7)), float)

    def test_a_float_beside_an_int_is_the_plain_form(self):
        self.assertEqual(
            agn.eddington_ratio(10**12, 1.0e7), agn.eddington_ratio(1.0e12, 1.0e7)
        )
        self.assertEqual(
            agn.eddington_ratio(Fraction(1, 2), 2.0), agn.eddington_ratio(0.5, 2.0)
        )

    def test_f32_gives_a_float32_only_when_numpy_is_loaded(self):
        got = agn.eddington_ratio(F32(1.0e12), F32(1.0e7))
        self.assertTrue(near(got, agn.eddington_ratio(1.0e12, 1.0e7), 1e-5))
        if "numpy" in sys.modules and hasattr(sys.modules["numpy"], "float32"):
            self.assertIsInstance(got, sys.modules["numpy"].float32)

    def test_a_bool_is_refused(self):
        with self.assertRaises(TypeError):
            agn.eddington_ratio(True, 1.0)
        with self.assertRaises(TypeError):
            agn.eddington_ratio(1, False)

    def test_2_pow_53_plus_1_is_an_error_and_2_pow_53_is_exact(self):
        big = 2**53 + 1
        with self.assertRaises(agn.AgnError):
            agn.eddington_ratio(big, 10**8)  # the integer form
        with self.assertRaises(agn.AgnError):
            agn.eddington_ratio(big, 1.0e8)  # beside a float: the integer is checked
        with self.assertRaises(agn.AgnError):
            agn.eddington_ratio(Fraction(big), 10**8)  # the ratio form
        self.assertEqual(
            agn.eddington_ratio(2**53, 10**8), agn.eddington_ratio(float(2**53), 1.0e8)
        )

    def test_an_integer_outside_64_bits_is_an_error(self):
        with self.assertRaises(agn.AgnError):
            agn.eddington_ratio(2**70, 10**8)
        with self.assertRaises(agn.AgnError):
            agn.eddington_ratio(Fraction(1, 2**70), 10**8)

    def test_a_denominator_of_0_is_an_error(self):
        with self.assertRaises(ZeroDivisionError):
            Fraction(1, 0)
        fn = _ffi.lib.rm_agn_eddington_ratio_ratio
        fn.restype = ctypes.c_int32
        fn.argtypes = [
            _ffi.Ratio,
            _ffi.Ratio,
            ctypes.POINTER(ctypes.c_double),
            ctypes.POINTER(_ffi.Detail),
        ]
        out, detail = ctypes.c_double(), _ffi.Detail()
        status = fn(
            _ffi.Ratio(1, 0), _ffi.Ratio(1, 1), ctypes.byref(out), ctypes.byref(detail)
        )
        self.assertNotEqual(status, 0)

    def test_a_result_above_the_range_of_f32_is_an_error(self):
        self.assertGreater(agn.eddington_luminosity_erg_s(1.0e8), 3.4e38)
        with self.assertRaises(agn.AgnError):
            agn.eddington_luminosity_erg_s(F32(1.0e8))


if __name__ == "__main__":
    unittest.main()
