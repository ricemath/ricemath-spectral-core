"""Write tests/sverif/generated/fresh_points.tsv: oracle points that tests/fixtures/ does not hold.

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The values come from the oracle of tools/oracle/gen_fixtures.py (mpmath, 40 digits), never from
the crate. With --upstream-src PATH, numpy and scipy are imported from PATH (route X) and their
values fill the upstream column. Without it the column holds `-`.
Columns: function, args, value, upstream, scale. Values have 17 significant digits.
"""

import argparse
import datetime
import importlib.util
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FIXTURES = ROOT / "tests" / "fixtures" / "values.tsv"


def load_oracle():
    """Import the oracle module of the crate without changing it."""
    spec = importlib.util.spec_from_file_location(
        "gen_fixtures", ROOT / "tools/oracle/gen_fixtures.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


G = load_oracle()
mp = G.mp


def f32(v: float) -> float:
    """Round to f32."""
    return struct.unpack("f", struct.pack("f", v))[0]


def num(v: float) -> str:
    """Give 17 significant digits."""
    return f"{float(v):.16e}"


def nums(values) -> str:
    """Give a list with commas."""
    return ",".join(num(v) for v in values)


def fixture_inputs() -> set:
    """Give the inputs of every fixture row, rounded to f64 and to f32."""
    seen = set()
    for line in FIXTURES.read_text(encoding="utf-8").splitlines()[2:]:
        c = line.split("\t")
        seen.add((c[0], c[1]))
        parts = []
        for a in c[1].split(";"):
            try:
                parts.append(",".join(num(f32(float(t))) for t in a.split(",") if t))
            except ValueError:
                parts.append(a)
        seen.add((c[0], ";".join(parts)))
    return seen


def upstream_modules(path):
    """Import numpy and scipy from PATH, or give None."""
    if path is None:
        return None
    sys.path.insert(0, path)
    try:
        import numpy
        import scipy.fft
    except ImportError:
        print(
            "MISSING TOOL: numpy or scipy not found in --upstream-src", file=sys.stderr
        )
        return None
    return numpy, scipy.fft


class Rows:
    """Collect output rows and refuse an input that a fixture holds."""

    def __init__(self, up) -> None:
        """Keep the upstream handle."""
        self.up = up
        self.rows = []
        self.seen = fixture_inputs()

    def add(self, name, args, value, upstream, scale):
        """Add one row."""
        text = ";".join(args)
        assert (name, text) not in self.seen, (name, text)
        self.rows.append(f"{name}\t{text}\t{value}\t{upstream}\t{scale}")


def pair_text(x):
    """Give real and imaginary parts one after the other."""
    return nums([p for v in x for p in (v.real, v.imag)])


def norm_scale(n, norm, sign):
    """Give the factor of a normalisation mode."""
    if norm == "ortho":
        return 1 / mp.sqrt(n)
    return mp.mpf(1) / n if (norm == "forward") == (sign == -1) else mp.mpf(1)


def dft_rows(rows):
    """Lengths: inside the range, next to 1, a prime near 100, and each side of the Bluestein change."""
    up = rows.up
    for n in (6, 9, 10, 11, 13, 25, 31, 49, 97, 100, 101):
        x = G.sample(n, 1000 + n)
        exact = [mp.mpc(v) for v in x]
        for direction, sign in (("forward", -1), ("inverse", 1)):
            out = G.dft(exact, sign)
            for norm in ("backward", "ortho", "forward"):
                c = norm_scale(n, norm, sign)
                theirs = "-"
                if up:
                    r = (up[1].fft if sign == -1 else up[1].ifft)(
                        up[0].array(x), norm=norm
                    )
                    theirs = pair_text(r)
                rows.add(
                    "dft",
                    [direction, norm, pair_text(x)],
                    pair_text([v * c for v in out]),
                    theirs,
                    G.total(x),
                )
        half = G.dft([mp.mpc(v.real) for v in x], -1)[: n // 2 + 1]
        theirs = pair_text(up[1].rfft(up[0].array([v.real for v in x]))) if up else "-"
        rows.add(
            "rfft", [nums([v.real for v in x])], pair_text(half), theirs, G.total(x)
        )


def real_rows(rows):
    """Real transforms of every kind."""
    up = rows.up
    for n in (2, 3, 5, 6, 9, 10, 17, 31):
        x = [v.real for v in G.sample(n, 2000 + n)]
        for kind in G.KINDS:
            out = G.real_kind([mp.mpf(v) for v in x], kind)
            theirs = "-"
            if up:
                fn = up[1].dct if kind.startswith("dct") else up[1].dst
                theirs = nums(fn(up[0].array(x), type=int(kind[3])))
            rows.add(
                "real_transform",
                [kind, nums(x)],
                nums(out),
                theirs,
                G.total([complex(v) for v in x]),
            )


def axes_rows(rows):
    """Write tensor points from independent high-precision line sums."""
    for shape in ((2, 7), (3, 5), (4, 3), (2, 3, 5)):
        size = 1
        for length in shape:
            size *= length
        for chosen in (tuple(range(len(shape))), (len(shape) - 1,), (0,)):
            x = G.sample(size, 3200 + size + sum(chosen))
            exact = [mp.mpc(v) for v in x]
            args = [",".join(map(str, shape)), ",".join(map(str, chosen)), pair_text(x)]
            out = G.along(exact, shape, dict.fromkeys(chosen, "fft"))
            theirs = (
                pair_text(
                    rows.up[1]
                    .fftn(rows.up[0].array(x).reshape(shape), axes=chosen)
                    .ravel()
                )
                if rows.up
                else "-"
            )
            rows.add("fftn", args, pair_text(out), theirs, G.total(x))
        for kind in ("dct2", "dst1", "dct4"):
            kinds = (kind, *("fft" for _ in shape[1:]))
            x = G.sample(size, 4200 + size)
            out = G.along([mp.mpc(v) for v in x], shape, dict(enumerate(kinds)))
            rows.add(
                "mixed",
                [",".join(map(str, shape)), ",".join(kinds), pair_text(x)],
                pair_text(out),
                "-",
                G.total(x),
            )


def freq_rows(rows):
    """Frequency grids and fast lengths."""
    up = rows.up
    for n in (3, 4, 6, 7, 11, 16):
        for spacing in (0.1, 2.5, -1.0):
            order = [*range((n - 1) // 2 + 1), *range(-(n // 2), 0)]
            s = mp.mpf(spacing)
            full = nums([mp.mpf(i) / (n * s) for i in order])
            rows.add(
                "fftfreq",
                [str(n), repr(spacing)],
                full,
                nums(up[0].fft.fftfreq(n, spacing)) if up else "-",
                "1",
            )
            part = nums([mp.mpf(i) / (n * s) for i in range(n // 2 + 1)])
            rows.add(
                "rfftfreq",
                [str(n), repr(spacing)],
                part,
                nums(up[0].fft.rfftfreq(n, spacing)) if up else "-",
                "1",
            )
    good = sorted(
        2**a * 3**b * 5**c for a in range(14) for b in range(9) for c in range(7)
    )
    for n in (
        60,
        61,
        63,
        64,
        65,
        80,
        81,
        100,
        127,
        128,
        129,
        243,
        244,
        1000,
        1999,
        2000,
        2001,
        4097,
    ):
        rows.add(
            "next_fast_len", [str(n)], str(next(v for v in good if v >= n)), "-", "1"
        )


def polar_rows(rows):
    """Polar form with the spread of the error."""
    for re, im in (
        (0.5, 0.25),
        (5.0, -0.125),
        (-7.5, 1e-4),
        (100.0, 100.0),
        (-0.01, -3.0),
    ):
        for a, b, c in (
            (0.0009765625, 0.0009765625, 0.0),
            (0.00390625, 0.0009765625, 0.0009765625),
        ):
            spreads = []
            for f in (
                lambda x, y: mp.sqrt(x * x + y * y),
                lambda x, y: mp.arg(mp.mpc(x, y)),
            ):
                dx, dy = mp.diff(f, (re, im), (1, 0)), mp.diff(f, (re, im), (0, 1))
                spreads.append(mp.sqrt(a * dx**2 + b * dy**2 + 2 * c * dx * dy))
            value = [
                mp.sqrt(mp.mpf(re) ** 2 + mp.mpf(im) ** 2),
                spreads[0],
                mp.arg(mp.mpc(re, im)),
                spreads[1],
            ]
            rows.add(
                "polar",
                [repr(re), repr(im), repr(a), repr(b), repr(c)],
                nums(value),
                "-",
                "1",
            )


def main() -> None:
    """Write the file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--upstream-src", default=None)
    up = upstream_modules(parser.parse_args().upstream_src)
    rows = Rows(up)
    for part in (dft_rows, real_rows, axes_rows, freq_rows, polar_rows):
        part(rows)
    upstream = (
        f"numpy {up[0].__version__} scipy {sys.modules['scipy'].__version__}"
        if up
        else "none"
    )
    head = f"# generator: tools/sverif/fresh_points.py {datetime.date.today().isoformat()} mpmath {mp.__version__} upstream {upstream}"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(
        "\n".join([head, "function\targs\tvalue\tupstream\tscale", *rows.rows]) + "\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
