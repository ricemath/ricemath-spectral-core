"""Make php/src/declarations.h from the C header of the C library."""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_spectral_core.h"
TARGET = ROOT / "php" / "src" / "declarations.h"
NOTE = "/* Made by tools/gen_php.py from capi/include/ricemath_spectral_core.h. Do not edit. */"
STRUCT = re.compile(r"typedef struct (\w+) \{(.*?)\} (\w+);", re.DOTALL)
PROTO = re.compile(r"^((?:int32_t|size_t) rm_spectralcore_\w+\(.*\));$", re.MULTILINE)


def declarations(text: str) -> str:
    """Return the declarations for FFI::cdef, with each type one time."""
    seen: set[str] = set()
    parts = [NOTE]
    for match in STRUCT.finditer(text):
        name = match.group(3)
        if name in seen:
            continue
        seen.add(name)
        body = "\n".join(line.rstrip() for line in match.group(2).strip().splitlines())
        parts.append(f"typedef struct {name} {{\n{body}\n}} {name};")
    parts.extend(f"{proto};" for proto in PROTO.findall(text))
    return "\n\n".join(parts) + "\n"


def main() -> int:
    """Write the file, or with --check compare it."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when the file is not current")
    args = parser.parse_args()
    text = declarations(HEADER.read_text(encoding="utf-8"))
    if args.check:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            sys.stderr.write("php/src/declarations.h is not current: run tools/gen_php.py\n")
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
