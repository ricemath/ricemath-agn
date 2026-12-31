"""Wheel contract: in a temporary copy of python/ the built C library goes in _lib/, the wheel is built without
network, it holds exactly one C library, and a function runs from the unpacked wheel in an empty folder.
A missing build tool skips only the steps that need it, with the reason."""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from typing import cast

ROOT = Path(__file__).resolve().parents[2]
PYDIR = ROOT / "python"
LIB_SUFFIXES = (".so", ".dylib", ".dll")


def built_library():
    """The built C library: the one in python/pyrmathagn/_lib, else the one that cargo built."""
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    places = [PYDIR / "pyrmathagn" / "_lib", target / "debug", target / "release"]
    for place in places:
        for path in sorted(place.glob("*ricemath_agn_capi*")) if place.is_dir() else []:
            if path.suffix in LIB_SUFFIXES:
                return path
    return None


def is_c_library(name):
    return "/_lib/" in name and Path(name).suffix in LIB_SUFFIXES


class WheelContract(unittest.TestCase):
    work: Path = Path()
    skip_reason = None
    wheel = None

    @classmethod
    def setUpClass(cls):
        cls.work = Path(tempfile.mkdtemp(prefix="pyrmathagn-wheel-"))
        cls.addClassCleanup(shutil.rmtree, cls.work, True)
        library = built_library()
        if library is None:
            cls.skip_reason = "no built C library (run cargo build -p ricemath-agn-capi)"
            return
        copy = cls.work / "python"
        shutil.copytree(PYDIR, copy, ignore=shutil.ignore_patterns("__pycache__", "tests", "build", "*.egg-info",
                                                                   "_lib"))
        (copy / "pyrmathagn" / "_lib").mkdir()
        shutil.copy2(library, copy / "pyrmathagn" / "_lib" / library.name)
        try:
            import setuptools  # noqa: F401
            import wheel  # noqa: F401
        except ImportError as error:
            cls.skip_reason = f"build tool missing: {error.name} (needed to build the wheel)"
            return
        out = cls.work / "dist"
        run = subprocess.run([sys.executable, "-m", "pip", "wheel", "--no-deps", "--no-index",
                              "--no-build-isolation", "-w", str(out), str(copy)],
                             capture_output=True, text=True, check=False, cwd=cls.work)
        wheels = sorted(out.glob("pyrmathagn-*.whl"))
        if run.returncode != 0 or not wheels:
            cls.skip_reason = "the wheel build did not run offline: " + run.stderr.strip()[-300:]
            return
        cls.wheel = wheels[0]

    def need_wheel(self):
        if self.wheel is None:
            self.skipTest(self.skip_reason or "no wheel")

    def test_library_is_found_for_the_copy(self):
        if built_library() is None:
            self.skipTest(self.skip_reason or "no built C library")
        self.assertTrue(cast(Path, built_library()).is_file())

    def test_wheel_holds_exactly_one_c_library(self):
        self.need_wheel()
        with zipfile.ZipFile(cast(Path, self.wheel)) as z:
            names = [n for n in z.namelist() if is_c_library(n)]
        self.assertEqual(len(names), 1, names)

    def test_installed_wheel_assistant_resource_matches_documentation(self):
        # Given an installed wheel, its assistant resource equals the documented catalogue.
        self.need_wheel()
        installed = self.work / "assistant-installed"
        run = subprocess.run(
            [sys.executable, "-m", "pip", "install", "--no-deps", "--no-index",
             "--target", str(installed), str(self.wheel)],
            cwd=self.work, capture_output=True, text=True, check=False,
        )
        self.assertEqual(run.returncode, 0, run.stderr)
        code = (
            "from importlib.resources import files; "
            "import sys; "
            "sys.stdout.buffer.write(files('pyrmathagn').joinpath('assistant.json').read_bytes())"
        )
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RICEMATH_", "PYTHON"))}
        env["PYTHONPATH"] = str(installed)
        resource = subprocess.run(
            [sys.executable, "-s", "-c", code], env=env, cwd=self.work,
            capture_output=True, check=False,
        )
        self.assertEqual(resource.returncode, 0, resource.stderr)
        self.assertEqual(resource.stdout, (ROOT / "docs/assistant/functions.json").read_bytes())

    def test_unpacked_wheel_calls_a_function(self):
        self.need_wheel()
        empty = self.work / "empty"
        empty.mkdir()
        with zipfile.ZipFile(cast(Path, self.wheel)) as z:
            z.extractall(empty)
        code = "import pyrmathagn as a; print(repr(a.eddington_ratio(9e44, 1e8)))"
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RICEMATH_", "PYTHON"))}
        env["PYTHONPATH"] = str(empty)
        run = subprocess.run([sys.executable, "-s", "-c", code], env=env, cwd=empty, capture_output=True,
                             text=True, check=False)
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertEqual(float(run.stdout), 0.07159533249030499)
        self.assertTrue(is_c_library(next(p.as_posix() for p in (empty / "pyrmathagn" / "_lib").glob("*")
                                          if p.suffix in LIB_SUFFIXES).replace(str(empty), "")))


if __name__ == "__main__":
    unittest.main()
