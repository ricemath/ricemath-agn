"""Generate task-guide output blocks from executable Rust examples.

These are observed outputs, not independent formula-accuracy fixtures.
The module oracle tests check the formulas against their reference values.
"""

import runpy
from pathlib import Path

if __name__ == "__main__":
    checker = Path(__file__).resolve().parents[1] / "document_examples.py"
    runpy.run_path(str(checker))["main"](["--write"])
