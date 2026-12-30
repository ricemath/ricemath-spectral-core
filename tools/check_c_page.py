"""Compile and run each complete C program of docs/c-api.md and compare its output.

Usage: check_c_page.py LIBRARY_FILE
A complete program is a `c` block with `int main`; the `text` block after it is its output.
The program is built with cc -std=c99 -Wall -Wextra -Werror -pedantic, linked with the library.
"""

import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"```c\n(.*?)```\n+(?:Output:\n+```text\n(.*?)```)?", re.DOTALL)


def main() -> None:
    """Check each program of the page."""
    library = Path(sys.argv[1]).resolve()
    page = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    programs = [(c, out) for c, out in BLOCK.findall(page) if "int main" in c]
    if not programs:
        sys.exit("docs/c-api.md has no complete C program")
    errors = []
    with tempfile.TemporaryDirectory() as tmp:
        for number, (code, expected) in enumerate(programs, 1):
            source, binary = Path(tmp) / f"p{number}.c", Path(tmp) / f"p{number}"
            source.write_text(code, encoding="utf-8")
            env = os.environ | {"RM_SOURCE": str(source)} | {"RM_BINARY": str(binary)}
            env |= {"RM_LIBRARY": str(library), "RM_INCLUDE": str(ROOT / "capi/include")}
            built = subprocess.run(
                [
                    "/bin/sh",
                    "-c",
                    (
                        "exec cc -std=c99 -Wall -Wextra -Werror -pedantic"
                        ' -I "$RM_INCLUDE" "$RM_SOURCE" "$RM_LIBRARY"'
                        ' -ldl -lpthread -lm -o "$RM_BINARY"'
                    ),
                ],
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            if built.returncode:
                errors.append(f"program {number}: does not compile:\n{built.stderr}")
                continue
            ran = subprocess.run(
                ["/bin/sh", "-c", 'exec "$RM_BINARY"'],
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            if ran.returncode:
                errors.append(f"program {number}: exit code {ran.returncode}")
            elif ran.stdout != expected:
                message = f"program {number}: output differs:\n{ran.stdout}\n---\n{expected}"
                errors.append(message)
    if errors:
        sys.exit("\n".join(errors))
    print(f"c page: good, {len(programs)} program(s)")


if __name__ == "__main__":
    main()
