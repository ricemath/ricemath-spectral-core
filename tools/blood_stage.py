"""Stage private Blood math sources for replay without exporting helpers."""

import sys
from collections import Counter
from pathlib import Path


def main() -> None:
    """Compile the corpus identity into the disposable check program."""
    work, table = map(Path, sys.argv[1:])
    for source in (work / "spectral_core").glob("math_*.blood"):
        if source.name.endswith("_tests.blood"):
            continue
        text = source.read_text().replace(
            "namespace ricemath_spectral_core", "namespace check"
        )
        (work / "check" / source.name).write_text(text)
    counts = Counter()
    digest = 0
    for row in table.read_text().splitlines():
        key = row.rsplit("\t", 1)[0]
        if key.split("\t", 1)[0] not in {
            "atan",
            "atanf",
            "exp",
            "expf",
            "hypot",
            "hypotf",
            "log",
            "logf",
            "k_cos",
            "k_cosf",
            "k_sin",
            "k_sinf",
            "rem_pio2",
            "rem_pio2f",
            "rem_pio2_large",
            "cos",
            "cosf",
            "sincos",
            "sincosf",
        }:
            continue
        counts[key.split("\t", 1)[0]] += 1
        for byte in (key + "\n").encode():
            digest = (digest * 131 + byte) & ((1 << 64) - 1)
    if len(counts) != 19 or min(counts.values()) < 2000:
        message = f"math corpus is incomplete: {counts}"
        raise RuntimeError(message)
    # This is a compiled assertion about disposable test input, not a fixture.
    (work / "check/math_identity.blood").write_text(
        f"namespace check\npriv const math_rows: u64 = {sum(counts.values())}u64\n"
        f"priv const math_digest: u64 = {digest}u64\n"
    )
    print(f"Blood math corpus: {dict(counts)}")


if __name__ == "__main__":
    main()
