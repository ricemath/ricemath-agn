"""Writes src/settings.rs from spec/constants.tsv (the constants block and the field list).

Usage: python3 -I tools/oracle/gen_settings_rs.py spec/constants.tsv tools/oracle/settings_rs.tmpl src/settings.rs
"""
import sys
from pathlib import Path


def lit(text):
    return text if any(c in text for c in ".eE") else text + ".0"


def main(tsv, tmpl, out):
    rows = [ln.split("\t") for ln in Path(tsv).read_text(encoding="utf-8").splitlines()][1:]
    names = [r[1] for r in rows]
    block = [
        "    /// The named set `codata2022_iau2015`.",
        "    pub const CODATA2022_IAU2015: Self = Self {",
        '        key: "codata2022_iau2015",',
        '        citation: "CODATA 2022 and IAU 2015 (spec/constants.tsv)",',
    ]
    for r in rows:
        block.append(f"        {r[1]}: Measured::raw({lit(r[2])}, {lit(r[3])}),")
    block.append("    };")
    fields = "\n".join(
        f"    /// `{n}` in SI units (see `spec/constants.tsv`).\n    pub {n}: Measured<f64>," for n in names
    )
    entries = "\n".join(f"    entry!({n})," for n in names)
    text = Path(tmpl).read_text(encoding="utf-8")
    text = text.replace("@FIELDS@", fields).replace("@BLOCK@", "\n".join(block))
    text = text.replace("@ENTRIES@", entries).replace("@COUNT@", str(len(names)))
    Path(out).write_text(text, encoding="utf-8")


main(*sys.argv[1:4])
