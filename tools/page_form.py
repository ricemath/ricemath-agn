"""The language line and the footer of a user page (used by the page generators and by tools/apply_page_form.py)."""

import pathlib

B = "https://github.com/ricemath/ricemath-agn/blob/main/"
ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
# name, page when the folder exists, folder, anchor
LANGS = (
    ("Rust", "README.md", ".", "rust"),
    ("Go", "go/README.md", "go", "go"),
    ("Python", "python/README.md", "python", "python"),
    ("JavaScript and TypeScript", "wasm/js/README.md", "wasm", "js"),
    ("C", "docs/c-api.md", "capi", "c"),
    ("R", "r/README.md", "r", "r"),
    ("Perl", "perl/README.md", "perl", "perl"),
    ("Java", "java/README.md", "java", "java"),
    ("Ada", "ada/README.md", "ada", "ada"),
    ("Kotlin", "kotlin/README.md", "kotlin", "kotlin"),
    ("Fortran", "fortran/README.md", "fortran", "fortran"),
    ("COBOL", "cobol/README.md", "cobol", "cobol"),
    ("MATLAB and Octave", "matlab/README.md", "matlab", "matlab"),
    ("C# and .NET", "csharp/README.md", "csharp", "csharp"),
    ("Excel", "excel/README.md", "excel", "excel"),
    ("PHP", "php/README.md", "php", "php"),
    ("Swift", "swift/README.md", "swift", "swift"),
    ("Visual Basic", "vb/README.md", "vb", "vb"),
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n" + MARK + "\n"
)


def exists(folder: str) -> bool:
    """Say whether the folder of a language is in the repository."""
    return folder in (".", "capi") and True or (ROOT / folder).is_dir()


def languages_line() -> str:
    """Return the one-line language list."""
    parts = []
    for name, page, folder, anchor in LANGS:
        if exists(folder):
            parts.append(f"[{name}]({B}{page})")
        else:
            parts.append(f"[{name} (under construction)]({B}docs/pages/under-construction.md#{anchor})")
    return "**Languages:** " + " | ".join(parts)


def form(text: str) -> str:
    """Return the page with one language line below the title and the footer at the end."""
    text = text.split("\n---\n**[justanyone.com]")[0].rstrip("\n") + "\n"
    out = [ln for ln in text.split("\n") if not ln.startswith("**Languages:**")]
    for i, ln in enumerate(out):
        if ln.startswith("# "):
            out[i + 1:i + 1] = ["", languages_line()]
            if i + 3 < len(out) and out[i + 3] != "":
                out.insert(i + 3, "")
            break
    return "\n".join(out).rstrip("\n") + "\n\n" + FOOTER
