"""Check that each tracked copy of the licence files equals the root file.

The Go package, the npm package and the C archive carry NOTICE, LICENSE-MIT and LICENSE-APACHE.
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = ("NOTICE", "LICENSE-MIT", "LICENSE-APACHE")
COPIES = {
    "go/NOTICE": ("NOTICE",),
    "wasm/js/NOTICE": ("NOTICE",),
    "wasm/js/LICENSE-MIT": ("LICENSE-MIT",),
    "wasm/js/LICENSE-APACHE": ("LICENSE-APACHE",),
}


def main() -> int:
    """Return 0 when every copy is equal to its root file and the packages name the files."""
    problems = [
        f"{copy} differs from {name}"
        for copy, (name,) in COPIES.items()
        if (ROOT / copy).read_bytes() != (ROOT / name).read_bytes()
    ]
    package = json.loads((ROOT / "wasm/js/package.json").read_text(encoding="utf-8"))
    problems.extend(
        f"wasm/js/package.json files does not name {name}"
        for name in FILES
        if name not in package.get("files", [])
    )
    release = (ROOT / ".github/workflows/c-release.yml").read_text(encoding="utf-8")
    if 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"' not in release:
        problems.append("c-release.yml does not copy NOTICE into the C package")
    for problem in problems:
        print("check_notice_copies: " + problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
