"""Check the spec files in spec/ against the public functions of the source.

Standard library only.

Run from anywhere: python3 -I tools/check_specs.py

It fails (exit 1) when
  - a `pub fn` that a user can call is in no spec,
  - a spec names a function that does not exist in its module,
  - a key of a spec is missing,
  - a `test` file of a validation entry does not exist.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULES = [
    "src/axes.rs",
    "src/complex.rs",
    "src/cosine.rs",
    "src/dft.rs",
    "src/fourier.rs",
    "src/mixed.rs",
    "src/realn.rs",
    "src/trig.rs",
    "src/uncertainty.rs",
]
KEYS = [
    "name",
    "module",
    "status",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
PUB_FN = re.compile(r"^\s*pub (?:const )?fn ([a-z_0-9]+)\b", re.MULTILINE)
# The test code of a source file is not public: it starts at a cfg(test) module.
TEST_MODULE = re.compile(r"^#\[cfg\(test\)\]\s*\nmod ", re.MULTILINE)


def public_functions(text: str) -> set[str]:
    """Return the names of the `pub fn` items outside a test module."""
    cut = TEST_MODULE.search(text)
    return set(PUB_FN.findall(text[: cut.start()] if cut else text))


def top_value(lines: list[str], key: str) -> str | None:
    """Return the text after `key:` on its own line, or None when the key is missing."""
    for line in lines:
        if line.startswith(key + ":"):
            return line[len(key) + 1 :].strip()
    return None


def list_items(lines: list[str], key: str) -> list[str]:
    """Return the items of a block list under a top-level key."""
    items, inside = [], False
    for line in lines:
        if line.startswith(key + ":"):
            inside = True
            continue
        if inside:
            m = re.match(r"^  - (.*)$", line)
            if m:
                items.append(m.group(1).strip().strip('"'))
            elif line and not line.startswith(" "):
                break
    return items


def check_spec(path: Path, faults: list[str], covered: set[tuple[str, str]]) -> None:
    """Check one spec file and add its functions to `covered`."""
    lines = path.read_text(encoding="utf-8").splitlines()
    for key in KEYS:
        if top_value(lines, key) is None:
            faults.append(f"{path.name}: key {key} is missing")
    module = (top_value(lines, "module") or "").strip('"')
    names = list_items(lines, "functions")
    if not names:
        faults.append(f"{path.name}: functions is empty")
    source = ROOT / module
    known = public_functions(source.read_text(encoding="utf-8")) if source.is_file() else set()
    if not source.is_file():
        faults.append(f"{path.name}: module {module} does not exist")
    faults.extend(
        f"{path.name}: function {fn} does not exist in {module}" for fn in names if fn not in known
    )
    covered.update((module, fn) for fn in names)
    for line in lines:
        m = re.match(r"^\s+test:\s*(.*)$", line)
        if m:
            test = m.group(1).strip().strip('"').split("::")[0]
            if not (ROOT / test).is_file():
                faults.append(f"{path.name}: test file {test} does not exist")


def main() -> int:
    """Run all checks; return 1 when one fails."""
    faults: list[str] = []
    covered: set[tuple[str, str]] = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    if not specs:
        faults.append("spec/: no spec file")
    for path in specs:
        check_spec(path, faults, covered)
    for module in MODULES:
        text = (ROOT / module).read_text(encoding="utf-8")
        faults.extend(
            f"{module}: pub fn {fn} is in no spec"
            for fn in sorted(public_functions(text))
            if (module, fn) not in covered
        )
    for fault in faults:
        print("FAILED: " + fault, file=sys.stderr)
    if faults:
        return 1
    print(f"check_specs: {len(specs)} specs, {len(covered)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
