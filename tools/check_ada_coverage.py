#!/usr/bin/env python3
"""Fail when a public Rust function has no section in docs/ada.md and no reason.

The Rust names come from the `pub use` lines of src/lib.rs. Each name
becomes an Ada name (`next_fast_len` -> `Next_Fast_Len`). The Ada page must
have a `### Name` heading for it, or the name must be in EXCEPTIONS with a
reason.
"""
import re
import sys

EXCEPTIONS = {
    "rfftn_u": "the uncertainty form of Rfftn is open for a later row",
    "irfftn_u": "the uncertainty form of Irfftn is open for a later row",
}


def rust_names(text):
    names = set()
    pattern = r"^pub use [^{;]*\{([^}]*)\};|^pub use [\w:]+::(\w+);"
    for m in re.finditer(pattern, text, re.M | re.S):
        for n in re.split(r"[,\s]+", m.group(1) or m.group(2)):
            if n and n[0].islower():
                names.add(n)
    return names


def ada_heads(text):
    heads = set()
    for line in re.findall(r"^### (.+)$", text, re.M):
        heads.update(x.strip() for x in line.split(","))
    return heads


def main():
    with open("src/lib.rs", encoding="utf-8") as f:
        names = rust_names(f.read())
    with open("docs/ada.md", encoding="utf-8") as f:
        heads = ada_heads(f.read())
    missing = []
    for n in sorted(names):
        ada = "_".join(p.capitalize() for p in n.split("_"))
        if ada not in heads and n not in EXCEPTIONS:
            missing.append(n)
    for n in sorted(EXCEPTIONS):
        if n not in names:
            missing.append(n + " (stale exception)")
    if missing:
        print("Ada coverage: no section and no reason for: " + ", ".join(missing))
        return 1
    print("Ada coverage: ok (%d functions)" % len(names))
    return 0


if __name__ == "__main__":
    sys.exit(main())
