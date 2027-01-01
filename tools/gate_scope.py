"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (r"XLL|Excel XLL", ("excel-xll/", "xll/"), ("excel-xll", "excel_xll", "xll")),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|no_std|ARM64|Microcontroller|(crate|crates\.io) package)\b"
)
# Steps that need the packages of all languages together.
TOGETHER = re.compile(r"\b(every|each|all) (language )?bindings?\b")
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/", "CHANGELOG.md")
TEXT = {".md", ".rst", ".txt"}
PART_LOOP = re.compile(
    r"^for part in tools/gate\.d/\[0-9\]\[0-9\]-\*\.sh; do\n.*?^done\n",
    re.MULTILINE | re.DOTALL,
)
STEP = re.compile(r'^step "([^"]*)"')
SETUP = re.compile(
    r"\s*(#.*|(?:export\s+)?[A-Za-z_]\w*=(?:\"[^\"]*\"|'[^']*'|[^\s\"'])*|export( \w+)+)?$"
)
END = re.compile(r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)")


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file."""
    if name.startswith(NEUTRAL):
        return ""
    if name.startswith("tests/"):
        return "rust"
    if name.startswith(("tools/gate.d/", "tools/language_gaps/", "tools/lint/")):
        return tool_owner(name)
    lang = language_path_owner(name)
    if lang:
        return lang
    if name in {"AGENTS.md", "README.md"} or (
        name.startswith("docs/") and Path(name).suffix in TEXT and name != "docs/c-api.md"
    ):
        return ""
    return None


def tool_owner(name: str) -> str | None:
    """Find a language token in a gate-part, gap or lint path."""
    relative = name.split("/", 2)[2]
    # Long aliases win: excel-xll belongs to XLL, not Office.js Excel.
    aliases = sorted(
        ((stem, lang) for lang, (_, _, stems) in LANGUAGES.items() for stem in stems),
        key=lambda pair: len(pair[0]),
        reverse=True,
    )
    for stem, lang in aliases:
        if re.search(rf"(?:^|[-_./]){re.escape(stem)}(?=$|[-_./])", relative):
            return lang
    return None


def language_path_owner(name: str) -> str | None:
    """Find a language folder, generator or page."""
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            escaped = re.escape(stem)
            own = (
                rf"(docs/{escaped}\.md|docs/{escaped}/.+|tools/{escaped}/.+|"
                rf"tools/gen_{escaped}(?:_\w+)?\.\w+)"
            )
            if re.fullmatch(own, name):
                return lang
    return None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if not owners or None in owners:
        return None
    langs = {str(x) for x in owners if x}
    # Include consumers of a changed language, then all their prerequisites.
    # Repeat the consumer pass too: wasm changes reach XLL through Excel.
    while True:
        expanded = langs | {lang for lang, uses in NEEDS.items() if langs & set(uses)}
        if expanded == langs:
            break
        langs = expanded
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    if title.startswith("npm:"):
        return "wasm"
    found = [
        k for k, (words, _, _) in LANGUAGES.items() if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1 and SETUP.match(lines[at - 1]):
        at -= 1
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        return [(title, step), ("", setup)]
    return [(title, body)]


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE)
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\)).*$", later, re.MULTILINE)
    return bool(use and not (again and again.end() < use.start()))


def folders(body: str) -> set[str]:
    """Return the build folders that the lines name, for example target/wasm."""
    named = set(re.findall(r"\btarget/([\w.-]+)", body)) - {"release", "debug"}
    return named | set(re.findall(r"--target[ =]([\w.-]+)", body))


def gate_sections(text: str) -> list[tuple[str, str]]:
    """Expose task gate parts to the same selection as steps in the main script."""
    parts = []
    for title, body in sections(text):
        loop = PART_LOOP.search(body) if not title else None
        if loop is None:
            parts.append((title, body))
            continue
        parts.append(("", body[: loop.start()]))
        for path in sorted((ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh")):
            content = path.read_text()
            titles = re.findall(r'\bstep "([^"\n]*)"', content)
            # A part runs in its own shell; keep that boundary and its local setup.
            part_title = titles[0] if titles else ""
            parts.append((part_title, "(\n" + content + "\n)\n"))
        parts.append(("", body[loop.end() :]))
    return parts


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = gate_sections(text)
    out = {
        i
        for i, (title, _) in enumerate(parts[:-1])
        if title
        and (
            language(title) not in {None, *langs}
            or ("rust" not in langs and CORE.match(title))
            or (title.startswith("C library:") and "generated header" not in title)
            or TOGETHER.search(title)
        )
    }
    # The setup lines before a step belong to it.
    out |= {
        i
        for i, (title, body) in enumerate(parts)
        if i
        and not title
        and i + 1 in out
        and all(SETUP.fullmatch(line) for line in body.splitlines())
    }
    # A step that sets a name or fills a build folder for a later step stays in the gate.
    for i in reversed(range(len(parts))):
        later = "".join(body for k, (_, body) in enumerate(parts) if k > i and k not in out)
        body = parts[i][1]
        shared = folders(body) & folders(later)
        if i in out and (shared or any(uses(later, name) for name in names(body))):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program, *args, cwd=ROOT, stdin=pipe, stdout=pipe, stderr=asyncio.subprocess.DEVNULL
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = GATE.read_text()
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            (["tests/gate_scope.rs"], {"rust"}),
            (["README.md", "AGENTS.md", "docs/pages/functions.md"], set()),
            (["tools/gate.d/55-csharp-package.sh"], {"csharp", "vb"}),
            (["tools/language_gaps/php.txt", "tools/lint/php.toml"], {"php"}),
            (["tools/gen_php.py", "docs/php.md"], {"php"}),
            (["tools/gate.d/50-basics.sh"], None),
            (["tools/gate.d/55-excel-xll.sh"], {"xll", "excel", "wasm"}),
            (["tools/lint/check-php.toml"], {"php"}),
            (["tools/lint/ruff.toml"], None),
            (["docs/c-api.md"], None),
            (["docs/unrecognized.bin"], None),
            (["php/a.php", "tests/gate_scope.rs"], {"php", "rust"}),
            (["capi/tests/smoke.c"], None),
            (["unknown/file"], None),
            (["wasm/src/lib.rs"], {"wasm", "excel", "sheets", "xll"}),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
        )
        if kept(files) != want
    ]
    for lang in (*LANGUAGES, "rust", ""):
        langs = kept([LANGUAGES[lang][1][0] + "example"]) if lang in LANGUAGES else {lang} - {""}
        errors.extend(check_shortened(text, lang, langs or set()))
    synthetic = (
        'step "MATLAB: tests"\nmex_dir="target/mex"\n'
        'RMX_DIR="$mex_dir" octave --eval "run_tests"\n'
        'step "PHP: tests"\nprintf "php\\n"\n'
    )
    short, _ = shorten(synthetic, {"php"})
    if "octave" in short or 'step "PHP: tests"' not in short:
        errors.append("an environment-prefixed command escaped its language step")
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def check_shortened(text: str, lang: str, langs: set[str]) -> list[str]:
    """Check selected steps and shell syntax for one review scope."""
    short, left_out = shorten(text, langs)
    retained = [title for title, _ in gate_sections(text) if title not in left_out]
    checks = (
        (valid(short), "the shell cannot read the shorter gate"),
        (not any(language(title) in langs for title in left_out), "its own step is left out"),
        ("GATE GREEN (SCOPED)" in short, "the scoped success marker is missing"),
        (
            all(language(title) in {None, *langs} for title in retained),
            "an unrelated binding step remains",
        ),
        (
            any(title.startswith("Made files: user pages") for title in retained),
            "a repository check is missing",
        ),
        (
            lang != "rust" or not any(CORE.match(title) for title in left_out),
            "a Rust step is missing",
        ),
        (
            lang == "rust" or not any(CORE.match(title) for title in retained),
            "an unneeded Rust step remains",
        ),
        ("for part in tools/gate.d/" not in short, "the unfiltered gate-part loop remains"),
        (lang == "perl" or 'step "Perl: CPAN archive' not in short, "the Perl gate part remains"),
        (lang != "php" or 'step "PHP package tests"' in short, "its package test is missing"),
        (lang != "rust" or 'step "C library: smoke' not in short, "a C binding test remains"),
        ('step "Language gap files:' in short, "a gate-part repository check is missing"),
    )
    return [f"{lang}: {message}" for passed, message in checks if not passed]


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(GATE.read_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print("\n".join(f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
