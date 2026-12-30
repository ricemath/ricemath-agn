"""Run the example of swift/README.md and compare its output with the page.

Usage: python3 -I swift/check_page.py EXAMPLE_PROGRAM PAGE EXAMPLE_SOURCE
"""

import re
import subprocess
import sys
from pathlib import Path


def main() -> int:
    """Return 0 when the program prints what the page says."""
    exe, page, source = sys.argv[1:4]
    text = Path(page).read_text(encoding="utf-8")
    output = re.search(r"```output\n(.*?)```", text, re.DOTALL)
    code = re.search(r"```swift\n(import RiceMathAgn\n.*?)```", text, re.DOTALL)
    if output is None or code is None:
        sys.stderr.write("swift: the page has no example with an output block\n")
        return 1
    if code.group(1).strip() != Path(source).read_text(encoding="utf-8").strip():
        sys.stderr.write("swift: the first example of the page is not the example program\n")
        return 1
    got = subprocess.run([exe], check=True, capture_output=True, text=True).stdout  # noqa: S603
    if got != output.group(1):
        sys.stderr.write(f"swift: the example prints\n{got}but the page says\n{output.group(1)}")
        return 1
    sys.stdout.write("swift: the example of the page ran and its output agrees\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
