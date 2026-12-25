#!/usr/bin/env python3
"""Bibliography register: --check fails when it is wrong, --write makes the generated files.

Standard library only. Run from anywhere: python3 -I tools/bibliography.py --check
The form of the register is in docs/bibliography/README.md.
"""
import argparse
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
RANK = {"none": 0, "via": 1, "direct": 2}
FN_RE = re.compile(r"^(\s*)pub (?:const )?(?:unsafe )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
GAP_WORDS = {
    "none": "not read",
    "via": "read through another work",
    "direct": "read",
}
START = "<!-- bibliography:start -->"
END = "<!-- bibliography:end -->"


def slug(heading):
    """The anchor of a heading, as GitHub makes it."""
    text = re.sub(r"[^\w\s-]", "", heading.strip().lower())
    return re.sub(r"\s", "-", text)


def load_toml(path):
    if not path.exists():
        return {}
    with path.open("rb") as f:
        return tomllib.load(f)


def load_gaps(path):
    gaps = {}
    if path.exists():
        for line in path.read_text().splitlines():
            if line.strip() and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                gaps[name.strip()] = reason.strip()
    return gaps


def scan_src(root):
    """Public functions of src/: name -> (file, line index)."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        owner = None
        for i, line in enumerate(path.read_text().splitlines()):
            if line.startswith("}"):
                owner = None
            m = IMPL_RE.match(line)
            if m and " for " not in line.split("{")[0]:
                owner = m.group(1)
            m = FN_RE.match(line)
            if m:
                name = f"{owner}::{m.group(2)}" if m.group(1) and owner else m.group(2)
                found[name] = (path, i)
    return found


def methods_headings(root):
    heads = {}
    for path in sorted((root / "docs" / "methods").glob("*.md")):
        rel = path.relative_to(root).as_posix()
        heads[rel] = {slug(m.group(1)) for m in re.finditer(r"^#+\s+(.*)$", path.read_text(), re.MULTILINE)}
    return heads


class Register:
    def __init__(self, root) -> None:
        self.root = root
        b = root / "docs" / "bibliography"
        self.works = load_toml(b / "works.toml")
        self.funcs = load_toml(b / "functions.toml")
        self.gaps = load_gaps(root / "docs" / "missing-citations.txt")
        self.first = load_gaps(b / "first-gaps.txt")
        self.src = scan_src(root)
        self.heads = methods_headings(root)

    def method_ok(self, name):
        method = self.funcs[name].get("method", "")
        path, _, anchor = method.partition("#")
        return bool(anchor) and anchor in self.heads.get(path, set())

    def complete(self, name, seen=()):
        e = self.funcs.get(name)
        if e is None or name in seen:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), (*seen, name))
        if kind in ("definition", "derived"):
            return self.method_ok(name)
        return any(
            r.get("work") in self.works
            and r.get("locator", "") not in ("", "missing")
            and r.get("read") in ("direct", "via")
            and (r.get("read") != "via" or r.get("via") in self.works)
            for r in e.get("refs", [])
        )

    def known(self, name):
        if name in self.src:
            return True
        return name.endswith("::*") and any(s.startswith(name[:-1]) for s in self.src)

    def work_read(self, key):
        best = "none"
        for e in self.funcs.values():
            for r in e.get("refs", []):
                if r.get("work") == key and RANK.get(r.get("read"), 0) > RANK[best]:
                    best = r["read"]
        return best


def _missing_entries(reg):
    wild = [n[:-1] for n in reg.funcs if n.endswith("::*")]
    return [
        f'{name}: public function has no entry; add ["{name}"] to docs/bibliography/functions.toml '
        "or a line `name<TAB>reason` to docs/missing-citations.txt"
        for name in sorted(reg.src)
        if name not in reg.funcs and name not in reg.gaps and not any(name.startswith(w) for w in wild)
    ]


def _ref_errors(reg, name, r):
    work = r.get("work")
    read = r.get("read")
    errs = []
    if work not in reg.works:
        errs.append(f"{name}: ref names work {work!r}, which is not in works.toml")
    if read not in READS:
        errs.append(f"{name}: ref to {work!r} needs read = direct, via or none")
    if read == "via" and r.get("via") not in reg.works:
        errs.append(f"{name}: ref to {work!r} has read = via; write `via` = the key of the work that was read")
    if read in ("direct", "via") and r.get("locator", "") in ("", "missing"):
        errs.append(f"{name}: ref to {work!r} is read {read} but has no locator; write the page, "
                    "section or equation")
    return errs


def _entry_errors(reg, name):
    e = reg.funcs[name]
    errs = []
    if not reg.known(name):
        errs.append(f"{name}: no such public function in src/; remove or rename the entry")
    if e.get("kind") not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") == "same-as":
        if e.get("of") not in reg.funcs:
            errs.append(f"{name}: same-as needs `of` = the name of a function with an entry")
    elif not reg.method_ok(name):
        errs.append(f'{name}: method heading missing; write `method = "docs/methods/<module>.md#<heading>"` '
                    "and add that heading")
    for r in e.get("refs", []):
        errs += _ref_errors(reg, name, r)
    return errs


def _gap_errors(reg, name):
    errs = []
    if not reg.known(name):
        errs.append(f"{name}: gap name does not exist in src/")
    if name not in reg.first:
        errs.append(f"{name}: gap name is not in docs/bibliography/first-gaps.txt; the gap list only gets shorter")
    if reg.complete(name):
        errs.append(f"{name}: function is complete; remove it from docs/missing-citations.txt")
    return errs


def _work_errors(key, w):
    errs = []
    if w.get("kind") not in WORK_KINDS:
        errs.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
    errs += [f"work {key}: field {f} is missing" for f in ("authors", "title", "year", "checked") if f not in w]
    return errs


def check_register(reg):
    errs = _missing_entries(reg)
    for name in sorted(reg.funcs):
        errs += _entry_errors(reg, name)
    for name in sorted(reg.gaps):
        errs += _gap_errors(reg, name)
    errs += [
        f"{name}: function is not complete; write its source and locator or add it to "
        "docs/missing-citations.txt with a reason"
        for name in sorted(reg.funcs)
        if name in reg.src and not reg.complete(name) and name not in reg.gaps
    ]
    for key, w in sorted(reg.works.items()):
        errs += _work_errors(key, w)
    return errs + check_specs(reg)


def check_specs(reg):
    """A spec citation with `work: <key>` may not say more than the register."""
    errs = []
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        work = None
        for line in path.read_text().splitlines():
            s = line.strip().lstrip("- ").strip()
            if s.startswith("source:"):
                work = None
            m = re.match(r'work:\s*"?([\w.-]+)"?', s)
            if m:
                work = m.group(1)
                if work not in reg.works:
                    errs.append(f"{path.name}: citation names work {work!r}, which is not in works.toml")
                    work = None
            m = re.match(r'read:\s*"?(\w+)', s)
            if m and work and RANK.get(m.group(1), 0) > RANK[reg.work_read(work)]:
                errs.append(f"{path.name}: citation of {work} says read {m.group(1)}, more than the register")
    return errs


def citation(key, w):
    authors = "; ".join(w.get("authors", []))
    parts = [f"{authors} ({w.get('year', '')}). {w.get('title', '')}."]
    where = ", ".join(str(w[k]) for k in ("container", "publisher") if k in w)
    if where:
        parts.append(where + (f" {w['volume']}" if "volume" in w else "")
                     + (f"({w['issue']})" if "issue" in w else "")
                     + (f", {w['pages']}" if "pages" in w else "") + ".")
    if "doi" in w:
        parts.append(f"doi:{w['doi']}.")
    if "url" in w:
        parts.append(str(w["url"]))
    return " ".join(parts)


def bib(reg):
    kinds = {"paper": "article", "book": "book", "report": "techreport"}
    out = []
    for key, w in sorted(reg.works.items()):
        f = [("author", " and ".join(w.get("authors", []))), ("title", w.get("title", "")),
             ("year", w.get("year", ""))]
        for src, dst in (("container", "journal"), ("volume", "volume"), ("issue", "number"), ("pages", "pages"),
                         ("publisher", "publisher"), ("edition", "edition"), ("doi", "doi"), ("url", "url")):
            if src in w:
                f.append((dst, w[src]))
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in f)
        out.append(f"@{kinds.get(w.get('kind'), 'misc')}{{{key},\n{body}\n}}\n")
    return "\n".join(out)


def users(reg, key):
    return sorted(n for n, e in reg.funcs.items() if any(r.get("work") == key for r in e.get("refs", [])))


def page(reg):
    out = ["# Bibliography", "", ("Each work, the functions that use it and its read state. "
           'A work that nobody read has the state "not read"; its functions stay in the gap list '
           "unless a full derivation closes them."), ""]
    for key, w in sorted(reg.works.items()):
        out += [f"## {key}", "", citation(key, w), "", f"Publication data checked: {w.get('checked', 'no')}.", "",
                f"Read state: {GAP_WORDS[reg.work_read(key)]}.", ""]
        names = users(reg, key)
        out += ["Functions: " + (", ".join(f"`{n}`" for n in names) if names else "none") + ".", ""]
    out += ["## Gaps", "", "A function in this list does not yet show a source that was read.", ""]
    out += [f"- `{n}`: {r}" for n, r in sorted(reg.gaps.items())] or ["- none"]
    return "\n".join(out) + "\n"


def sources_text(reg, name):
    e = reg.funcs.get(name)
    if e is None:
        return f"in the gap list: {reg.gaps.get(name, '')}"
    bits = []
    if e.get("kind") == "same-as":
        bits.append(f"same as `{e.get('of')}`")
    else:
        bits.append(f"method in {e.get('method')}")
    for r in e.get("refs", []):
        bits.append(f"{r.get('work')} ({GAP_WORDS.get(r.get('read'), '?')}, {r.get('role', '?')})")
    if name in reg.gaps:
        bits.append(f"in the gap list: {reg.gaps[name]}")
    return "; ".join(bits)


def rustdoc_block(reg, name):
    lines = ["/// # References", "///"]
    for part in sources_text(reg, name).split("; "):
        lines.append("/// " + re.sub(r"(?<!`)\b[\w/.#-]*_[\w/.#-]*\b(?!`)", lambda m: f"`{m.group(0)}`", part))
    return lines


def rewrite_rs(reg, path, entries):
    """Return the text of one source file with a References block in the doc comment of each function."""
    lines = path.read_text().splitlines()
    for name, i in sorted(entries, key=lambda t: -t[1]):
        top = i
        while top > 0 and re.match(r"\s*(///|#\[)", lines[top - 1]):
            top -= 1
        indent = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
        docs_end = top
        while docs_end < i and lines[docs_end].lstrip().startswith("///"):
            docs_end += 1
        start = next((j for j in range(top, docs_end) if lines[j].strip() == "/// # References"), None)
        if start is not None:
            del lines[start:docs_end]
            docs_end = start
        if docs_end > top and lines[docs_end - 1].strip() == "///":
            del lines[docs_end - 1]
            docs_end -= 1
        block = [indent + b for b in (["///"] if docs_end > top else []) + rustdoc_block(reg, name)]
        if docs_end == top:
            block = [indent + b for b in rustdoc_block(reg, name)]
        lines[docs_end:docs_end] = block
    return "\n".join(lines) + "\n"


def rewrite_functions_page(reg, text):
    lines = text.splitlines()
    out, i = [], 0
    while i < len(lines):
        out.append(lines[i])
        m = re.match(r"### (\S+)\s*$", lines[i])
        i += 1
        if not m:
            continue
        j = i
        while j < len(lines) and not lines[j].startswith("#"):
            j += 1
        body = [ln for ln in lines[i:j] if not ln.startswith("**Sources:**")]
        while body and not body[-1].strip():
            body.pop()
        name = m.group(1)
        if name in reg.funcs or name in reg.gaps:
            body += ["", f"**Sources:** {sources_text(reg, name)}."]
        out += [*body, ""]
        i = j
    return "\n".join(out).rstrip("\n") + "\n"


def readme_text(reg, text):
    total = sum(1 for n in reg.src)
    done = sum(1 for n in reg.src if reg.complete(n))
    line = (f"{START}\nSources: {done} of {total} public functions show a complete source and method; "
            f"{len(reg.gaps)} stay in the gap list. See [the bibliography](docs/pages/bibliography.md).\n{END}")
    if START in text and END in text:
        return re.sub(re.escape(START) + r".*?" + re.escape(END), lambda _: line, text, flags=re.DOTALL)
    return text.rstrip("\n") + "\n\n" + line + "\n"


def expected(reg):
    """Every generated file: relative path -> text."""
    root = reg.root
    files = {"docs/bibliography/works.bib": bib(reg), "docs/pages/bibliography.md": page(reg)}
    by_file = {}
    for name, (path, i) in reg.src.items():
        if name in reg.funcs or name in reg.gaps:
            by_file.setdefault(path, []).append((name, i))
    for path, entries in by_file.items():
        files[path.relative_to(root).as_posix()] = rewrite_rs(reg, path, entries)
    fp = root / "docs" / "pages" / "functions.md"
    if fp.exists():
        files["docs/pages/functions.md"] = rewrite_functions_page(reg, fp.read_text())
    rp = root / "README.md"
    files["README.md"] = readme_text(reg, rp.read_text() if rp.exists() else "# README\n")
    return files


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = ap.parse_args()
    reg = Register(Path(args.root))
    files = expected(reg)
    if args.write:
        for rel, text in files.items():
            (reg.root / rel).parent.mkdir(parents=True, exist_ok=True)
            (reg.root / rel).write_text(text)
        print(f"bibliography: wrote {len(files)} files")
        return 0
    errs = check_register(reg)
    for rel, text in sorted(files.items()):
        p = reg.root / rel
        if not p.exists() or p.read_text() != text:
            errs.append(f"{rel}: differs from the generated text; run python3 -I tools/bibliography.py --write")
    for e in errs:
        print("bibliography: " + e, file=sys.stderr)
    if errs:
        return 1
    print("bibliography: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
