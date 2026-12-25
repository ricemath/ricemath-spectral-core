"""Fail when a language folder lacks a function of the C header.

The function names come from capi/include/*.h (no fixed count). Each language
folder is searched for the name, in its source files and not in README files
(only cobol/ may count its README). The names can differ between languages:
the rules are in RULES below. Exceptions are rows of docs/language-coverage.md.

Usage: check_language_functions.py [--root DIR] [--coverage FILE] [--only LANG]
       check_language_functions.py --self-test
"""
import argparse
import re
import shutil
import sys
import tempfile
from pathlib import Path

PREFIX = "rm_spectralcore_"
# Functions that a user does not call (size of a work buffer, status text, error kind, struct size).
NOT_CALLED = re.compile(r"(_scratch_len|^status_text$|^error_kind$|_struct_size$|^work_len$)")
# Endings of a name that a language can write as a word of its own.
UNCERTAINTY_WORDS = ("u", "propagate", "with", "withuncertainty", "uncertainty")
IGNORED_ENDINGS = ("detail",)
F32_WILDCARD = "*_f32"
# A language that has no own name for the uncertainty form but takes the standard
# uncertainties as an option of the plain function: the option word marks it.
UNC_OPTION = {"python": "stddev", "wasm": "stddev"}
BAD_REASONS = re.compile(r"not\s+written\s+yet|todo|tbd|later|open for|not yet", re.IGNORECASE)

# Source globs of each language folder (never a README, except for cobol).
SOURCES = {
    "go": ["go/*.go", "go/cgo/*.go"],
    "python": ["python/pyrmathspectralcore/*.py"],
    "wasm": ["wasm/js/index.js", "wasm/js/index.d.ts", "wasm/src/lib.rs"],
    "r": ["r/R/*.R", "r/src/*.c", "r/NAMESPACE"],
    "perl": ["perl/lib/**/*.pm"],
    "java": ["java/src/main/**/*.java"],
    "csharp": ["csharp/src/*.cs"],
    "ada": ["ada/src/*.ads"],
    "fortran": ["fortran/src/*.f90"],
    "matlab": ["matlab/generated/**/*.m", "matlab/src/*"],
    "excel": ["excel/src/*.ts", "excel/generated/functions.json"],
    "excel-xll": ["excel-xll/src/*.c", "excel-xll/src/*.h"],
    "cobol": ["cobol/copy/*.cpy", "cobol/include/*.h", "cobol/examples/*.cob", "cobol/README.md"],
}
# f32 policy: "same" = one name for both float widths (generic or overloaded);
# "suffix" = the 32-bit form has its own name; "none" = no 32-bit number type
# (one exception line `*_f32`).
F32 = {
    "go": "same", "python": "same", "wasm": "same", "r": "none", "perl": "suffix",
    "java": "same", "csharp": "same", "ada": "same", "fortran": "suffix",
    "matlab": "same", "excel": "none", "excel-xll": "none", "cobol": "suffix",
}


def norm(name: str) -> str:
    """Lower case and no `_`: `FftnU` and `fftn_u` are one word."""
    return name.replace("_", "").lower()


def header_functions(root: Path) -> list[str]:
    """Return the function names (no prefix) of the headers of capi/include/."""
    names: set[str] = set()
    for h in sorted((root / "capi/include").glob("*.h")):
        text = h.read_text(encoding="utf-8")
        names.update(re.findall(r"\b" + PREFIX + r"([a-z0-9_]+)\s*\(", text))
    return sorted(names)


def tokens(root: Path, lang: str) -> set[str]:
    """Return the normalized words of the source files of a language."""
    words: set[str] = set()
    for pattern in SOURCES[lang]:
        for f in sorted(root.glob(pattern)):
            if not f.is_file() or f.name.endswith(("_test.go", "Test.java")):
                continue
            for w in re.findall(r"[A-Za-z][A-Za-z0-9_]*", f.read_text(encoding="utf-8", errors="replace")):
                n = norm(w)
                words.add(n)
                if n.startswith(norm(PREFIX)):
                    words.add(n[len(norm(PREFIX)):])
    return words


def split_name(name: str) -> tuple[str, bool, bool]:
    """Split `fft_u_f32` into (`fft`, uncertainty, f32)."""
    f32 = name.endswith("_f32")
    if f32:
        name = name[:-4]
    unc = name.endswith("_u")
    if unc:
        name = name[:-2]
    return name, unc, f32


def candidates(name: str, lang: str) -> set[str]:
    """Return the normalized spellings that count as the function `name`."""
    base, unc, f32 = split_name(name)
    b = norm(base)
    forms = {b}
    if unc:
        forms = {b + w for w in UNCERTAINTY_WORDS}
    if f32 and F32[lang] == "suffix":
        forms = {f + s for f in forms for s in ("f32", "32", "float", "single")}
    out = forms.copy()
    for f in forms:
        out.update(f + e for e in IGNORED_ENDINGS)
    return out


