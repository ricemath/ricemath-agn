"""Tests of pyrmathagn (stdlib unittest; no dependency). Run: python3 -I -m unittest discover -s python/tests"""
import os
import subprocess
import sys
import tempfile
import threading
import unittest
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PYDIR = ROOT / "python"
sys.path.insert(0, str(PYDIR))

import pyrmathagn as agn
from pyrmathagn import Settings


def cases():
    for line in (ROOT / "spec" / "config_cases.tsv").read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            cid, form, text, expect, checks = (line.split("\t") + [""])[:5]
            text = text.replace("\\n", "\n").replace("\\r", "\r").replace("\\t", "\t")
            yield cid, form, text, expect, checks


def child(code, extra_env=None, cwd=None):
    """Run code in a new process; the environment has no RICEMATH_ variable except extra_env."""
    env = {k: v for k, v in os.environ.items() if not k.startswith("RICEMATH_")}
    env.update(extra_env or {})
    env["PYTHONPATH"] = str(PYDIR)
    return subprocess.run([sys.executable, "-s", "-c", code], env=env, cwd=cwd, capture_output=True, text=True, check=False)


class ConfigCases(unittest.TestCase):
    def test_each_case_of_config_cases_tsv(self):
        count = 0
        for cid, form, text, expect, checks in cases():
            with self.subTest(case=cid):
                s = Settings()
                apply = s.apply_yaml if form == "yaml" else s.apply_env_text
                words = expect.split()
                if words[0] == "ok":
                    self.assertEqual(apply(text), int(words[1]))
                else:
                    with self.assertRaises(agn.ConfigError) as caught:
                        apply(text)
                    self.assertEqual(caught.exception.kind, words[1])
                    self.assertEqual(caught.exception.line, int(words[2]))
                    self.assertIsInstance(caught.exception, ValueError)
                for pair in filter(None, checks.split(";")):
                    key, rest = pair.split("=")
                    value, sd = rest.split()
                    self.assertEqual(s._measured(key), (float(value), float(sd)), pair)
                count += 1
        self.assertGreater(count, 30)


