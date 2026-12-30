"""Tests of the functions of pyrmathagn (stdlib unittest). Run: python3 -I -m unittest discover -s python/tests"""
import ctypes
import glob
import re
import sys
import unittest
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))

import pyrmathagn as agn
from pyrmathagn import _ffi, functions

DERIVED = ("_with", "_u", "_propagate", "_budget", "_batch")
LEFT_OUT = {
    "batch_kernel": "internal kernel of the batch calls, not a formula",
    "force_scalar_kernel": "internal switch of the SIMD kernels",
    "named_set_value": "read through Settings.get; no C symbol",
    "linear_from_log10": "no C symbol; 10 ** x in Python",
    "log10_from_linear": "no C symbol; math.log10 in Python",
}
LEFT_OUT.update({n: "array or struct argument: written by hand in pyrmathagn.arrays" for n in functions.SPECIAL})


def rust_public():
    names = set()
    for path in glob.glob(str(ROOT / "src" / "*.rs")):
        names.update(re.findall(r"^pub fn (\w+)", Path(path).read_text(encoding="utf-8"), re.MULTILINE))
    return {n for n in names if not any(n.endswith(s) and n[: -len(s)] in names for s in DERIVED)}


def column(header, *names):
    for n in names:
        if n in header:
            return header.index(n)
    return None


def direct(func, set_key, args):
    """The call of the C symbol without the wrapper: the bits that the C library gives."""
    fn = getattr(_ffi.lib, "rm_agn_" + func.name + ("_with" if "settings" in func.forms else ""))
    fn.restype = ctypes.c_int32
    head = []
    types = []
    if "settings" in func.forms:
        types.append(ctypes.c_void_p)
        head.append(agn.settings._block)
    if func.set_key:
        data = set_key.encode()
        types += [ctypes.c_char_p, ctypes.c_size_t]
        head += [data, len(data)]
    types += [ctypes.c_double if k == "d" else ctypes.c_int32 for k in func.kinds]
    out = ctypes.c_double() if func.out == "d" else ctypes.c_int32()
    fn.argtypes = types + [ctypes.POINTER(type(out)), ctypes.POINTER(_ffi.Detail)]
    detail = _ffi.Detail()
    status = fn(*head, *[a if k == "d" else int(a) for k, a in zip(func.kinds, args)], ctypes.byref(out),
                ctypes.byref(detail))
    return status, out.value


class Names(unittest.TestCase):
    def test_rust_functions_present_or_left_out(self):
        public = set(functions.PUBLIC)
        for name in sorted(rust_public()):
            self.assertTrue(name in public or name in LEFT_OUT, f"{name}: neither wrapped nor left out")
        for name, reason in LEFT_OUT.items():
            self.assertTrue(reason)
            self.assertNotIn(name, public)
        for name in functions.SPECIAL:
            self.assertTrue(callable(getattr(agn, name)), name)

    def test_calibrations_have_citation(self):
        cals = agn.calibrations()
        self.assertIn("vp06_hbeta_fwhm_l5100", cals)
        self.assertTrue(all(cals.values()))

    def test_keyword_names_equal_rust_arguments(self):
        text = (ROOT / "src" / "eddington.rs").read_text(encoding="utf-8")
        m = re.search(r"pub fn eddington_ratio\((\w+): f64, (\w+): f64", text)
        assert m is not None
        kwargs: Any = {m.group(1): 1e45, m.group(2): 1e8}
        self.assertEqual(agn.eddington_ratio(**kwargs), agn.eddington_ratio(1e45, 1e8))


class Replay(unittest.TestCase):
    def test_reference_files_give_the_bits_of_the_c_calls(self):
        replayed = 0
        for path in sorted(glob.glob(str(ROOT / "tests" / "data" / "*.tsv"))):
            lines = Path(path).read_text(encoding="utf-8").splitlines()
            header = lines[0].split("\t")
            fcol = column(header, "function")
            acol = column(header, "inputs", "args", "arguments")
            scol = column(header, "set")
            if fcol is None or acol is None:
                continue
            for line in lines[1:]:
                f = line.split("\t")
                func = getattr(functions, "_F_" + f[fcol], None)
                if func is None:
                    continue
                try:
                    args = [float(x) for x in f[acol].split(";")]
                except ValueError:
                    continue
                if len(args) != len(func.kinds) or any(k != "d" for k in func.kinds):
                    continue
                key = f[scol] if scol is not None and func.set_key else None
                if func.set_key and key in (None, "-"):
                    continue
                status, bits = direct(func, key, args)
                call = getattr(functions, f[fcol])
                if status != 0:
                    with self.assertRaises(agn.AgnError):
                        call(*([key] if key else []), *args)
                    continue
                got = call(*([key] if key else []), *args)
                self.assertEqual(ctypes.c_double(got).value.hex(), ctypes.c_double(bits).value.hex(), line)
                replayed += 1
        self.assertGreater(replayed, 100)


