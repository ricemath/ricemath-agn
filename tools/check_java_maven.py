"""Check the Java POM against Cargo metadata without Maven or network access."""

import argparse
import tempfile
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path


def check(root: Path) -> None:
    """Reject a POM whose version differs from the Rust package."""
    version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    pom = ET.parse(root / "java/pom.xml").getroot()
    if pom.findtext("{*}version") != version:
        raise ValueError("POM/Cargo version mismatch")


def self_test() -> None:
    """Check matching versions and rejection after changing only the POM version."""
    source = Path(__file__).resolve().parents[1]
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        (root / "java").mkdir()
        (root / "Cargo.toml").write_bytes((source / "Cargo.toml").read_bytes())
        pom = ET.parse(source / "java/pom.xml")
        version = pom.getroot().find("{*}version")
        if version is None or version.text is None:
            raise AssertionError("POM has no version")
        pom.write(root / "java/pom.xml")
        check(root)
        version.text += "-mismatch"
        pom.write(root / "java/pom.xml")
        try:
            check(root)
        except ValueError as error:
            assert str(error) == "POM/Cargo version mismatch"
        else:
            raise AssertionError("mismatched POM was accepted")
    print("Java Maven version self-test: PASS (matching accepted, mismatch rejected)")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
    else:
        check(Path(__file__).resolve().parents[1])
