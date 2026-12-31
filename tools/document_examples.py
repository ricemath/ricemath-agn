"""Run every marked task-guide example and compare its printed result with the page."""

import argparse
import asyncio
import json
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BLOCK = re.compile(r"^```([^\n]*)\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def run(arguments: list[str], env: dict[str, str]) -> str:
    """Run a local build or example with bounded time and captured diagnostics."""
    async def execute() -> str:
        process = await asyncio.create_subprocess_exec(
            *arguments, cwd=ROOT, env=env,
            stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
        )
        try:
            stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=45)
        except TimeoutError:
            process.kill()
            await process.wait()
            raise
        if process.returncode:
            message = stdout.decode() + stderr.decode()
            raise RuntimeError(message)
        return stdout.decode()

    return asyncio.run(execute())


def artifacts(env: dict[str, str]) -> tuple[Path, Path, list[Path]]:
    """Build this library and its Python bridge and read Cargo's artifact paths."""
    output = run([
        "nice", "-n", "10", "cargo", "build", "-j", "2", "--offline", "--locked",
        "-p", "ricemath-agn", "-p", "ricemath-agn-capi", "--message-format=json",
    ], env)
    files = [
        Path(name)
        for line in output.splitlines()
        if (record := json.loads(line)).get("reason") == "compiler-artifact"
        for name in record["filenames"]
    ]
    rust = next(path for path in files if (path.stem == "libricemath_agn"
                   or path.name.startswith("libricemath_agn-"))
                and path.suffix == ".rlib")
    native = next(path for path in files if "ricemath_agn_capi" in path.name
                  and path.suffix in {".so", ".dylib", ".dll"})
    return rust, native, [path.parent for path in files if path.suffix == ".rlib"]


def blocks(text: str) -> dict[str, str]:
    """Require exactly one complete example per language and one shared output block."""
    found = BLOCK.findall(text)
    if sorted(language for language, _ in found) != ["python", "rust", "text"]:
        message = "guide needs exactly one rust, python and text block"
        raise ValueError(message)
    return dict(found)


def compare(label: str, actual: str, expected: str) -> None:
    """Reject any difference in the displayed result, including units and rounding."""
    if actual.strip() != expected.strip():
        message = f"{label}: result differs\nexpected: {expected.strip()}\nactual: {actual.strip()}"
        raise ValueError(message)


def outputs(
    code: dict[str, str], libraries: tuple[Path, Path, list[Path]],
    work: Path, env: dict[str, str],
) -> list[str]:
    """Compile the Rust block and execute both blocks against the current library."""
    rust, _, directories = libraries
    search = [flag for directory in directories for flag in ("-L", f"dependency={directory}")]
    source = work / "guide.rs"
    executable = work / ("guide.exe" if sys.platform == "win32" else "guide")
    source.write_text(code["rust"], encoding="utf-8")
    run([
        "nice", "-n", "10", "rustc", "--edition=2024", str(source),
        "--extern", f"ricemath_agn={rust}", *search,
        "-o", str(executable),
    ], env)
    driver = f"import sys; sys.path.insert(0, {str(work)!r})\n" + code["python"]
    return [run([str(executable)], env), run([sys.executable, "-I", "-c", driver], env)]


def reject_wrong_results(actual: list[str], expected: str) -> None:
    """Verify that a changed numeric result is refused for each language."""
    wrong = re.sub(r"(?<== )\d", lambda match: str((int(match[0]) + 1) % 10), expected, count=1)
    if wrong == expected:
        message = "self-test needs a numeric result after '= '"
        raise AssertionError(message)
    for label, output in zip(("rust", "python"), actual, strict=True):
        try:
            compare(label, output, wrong)
        except ValueError:
            continue
        message = f"{label}: wrong result was accepted"
        raise AssertionError(message)


def main(arguments: list[str] | None = None) -> None:
    """Check all marked guides, or generate their output through the oracle entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--guide-dir", type=Path, default=ROOT / "docs/guide")
    args = parser.parse_args(arguments)
    env = {key: value for key, value in os.environ.items() if not key.startswith("RICEMATH_")}
    libraries = artifacts(env)
    _, native, _ = libraries
    count = 0
    with tempfile.TemporaryDirectory(prefix="agn-guide-") as temporary:
        work = Path(temporary)
        package = work / "pyrmathagn"
        shutil.copytree(ROOT / "python/pyrmathagn", package, ignore=shutil.ignore_patterns("_lib"))
        (package / "_lib").mkdir()
        shutil.copyfile(native, package / "_lib" / native.name)
        for page in sorted(args.guide_dir.glob("*.md")):
            text = page.read_text(encoding="utf-8")
            if "<!-- checked-example -->" not in text:
                continue
            code = blocks(text)
            actual = outputs(code, libraries, work, env)
            if args.write:
                text = text.replace("```text\n" + code["text"] + "```",
                                    "```text\n" + actual[0] + "```")
                page.write_text(text, encoding="utf-8")
                code = blocks(text)
            for label, output in zip(("rust", "python"), actual, strict=True):
                compare(f"{page.name} {label}", output, code["text"])
            if args.self_test:
                reject_wrong_results(actual, code["text"])
            count += 1
    if not 4 <= count <= 8:
        message = "expected four to eight marked task guides"
        raise ValueError(message)
    suffix = "; wrong results rejected" if args.self_test else ""
    print(f"guide examples: {count} Rust and {count} Python blocks match{suffix}")


if __name__ == "__main__":
    main()
