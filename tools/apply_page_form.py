"""Write the language line and the footer into the hand-written user pages."""

import importlib.util
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("page_form", HERE / "page_form.py")
assert spec is not None and spec.loader is not None
pf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pf)
for name in sys.argv[1:]:
    p = pf.ROOT / name
    p.write_text(pf.form(p.read_text(encoding="utf-8")), encoding="utf-8")