def present(name: str, lang: str, words: set[str]) -> bool:
    """Tell whether the language has the function."""
    if name.endswith("_f32") and F32[lang] == "none":
        return False
    if lang in UNC_OPTION and split_name(name)[1]:
        base = norm(split_name(name)[0])
        return base in words and UNC_OPTION[lang] in words
    return bool(candidates(name, lang) & words)


def read_exceptions(path: Path) -> list[tuple[str, str, str]]:
    """Return the rows (language, function, other name or reason) of the table."""
    rows = []
    for line in path.read_text(encoding="utf-8").splitlines():
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if line.lstrip().startswith("|") and len(cells) == 3 and cells[0] not in ("language", "") and not set(cells[0]) <= {"-", ":"}:
            rows.append((cells[0], cells[1], cells[2]))
    return rows


def exception_errors(lang: str, funcs: list[str], mine: dict[str, str]) -> list[str]:
    """Return the errors of the exception rows of one language."""
    errors: list[str] = []
    for fn, why in mine.items():
        if BAD_REASONS.search(why):
            errors.append(f"{lang}: exception for {fn} has a bad reason: {why}")
        if not why:
            errors.append(f"{lang}: exception for {fn} has no reason")
        if fn == F32_WILDCARD:
            if F32[lang] != "none":
                errors.append(f"{lang}: exception {F32_WILDCARD} is not necessary (the language has a 32-bit type)")
        elif fn not in funcs:
            errors.append(f"{lang}: exception for {fn} names no function of the header")
    return errors


def lang_errors(lang: str, called: list[str], funcs: list[str], words: set[str], mine: dict[str, str]) -> tuple[list[str], int]:
    """Return (error lines, number of found functions) of one language."""
    errors = exception_errors(lang, funcs, mine)
    covered = 0
    for fn in called:
        wildcard = fn.endswith("_f32") and F32[lang] == "none" and F32_WILDCARD in mine
        if present(fn, lang, words):
            covered += 1
            if fn in mine:
                errors.append(f"{lang}: exception for {fn} is not necessary (the function is there)")
        elif fn not in mine and not wildcard:
            errors.append(f"{lang}: missing function {fn}")
    return errors, covered


def check(root: Path, coverage: Path, only: str | None = None) -> tuple[list[str], list[str]]:
    """Return (error lines, one report line for each language)."""
    errors: list[str] = []
    report: list[str] = []
    funcs = header_functions(root)
    if not funcs:
        return ["no function name found in capi/include/"], report
    called = [f for f in funcs if not NOT_CALLED.search(f)]
    rows = read_exceptions(coverage) if coverage.exists() else []
    if not coverage.exists():
        errors.append(f"{coverage} is missing")
    for lang in SOURCES:
        if only and lang != only:
            continue
        mine = {fn: why for (lg, fn, why) in rows if lg == lang}
        errs, covered = lang_errors(lang, called, funcs, tokens(root, lang), mine)
        errors.extend(errs)
        report.append(f"{lang}: {covered} of {len(called)} functions found, {len(mine)} exception line(s)")
    return errors, report


def remove_function(folder: Path, fn: str) -> None:
    """Replace each word that spells the function `fn` in the files of a folder."""
    target = norm(fn)
    names = (target, norm(PREFIX) + target)

    def repl(m: re.Match) -> str:
        return "removed_word" if norm(m.group(0)) in names else m.group(0)

    for f in folder.rglob("*"):
        if f.is_file():
            text = f.read_text(encoding="utf-8", errors="replace")
            f.write_text(re.sub(r"[A-Za-z][A-Za-z0-9_]*", repl, text), encoding="utf-8")


def self_test(root: Path, coverage: Path) -> int:
    """Remove one function from a copy of a folder; the check must name it."""
    cases = [("go", "hartley"), ("python", "polar"), ("perl", "next_fast_len")]
    for lang, fn in cases:
        with tempfile.TemporaryDirectory() as tmp:
            t = Path(tmp)
            shutil.copytree(root / "capi/include", t / "capi/include")
            shutil.copytree(root / lang, t / lang)
            remove_function(t / lang, fn)
            errs, _ = check(t, coverage, only=lang)
            if not any(e.startswith(f"{lang}: missing function {fn}") for e in errs):
                print(f"self-test FAILED: removing {fn} from {lang} was not found")
                return 1
    print(f"self-test ok ({len(cases)} cases)")
    return 0


def main() -> int:
    """Run the check; return the exit code."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    ap.add_argument("--coverage", default=None)
    ap.add_argument("--only", default=None)
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    root = Path(a.root)
    cov = Path(a.coverage) if a.coverage else root / "docs/language-coverage.md"
    if a.self_test:
        return self_test(root, cov)
    errors, report = check(root, cov, a.only)
    for line in report:
        print(line)
    for e in errors:
        print("ERROR " + e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