class Forms(unittest.TestCase):
    def test_exact_input_gives_plain_value(self):
        plain: Any = agn.eddington_ratio(1e45, 1e8)
        self.assertIsInstance(plain, float)
        exact: Any = agn.eddington_ratio((1e45, 0.0), (1e8, 0.0))
        self.assertEqual(exact.value, plain)
        self.assertLess(exact.std_dev, 1e-8 * plain)  # only the settings add a spread
        self.assertIsNone(exact.warning)

    def test_uncertain_and_correlation(self):
        r: Any = agn.eddington_ratio(1e45, (1e8, 1e7), correlation=[[1, 0], [0, 1]])
        self.assertAlmostEqual(r.std_dev / r.value, 0.1)
        full: Any = agn.eddington_ratio((1e45, 1e44), (1e8, 1e7), correlation=[[1, 1], [1, 1]])
        self.assertAlmostEqual(full.std_dev, 0.0, delta=1e-9 * full.value)

    def test_budget(self):
        b: Any = agn.virial_log_mass_msun("vp06_hbeta_fwhm_l5100", 3000.0, 1e44, budget=True)
        self.assertAlmostEqual(b.total ** 2, b.from_inputs ** 2 + b.from_settings ** 2 + b.scatter ** 2)
        self.assertEqual(b, agn.virial_log_mass_msun_budget("vp06_hbeta_fwhm_l5100", 3000.0, 1e44))
        with self.assertRaises(TypeError):
            agn.eddington_ratio(1e45, 1e8, budget=True)  # type: ignore[call-arg]

    def test_settings_argument(self):
        s = agn.Settings()
        self.assertEqual(agn.eddington_ratio(1e45, 1e8, settings=s), agn.eddington_ratio(1e45, 1e8))

    def test_enums(self):
        self.assertEqual(agn.nii_class(-0.5, 0.5), agn.Class.COMPOSITE)
        self.assertIsInstance(agn.nii_class(-0.5, 0.5), agn.Class)
        self.assertIsInstance(agn.single_epoch_log_mass_msun(agn.Line.HBETA, 3000.0, 1e44), float)


class Arrays(unittest.TestCase):
    def test_arrays(self):
        v = agn.gaussian_sum_velocities([(1.0, 0.0, 100.0)])
        self.assertAlmostEqual(v.v50_km_s, 0.0, delta=1.0)
        self.assertGreater(v.w80_km_s, 0.0)
        d = agn.one_over_va_density([1e6, 2e6], 0.5)
        self.assertGreater(d.value, 0.0)
        m = agn.double_power_law_mag_parameters(1e-6, 0.5, 2.0)
        self.assertEqual(len(m), 3)

    def test_invalid(self):
        with self.assertRaises(agn.AgnError):
            agn.gaussian_sum_velocities([(1.0, 0.0, -1.0)])
        with self.assertRaises(agn.AgnError):
            agn.one_over_va_density([-1.0], 0.5)
        with self.assertRaises(agn.AgnError):
            agn.profile_velocities([1.0, 2.0], [1.0])
        with self.assertRaises(agn.AgnError):
            agn.binned_density(1, [1.0], [-1.0])
        with self.assertRaises(agn.AgnError):
            agn.double_power_law_mag_parameters(-1.0, 0.5, 2.0)


class Invalid(unittest.TestCase):
    def test_one_invalid_input_for_each_function(self):
        checked = 0
        for name in functions.PUBLIC:
            func = getattr(functions, "_F_" + name, None)
            if func is None or not any(k == "d" for k in func.kinds):
                continue
            key = "vp06_hbeta_fwhm_l5100" if func.set_key else None
            bad = [float("nan") if k == "d" else 0 for k in func.kinds]
            status, _ = direct(func, key or "no_such_set", bad)
            self.assertNotEqual(status, 0, name)
            with self.assertRaises(agn.AgnError, msg=name):
                getattr(functions, name)(*([key or "no_such_set"] if func.set_key else []), *bad)
            checked += 1
        self.assertGreater(checked, 50)


if __name__ == "__main__":
    unittest.main()
