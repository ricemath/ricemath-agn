"""The examples of python/README.md run, and their output is compared with the block under each."""
import os
import re
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PYDIR = ROOT / "python"
TEXT = (PYDIR / "README.md").read_text(encoding="utf-8")
PAIR = re.compile(r"```python\n(.*?)```\n\n```output\n(.*?)```", re.DOTALL)


def run(code):
    env = {k: v for k, v in os.environ.items() if not k.startswith("RICEMATH_")}
    env["PYTHONPATH"] = str(PYDIR)
    return subprocess.run([sys.executable, "-s", "-c", code], env=env, capture_output=True, text=True, check=False,
                          cwd=ROOT)


class UserPage(unittest.TestCase):
    def test_mark(self):
        self.assertTrue(TEXT.startswith("<!-- user-page -->"))

    def test_there_are_examples(self):
        self.assertGreaterEqual(len(PAIR.findall(TEXT)), 5)

    def test_each_example_output_matches(self):
        for number, (code, expected) in enumerate(PAIR.findall(TEXT), 1):
            with self.subTest(example=number):
                result = run(code)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, expected)

    def test_each_public_function_is_in_the_table(self):
        import re as _re
        names = _re.findall(r"^def (\w+)\(", (PYDIR / "pyrmathagn" / "functions.py").read_text(encoding="utf-8"),
                            _re.MULTILINE)
        missing = [n for n in names if n != "calibrations" and not n.endswith("_budget") and f"`{n}(" not in TEXT]
        self.assertEqual(missing, [])


if __name__ == "__main__":
    unittest.main()
