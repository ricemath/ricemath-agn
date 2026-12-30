"""Check the copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file. A missing,
extra, changed or linked file is an error that names the file.
"""
import hashlib
import os
import shutil
import sys
from pathlib import Path

DEFAULT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "vendor", "generated", "num-core")


def _listed(snap):
    """Return the path -> digest map of the SNAPSHOT lines."""
    listed = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                listed[parts[2]] = parts[1]
    return listed


def _walk(folder):
    """Return (found regular-file paths, link errors)."""
    found = set()
    errors = []
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                errors.append(os.path.relpath(full, folder) + ": linked")
        for name in files:
            rel = os.path.relpath(os.path.join(root, name), folder)
            if rel != "SNAPSHOT":
                found.add(rel)
    return found, errors


def _file_error(folder, rel, digest):
    """Return the error text for one listed file, or None."""
    full = os.path.join(folder, rel)
    if os.path.islink(full):
        return None
    if not os.path.isfile(full):
        return rel + ": missing"
    with open(full, "rb") as fh:
        if hashlib.sha256(fh.read()).hexdigest() != digest:
            return rel + ": changed"
    return None


def check(folder):
    """Return the list of errors for the folder."""
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return ["SNAPSHOT: missing"]
    listed = _listed(snap)
    found, errors = _walk(folder)
    errors += [rel + ": extra file" for rel in sorted(found - set(listed))]
    for rel, digest in sorted(listed.items()):
        err = _file_error(folder, rel, digest)
        if err:
            errors.append(err)
    return errors


def self_test():
    """Run the checker on copies below target/."""
    base = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    Path(base).mkdir(parents=True)
    src = os.path.normpath(DEFAULT)

    def fresh(name):
        dst = os.path.join(base, name)
        shutil.copytree(src, dst, symlinks=True)
        return dst

    ok = fresh("ok")
    assert check(ok) == [], check(ok)
    changed = fresh("changed")
    with open(os.path.join(changed, "src", "measured.rs"), "ab") as fh:
        fh.write(b" ")
    assert check(changed) == ["src/measured.rs: changed"], check(changed)
    missing = fresh("missing")
    Path(missing, "NOTICE").unlink()
    assert check(missing) == ["NOTICE: missing"], check(missing)
    extra = fresh("extra")
    with open(os.path.join(extra, "src", "extra.rs"), "w", encoding="utf-8") as fh:
        fh.write("\n")
    assert check(extra) == ["src/extra.rs: extra file"], check(extra)
    linked = fresh("linked")
    Path(linked, "NOTICE").unlink()
    os.symlink("README.md", os.path.join(linked, "NOTICE"))
    assert check(linked) == ["NOTICE: linked"], check(linked)
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot self-test ok")


def main(argv):
    """Entry point."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    folder = argv[1] if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print("core snapshot: " + e, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
