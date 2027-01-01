"""Fail when a public Rust function has no section in docs/ada.md and no reason.

The Rust names come from the `pub use` lines of src/lib.rs. Each name
becomes an Ada name (`next_fast_len` -> `Next_Fast_Len`). The Ada page must
have a `### Name` heading for it, or a checked reason for a deferred form.
"""
import re
import sys
from pathlib import Path

EXCEPTIONS: dict[str, str] = {}


def rust_names(text: str, generated: set[str] | None = None) -> set[str]:
    """Return the public lower-case names re-exported by lib.rs."""
    names = set()
    pattern = r"^pub use [^{;]*\{([^}]*)\};|^pub use [\w:]+::(\w+);"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        for n in re.split(r"[,\s]+", m.group(1) or m.group(2)):
            if n and n[0].islower():
                names.add(n)
    return names - (generated or set())


def ada_heads(text: str) -> set[str]:
    """Return the names of the `###` headings of the Ada page."""
    heads = set()
    for line in re.findall(r"^### (.+)$", text, re.MULTILINE):
        heads.update(x.strip() for x in line.split(","))
    return heads


def uncertainty_deferrals(
    text: str, names: set[str], declarations: set[str],
) -> tuple[set[str], list[str]]:
    """Accept only absent uncertainty forms whose plain function is declared in Ada."""
    title = "## Forms with uncertainty that are not in this language yet\n"
    if title not in text:
        return set(), []
    section = text.split(title, 1)[1].split("\n## ", 1)[0]
    deferred: set[str] = set()
    faults = []
    for name, reason in re.findall(r"^\| `(\w+)` \| ([^|]+) \|$", section, re.MULTILINE):
        plain = re.sub(r"_(u|propagate)$", "", name)
        if (name not in names or plain == name or plain not in names
                or plain not in declarations or name in declarations or not reason.strip()):
            faults.append(name + " (invalid uncertainty deferral)")
        else:
            deferred.add(name)
    return deferred, faults


def main() -> int:
    """Compare the Rust list with the Ada page; return the exit code."""
    generated = {
        name
        for path in Path("src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+(?:_f32|_ratio))\b", path.read_text(), re.MULTILINE)
    }
    names = rust_names(Path("src/lib.rs").read_text(encoding="utf-8"), generated)
    text = Path("docs/ada.md").read_text(encoding="utf-8")
    heads = ada_heads(text)
    declarations = {
        name.lower()
        for path in Path("ada/src").glob("*.ads")
        for name in re.findall(r"\b(?:procedure|function)\s+(\w+)", path.read_text(), re.IGNORECASE)
    }
    deferred, faults = uncertainty_deferrals(text, names, declarations)
    missing = [
        n
        for n in sorted(names)
        if "_".join(p.capitalize() for p in n.split("_")) not in heads
        and n not in EXCEPTIONS and n not in deferred
    ]
    missing.extend(faults)
    missing.extend(n + " (stale exception)" for n in sorted(EXCEPTIONS) if n not in names)
    if missing:
        print("Ada coverage: no section and no reason for: " + ", ".join(missing))
        return 1
    print(f"Ada coverage: ok ({len(names)} functions)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
