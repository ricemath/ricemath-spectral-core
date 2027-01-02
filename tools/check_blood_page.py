"""Checks of the Blood user page.

Usage: check_blood_page.py names | page EXAMPLE_OUTPUT | --self-test
names: each public function of src/ is a public function of blood/spectral_core/, or is named in
       the line `Not in this language:` of blood/README.md (a name, or an ending such as `_ratio`).
page:  the code block of blood/README.md is blood/example/example.blood, and the text block after
       `Output:` is the file EXAMPLE_OUTPUT (the output of the built example).
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "Not in this language:"


def rust_names(lib: str) -> set[str]:
    """Return the public function names that src/lib.rs re-exports."""
    names: set[str] = set()
    for m in re.finditer(r"pub use [\w:]+::\{([^}]*)\};", lib, re.DOTALL):
        names |= {n.strip() for n in m[1].split(",") if n.strip()}
    return {n for n in names if n[0].islower()}


def blood_names(root: Path) -> set[str]:
    """Return the public function names of the Blood package."""
    found: set[str] = set()
    for path in (root / "blood/spectral_core").glob("*.blood"):
        if "_tests" not in path.name and not path.name.startswith("math_"):
            found |= set(re.findall(r"(?m)^pub fn (\w+)[(<]", path.read_text(encoding="utf-8")))
    return found


def missing(rust: set[str], blood: set[str], page: str) -> list[str]:
    """Return the Rust names that are in neither the package nor the page line."""
    line = next((ln for ln in page.splitlines() if MARK in ln), "")
    words = set(re.findall(r"`(\w+)`", line.split(MARK, 1)[-1]))
    endings = tuple(w for w in words if w.startswith("_"))
    named = {w for w in words if not w.startswith("_")}
    return sorted(n for n in rust - blood - named if not n.endswith(endings or ("\0",)))


def names() -> list[str]:
    """Check the names of src/ against blood/."""
    page = (ROOT / "blood/README.md").read_text(encoding="utf-8")
    lib = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    return [f"public function {n} is not in blood/spectral_core/ and not in `{MARK}`"
            for n in missing(rust_names(lib), blood_names(ROOT), page)]


def blocks(page: str) -> tuple[str, str]:
    """Return the code of the example and its output from the page."""
    pattern = r"## Example\n.*?```blood\n(.*?)\n```\n\nOutput:\n\n```text\n(.*?)\n```"
    code = re.search(pattern, page, re.DOTALL)
    if not code:
        return "", ""
    return code[1], code[2]


def page(output: Path) -> list[str]:
    """Check the code and the output of the example against the page."""
    text = (ROOT / "blood/README.md").read_text(encoding="utf-8")
    code, shown = blocks(text)
    out = []
    if code.strip() != (ROOT / "blood/example/example.blood").read_text(encoding="utf-8").strip():
        out.append("blood/README.md: the example code differs from blood/example/example.blood")
    if shown.strip() != output.read_text(encoding="utf-8").strip():
        out.append("blood/README.md: the example output differs from the output of the program")
    return out


def self_test() -> None:
    """Check the rules with small texts."""
    line = f"{MARK} `polar`, the forms with the endings `_ratio`."
    assert not missing({"fft", "polar", "x_ratio"}, {"fft"}, line)
    assert missing({"fft", "other"}, {"fft"}, line) == ["other"]
    assert rust_names("pub use a::{fft, Complex, polar};") == {"fft", "polar"}
    assert blocks("## Example\n\n```blood\na\n```\n\nOutput:\n\n```text\nb\n```\n") == ("a", "b")
    print("check_blood_page self-test: ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        sys.exit(0)
    if sys.argv[1:] == ["names"]:
        problems = names()
    elif sys.argv[1:2] == ["page"]:
        problems = page(Path(sys.argv[-1]))
    else:
        problems = ["usage"]
    if problems:
        sys.exit("\n".join(problems))
    print("blood page: ok")