class Behaviour(unittest.TestCase):
    def test_attributes_fractions_and_sets(self):
        s = Settings()
        self.assertEqual(s.constants__speed_of_light, 299792458.0)
        s.constants__speed_of_light = Fraction(1, 3)
        self.assertEqual(s.constants__speed_of_light, 1 / 3)
        s.radiative_efficiency = (0.2, 0.03)
        self.assertEqual(tuple(s.radiative_efficiency), (0.2, 0.03))
        s.continuum_corrections = "shen11_bc_dr7"
        self.assertEqual(s.continuum_corrections, "shen11_bc_dr7")
        with self.assertRaises(AttributeError):
            _ = s.no_such_key
        with self.assertRaises(agn.ConfigError) as caught:
            s.set("no_such_key", 1.0)
        self.assertEqual(caught.exception.kind, "UnknownKey")

    def test_copy_fingerprint_yaml(self):
        a = Settings()
        b = a.copy()
        self.assertEqual(a.fingerprint(), b.fingerprint())
        b.radiative_efficiency = 0.2
        self.assertNotEqual(a.fingerprint(), b.fingerprint())
        c = Settings()
        c.apply_yaml(b.yaml())
        self.assertEqual(c.fingerprint(), b.fingerprint())

    def test_env_file_does_not_change_environ(self):
        before = os.environ.copy()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / ".env"
            path.write_text("RICEMATH_AGN_RADIATIVE_EFFICIENCY=0.25\n", encoding="utf-8")
            s = agn.load_env_file(path)
        self.assertEqual(s.radiative_efficiency, 0.25)
        self.assertEqual(os.environ.copy(), before)

    def test_bad_wrong_env_file_names_file_and_line(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "ricemath.yml"
            path.write_text("agn:\n  radiative_efficiency: 0.1\n  nope: 1\n", encoding="utf-8")
            with self.assertRaises(agn.ConfigError) as caught:
                Settings.from_file(path)
            self.assertEqual(caught.exception.line, 3)
            self.assertIn(str(path), str(caught.exception))
            result = child("import pyrmathagn", {"RICEMATH_CONFIG": str(path)})
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(str(path), result.stderr)
            self.assertIn("line 3", result.stderr)

    def test_threads_with_own_settings(self):
        results = {}

        def work(n):
            s = Settings()
            s.radiative_efficiency = 0.05 * (n + 1)
            results[n] = [agn.accretion_rate_msun_yr(1e45, settings=s) for _ in range(200)]

        threads = [threading.Thread(target=work, args=(n,)) for n in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        for n in range(4):
            s = Settings()
            s.radiative_efficiency = 0.05 * (n + 1)
            self.assertEqual(set(results[n]), {agn.accretion_rate_msun_yr(1e45, settings=s)})
        self.assertEqual(len({results[n][0] for n in range(4)}), 4)


ORDER = """
import pyrmathagn as p
print(p.settings.radiative_efficiency)
{program}
print(p.settings.radiative_efficiency)
print(p.accretion_rate_msun_yr(1e45) == p.accretion_rate_msun_yr(1e45, settings={{"radiative_efficiency": p.settings.radiative_efficiency}}))
print(p.accretion_rate_msun_yr(1e45, settings={{"radiative_efficiency": 0.5}}) > 0)
"""


class Sources(unittest.TestCase):
    def values(self, program, env, cwd=None):
        result = child(ORDER.format(program=program), env, cwd)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.split()

    def test_from_env_reads_mapping(self):
        s = Settings.from_env({"RICEMATH_AGN_RADIATIVE_EFFICIENCY": "0.3"})
        self.assertEqual(s.radiative_efficiency, 0.3)

    def test_order_defaults_file_environment_program_argument(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "c.yml"
            path.write_text("agn:\n  radiative_efficiency: 0.2\n", encoding="utf-8")
            config = {"RICEMATH_CONFIG": str(path)}
            self.assertEqual(self.values("", {})[0], "0.1")
            self.assertEqual(self.values("", config)[0], "0.2")
            both = config | {"RICEMATH_AGN_RADIATIVE_EFFICIENCY": "0.3"}
            self.assertEqual(self.values("", both)[0], "0.3")
            self.assertEqual(self.values("p.settings.radiative_efficiency = 0.4", both)[1], "0.4")
            # the argument of one call wins over the program, and does not change the module settings
            code = ("import pyrmathagn as p\np.settings.radiative_efficiency = 0.4\n"
                    "a = p.accretion_rate_msun_yr(1e45)\n"
                    "b = p.accretion_rate_msun_yr(1e45, settings={'radiative_efficiency': 0.5})\n"
                    "print(a > b, p.settings.radiative_efficiency)")
            result = child(code, both)
            self.assertEqual(result.stdout.split(), ["True", "0.4"], result.stderr)

    def test_no_file_is_read_without_ricemath_config(self):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, "ricemath.yml").write_text("agn:\n  radiative_efficiency: 0.9\n", encoding="utf-8")
            Path(tmp, ".env").write_text("RICEMATH_AGN_RADIATIVE_EFFICIENCY=0.9\n", encoding="utf-8")
            self.assertEqual(self.values("", {}, cwd=tmp)[0], "0.1")
            probe = ("import builtins, pathlib\nseen = []\n_o = builtins.open\n"
                     "builtins.open = lambda f, *a, **k: (seen.append(str(f)), _o(f, *a, **k))[1]\n"
                     "_r = pathlib.Path.read_text\n"
                     "pathlib.Path.read_text = lambda self, *a, **k: (seen.append(str(self)), _r(self, *a, **k))[1]\n"
                     "import pyrmathagn\nprint(seen)")
            result = child(probe, {}, cwd=tmp)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertNotIn("ricemath.yml", result.stdout)
            self.assertNotIn(".env", result.stdout)


if __name__ == "__main__":
    unittest.main()
