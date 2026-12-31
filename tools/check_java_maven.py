"""Check the Java POM against Cargo metadata without Maven or network access."""

import argparse
import tempfile
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path
from xml.parsers import expat


def read_pom(path: Path) -> ET.Element:
    """Read local Maven metadata with DTD processing disabled."""
    builder = ET.TreeBuilder()
    parser = expat.ParserCreate(namespace_separator="}")

    def qualified(name: str) -> str:
        return "{" + name if "}" in name else name

    def start(name: str, attributes: dict[str, str]) -> None:
        builder.start(qualified(name), {qualified(key): value for key, value in attributes.items()})

    def reject_doctype(*_args: object) -> None:
        message = "POM must not contain a document type declaration"
        raise ValueError(message)

    parser.StartElementHandler = start
    parser.EndElementHandler = lambda name: builder.end(qualified(name))
    parser.CharacterDataHandler = builder.data
    parser.StartDoctypeDeclHandler = reject_doctype
    is_final = True
    parser.Parse(path.read_bytes(), is_final)
    return builder.close()


def check(root: Path) -> None:
    """Reject a POM whose version differs from the Rust package."""
    version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    pom = read_pom(root / "java/pom.xml")
    if pom.findtext("{*}version") != version:
        message = "POM/Cargo version mismatch"
        raise ValueError(message)


def self_test() -> None:
    """Check matching versions and rejection after changing only the POM version."""
    source = Path(__file__).resolve().parents[1]
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        (root / "java").mkdir()
        (root / "Cargo.toml").write_bytes((source / "Cargo.toml").read_bytes())
        pom = ET.ElementTree(read_pom(source / "java/pom.xml"))
        version = pom.getroot().find("{*}version")
        if version is None or version.text is None:
            message = "POM has no version"
            raise AssertionError(message)
        pom.write(root / "java/pom.xml")
        check(root)
        version.text += "-mismatch"
        pom.write(root / "java/pom.xml")
        mismatch = None
        try:
            check(root)
        except ValueError as error:
            mismatch = str(error)
        assert mismatch == "POM/Cargo version mismatch", "mismatched POM was not rejected correctly"
        for body in (
            '<!DOCTYPE project [<!ENTITY version "unexpected">]><project>&version;</project>',
            "<project>",
        ):
            path = root / "java/pom.xml"
            path.write_text(body, encoding="utf-8")
            rejected = False
            try:
                read_pom(path)
            except (ValueError, expat.ExpatError):
                rejected = True
            assert rejected, "unsafe or malformed POM was accepted"
    print("Java Maven version self-test: PASS (matching accepted, mismatch rejected)")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
    else:
        check(Path(__file__).resolve().parents[1])
