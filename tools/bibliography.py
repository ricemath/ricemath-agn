"""Register of sources and methods for the public functions of the crate.

`--write` makes works.bib, docs/pages/bibliography.md, the `# References` part of each rustdoc,
the generated Sources block of docs/pages/functions.md and one README line.
`--check` fails, with the name and what to write, when the register and the code disagree, or
when a written file differs from what `--write` gives.
Standard library only. `--root DIR` selects another tree (the tests use a small sample).
"""
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read",
}
REF_HEAD = "/// # References"
SRC_BEGIN, SRC_END = "<!-- sources:begin -->", "<!-- sources:end -->"
README_BEGIN, README_END = "<!-- bibliography:begin -->", "<!-- bibliography:end -->"
DERIVED = ("derived", "definition")


class Tree:
    def __init__(self, root):
        self.root = Path(root)
        self.errors = []
        self.works = self.load("docs/bibliography/works.toml")
        self.funcs = self.load("docs/bibliography/functions.toml")
        self.gaps = self.pairs("docs/missing-citations.txt")
        self.first = {n for n, _ in self.pairs("docs/bibliography/first-gaps.txt")}
        self.public = self.scan_src()

    def err(self, msg):
        self.errors.append(msg)

    def load(self, rel):
        path = self.root / rel
        if not path.exists():
            self.err(f"{rel}: missing file; write it (see docs/bibliography/README.md)")
            return {}
        return tomllib.loads(path.read_text())

    def pairs(self, rel):
        path = self.root / rel
        out = []
        if not path.exists():
            self.err(f"{rel}: missing file; write one line `name<TAB>reason` for each function")
            return out
        for line in path.read_text().splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                out.append((name, reason))
        return out

    def scan_src(self):
        """Map each public function name to (file, line index, indent)."""
        found = {}
        for path in sorted((self.root / "src").rglob("*.rs")):
            lines = path.read_text().split("\n")
            owner = None
            for i, line in enumerate(lines):
                if line.startswith("}"):
                    owner = None
                m = re.match(r"impl(?:<[^>]*>)?\s+([A-Za-z_]\w*)[^{]*\{\s*$", line)
                if m and " for " not in line:
                    owner = m[1]
                m = re.match(r"( *)pub (?:const )?(?:unsafe )?fn\s+(\w+)", line)
                if not m:
                    continue
                indent = len(m[1])
                if indent == 0:
                    found[m[2]] = (path, i, 0)
                elif indent == 4 and owner:
                    found[f"{owner}::{m[2]}"] = (path, i, 4)
        return found

    def covered(self, name):
        """Entry that covers a function name, or None."""
        if name in self.funcs:
            return name
        if "::" in name:
            star = name.split("::")[0] + "::*"
            if star in self.funcs:
                return star
        return None

    def work_name(self, key):
        w = self.works.get(key, {})
        authors = w.get("authors", [])
        first = authors[0].split(",")[0] if authors else key
        tail = " et al." if len(authors) > 2 else (f" and {authors[1].split(',')[0]}" if len(authors) == 2 else "")
        return f"{first}{tail} {w.get('year', '')}".strip()

    def slug(self, heading):
        s = re.sub(r"[^\w\s-]", "", heading.strip().lower())
        return re.sub(r"\s", "-", s)

    def headings(self, rel):
        path = self.root / rel
        if not path.exists():
            return None
        return {self.slug(m[1]) for m in re.finditer(r"^#+\s+(.*)$", path.read_text(), re.MULTILINE)}

    def has_locator(self, ref):
        return ref.get("locator", "") not in ("", "missing")

    def complete(self, name, seen=()):
        e = self.funcs.get(name)
        if e is None or name in seen:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), seen + (name,))
        if kind in DERIVED:
            return bool(e.get("method")) and not e.get("open", False)
        return any(
            r.get("read") in ("direct", "via") and self.has_locator(r)
            for r in e.get("refs", [])
        )

    # ---- checks ----
    def check_logic(self):
        gap_names = [n for n, _ in self.gaps]
        for name, (path, _, _) in sorted(self.public.items()):
            if self.covered(name) is None and name not in gap_names:
                self.err(f"{name}: public function has no entry; add it to docs/bibliography/functions.toml or to docs/missing-citations.txt")
        for name, reason in self.gaps:
            if name not in self.public:
                self.err(f"{name}: gap name does not exist in src/; remove the line from docs/missing-citations.txt")
            if name not in self.first:
                self.err(f"{name}: gap name is not in docs/bibliography/first-gaps.txt; close the gap or write the entry (the list only gets shorter)")
            if not reason:
                self.err(f"{name}: gap line has no reason; write `name<TAB>reason`")
            if name in self.funcs and self.complete(name):
                self.err(f"{name}: function is complete; remove it from docs/missing-citations.txt")
        self.check_entries(gap_names)
        self.check_works()

    def check_exists(self, name):
        if name.endswith("::*"):
            if not any(p.startswith(name[:-1]) for p in self.public):
                self.err(f"{name}: type has no public function in src/; remove the entry")
        elif name not in self.public:
            self.err(f"{name}: name does not exist in src/; remove the entry or fix the name")

    def check_entries(self, gap_names):
        for name, e in sorted(self.funcs.items()):
            self.check_exists(name)
            if name not in gap_names and not self.complete(name):
                self.err(f"{name}: entry is not complete; add a ref with a locator and read direct or via, or write the name in docs/missing-citations.txt")
            kind = e.get("kind")
            if kind not in KINDS:
                self.err(f"{name}: kind `{kind}` is not one of {sorted(KINDS)}")
                continue
            if kind == "same-as":
                if e.get("of") not in self.funcs:
                    self.err(f"{name}: `of` must name an entry of the plain function")
                if e.get("refs"):
                    self.err(f"{name}: a same-as entry has no refs")
            else:
                self.check_method(name, e)
            for ref in e.get("refs", []):
                self.check_ref(name, ref)
            if kind in DERIVED and not e.get("method"):
                self.err(f"{name}: kind {kind} needs a method section; write `method`")

    def check_works(self):
        for key, w in sorted(self.works.items()):
            if w.get("kind") not in WORK_KINDS:
                self.err(f"works.toml [{key}]: kind must be one of {sorted(WORK_KINDS)}")
            for field in ("authors", "title", "year", "checked"):
                if field not in w:
                    self.err(f"works.toml [{key}]: missing `{field}`")

    def check_method(self, name, e):
        method = e.get("method", "")
        if not method:
            if e.get("kind") not in DERIVED:
                self.err(f"{name}: no `method`; write docs/methods/<module>.md#<heading>")
            return
        rel, _, frag = method.partition("#")
        heads = self.headings(rel)
        if heads is None:
            self.err(f"{name}: method file {rel} does not exist; write it")
        elif self.slug(frag) not in heads:
            self.err(f"{name}: heading #{frag} is missing in {rel}; write a section for it")

    def check_ref(self, name, ref):
        work = ref.get("work")
        if work not in self.works:
            self.err(f"{name}: ref names work `{work}` that is not in works.toml; add it")
        read = ref.get("read")
        if read not in READS:
            self.err(f"{name}: ref read `{read}` must be direct, via or none")
        if ref.get("role") not in ROLES:
            self.err(f"{name}: ref role `{ref.get('role')}` must be one of {sorted(ROLES)}")
        if read == "via" and ref.get("via") not in self.works:
            self.err(f"{name}: read via needs `via` = the key of the work that was read")
        if read in ("direct", "via") and not self.has_locator(ref):
            self.err(f"{name}: ref to {work} has read {read} but no locator; write the locator that was read")

    def check_specs(self):
        for spec in sorted((self.root / "spec" / "functions").glob("*.yaml")):
            text = spec.read_text()
            m = re.search(r"^work:\s*(\S+)", text, re.MULTILINE)
            if not m:
                continue
            key = m[1]
            if key not in self.works:
                self.err(f"{spec.name}: work `{key}` is not in works.toml")
                continue
            claim = re.search(r"read:\s*(direct|via|none)", text)
            name = spec.stem
            have = [r for r in self.funcs.get(name, {}).get("refs", []) if r.get("work") == key]
            top = max((RANK.get(r.get("read"), 0) for r in have), default=0)
            if claim and RANK[claim[1]] > top:
                self.err(f"{spec.name}: spec says read {claim[1]} for {key}; the register says less; fix the spec or the register")

    # ---- generated text ----
    def bib(self):
        out = []
        for key, w in sorted(self.works.items()):
            typ = {"paper": "article", "book": "book", "report": "techreport"}.get(w.get("kind"), "misc")
            out.append(f"@{typ}{{{key},")
            out.append("  author = {" + " and ".join(w.get("authors", [])) + "},")
            out.append("  title = {" + w.get("title", "") + "},")
            out.append(f"  year = {{{w.get('year', '')}}},")
            for src, dst in (("container", "journal"), ("volume", "volume"), ("issue", "number"),
                             ("pages", "pages"), ("publisher", "publisher"), ("edition", "edition"),
                             ("doi", "doi"), ("url", "url")):
                if src in w:
                    out.append(f"  {dst} = {{{w[src]}}},")
            out.append("}")
        return "\n".join(out)

    def users(self, key):
        out = []
        for name, e in sorted(self.funcs.items()):
            for r in e.get("refs", []):
                if r.get("work") == key:
                    out.append((name, r))
        return out

    def page(self):
        n = len(self.funcs)
        out = ["# Bibliography", "",
               "Written by `tools/bibliography.py --write`; do not edit by hand.",
               "Each work lists the functions that use it and what was read.",
               "A work that was not read stays `not read`, and its function stays in the gap list.", ""]
        for key, w in sorted(self.works.items()):
            out.append(f"## {self.work_name(key)}: {w.get('title', '')}")
            where = ", ".join(x for x in (w.get("container"), w.get("volume"), w.get("pages")) if x)
            out.append(f"- Key: `{key}`; kind: {w.get('kind')}" + (f"; {where}" if where else ""))
            if "doi" in w:
                out.append(f"- DOI: {w['doi']}")
            if "url" in w:
                out.append(f"- Address: {w['url']}")
            out.append(f"- Publication data checked: {w.get('checked')}")
            users = self.users(key)
            if not users:
                out.append("- Used by: no function in this part")
            for name, r in users:
                via = f" (through `{r['via']}`)" if r.get("read") == "via" else ""
                out.append(f"- `{name}`: {r.get('role')}, locator {r.get('locator')}; {READ_WORDS[r.get('read', 'none')]}{via}")
        out.append(f"Functions with an entry: {n}.")
        return "\n".join(out) + "\n"

    def sources_line(self, name):
        e = self.funcs[name]
        if e.get("kind") == "same-as":
            return f"- `{name}`: same method as `{e['of']}`."
        parts = [f"{self.work_name(r['work'])} ({r.get('locator')}; {READ_WORDS[r.get('read', 'none')]})"
                 for r in e.get("refs", [])]
        text = "; ".join(parts) if parts else "no published source"
        return f"- `{name}`: Sources: {text}. Method: `{e.get('method', 'none')}`."

    def sources_block(self):
        lines = [SRC_BEGIN, "", "## Sources and methods", "",
                 "Written by `tools/bibliography.py --write`. See [bibliography](bibliography.md).", ""]
        lines += [self.sources_line(n) for n in sorted(self.funcs)]
        lines += ["", SRC_END]
        return "\n".join(lines)

    def counts(self):
        total = len(self.public)
        gaps = len(self.gaps)
        return total, total - gaps, gaps

    def readme_block(self):
        total, done, gaps = self.counts()
        return (f"{README_BEGIN}\nSources: {done} of {total} public functions show a complete source and method; "
                f"{gaps} are listed in `docs/missing-citations.txt`. See [bibliography](docs/pages/bibliography.md).\n{README_END}")

    def doc_block(self, name, indent):
        e = self.funcs[name]
        pad = " " * indent
        out = [f"{pad}/// # References", f"{pad}///"]
        if e.get("kind") == "same-as":
            out.append(f"{pad}/// Same method and sources as `{e['of']}`.")
        else:
            if e.get("method"):
                out.append(f"{pad}/// Method: `{e['method']}`.")
            for r in e.get("refs", []):
                out.append(f"{pad}/// - {self.work_name(r['work'])}, {r.get('locator')} ({READ_WORDS[r.get('read', 'none')]}).")
            if not e.get("refs"):
                out.append(f"{pad}/// - No published source: {e.get('kind')}.")
        return out

    @staticmethod
    def old_doc(lines, idx):
        top = idx
        while top > 0 and lines[top - 1].lstrip().startswith("#["):
            top -= 1
        start = top
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        doc = lines[start:top]
        for j, d in enumerate(doc):
            if d.strip() == REF_HEAD:
                doc = doc[:j]
                break
        while doc and doc[-1].strip() == "///":
            doc.pop()
        return start, top, doc

    def rustdoc(self):
        """Return {path: new text} for each source file with a changed doc comment."""
        per_file = {}
        for name in self.funcs:
            if name in self.public:
                path, idx, indent = self.public[name]
                per_file.setdefault(path, []).append((idx, name, indent))
        result = {}
        for path, items in per_file.items():
            lines = path.read_text().split("\n")
            for idx, name, indent in sorted(items, reverse=True):
                start, top, doc = self.old_doc(lines, idx)
                if doc:
                    doc.append(" " * indent + "///")
                lines[start:top] = doc + self.doc_block(name, indent)
            result[path] = "\n".join(lines)
        return result

    def with_block(self, rel, begin, end, block):
        path = self.root / rel
        if not path.exists():
            return None
        text = path.read_text()
        if begin in text and end in text:
            head, _, rest = text.partition(begin)
            _, _, tail = rest.partition(end)
            return head + block + tail
        return text.rstrip("\n") + "\n\n" + block + "\n"

    def outputs(self):
        outs = {self.root / "docs/bibliography/works.bib": self.bib(),
                self.root / "docs/pages/bibliography.md": self.page()}
        for rel, b, e, block in (("docs/pages/functions.md", SRC_BEGIN, SRC_END, self.sources_block()),
                                 ("README.md", README_BEGIN, README_END, self.readme_block())):
            text = self.with_block(rel, b, e, block)
            if text is not None:
                outs[self.root / rel] = text
        outs.update(self.rustdoc())
        return outs


def main(argv):
    root = "."
    if "--root" in argv:
        root = argv[argv.index("--root") + 1]
    t = Tree(root)
    t.check_logic()
    t.check_specs()
    if "--write" in argv:
        for path, text in t.outputs().items():
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists() or path.read_text() != text:
                path.write_text(text)
        return 0
    if "--check" in argv:
        if not t.errors:
            for path, text in t.outputs().items():
                if not path.exists() or path.read_text() != text:
                    t.err(f"{path.relative_to(t.root)}: differs from the generated text; run `python3 -I tools/bibliography.py --write`")
        for msg in t.errors:
            print(f"bibliography: {msg}", file=sys.stderr)
        return 1 if t.errors else 0
    print("usage: bibliography.py --check | --write [--root DIR]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
