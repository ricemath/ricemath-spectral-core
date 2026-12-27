"""Write tests/fixtures/ tables and their MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator sums each definition with mpmath at 40 digits. The real transforms have the
unnormalised form of `scipy.fft`.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import hashlib
import itertools
import math
import platform
import random
from collections.abc import Sequence
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
ROWS: list[str] = []
TRIG_NAMES = {"hartley", "inverse_hartley", "hartley_u", "mdct", "imdct",
              "walsh_hadamard", "inverse_walsh_hadamard"}


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(name: str, args: list[object], value: object, *, error: str = "", scale: str = "") -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


mp.mp.dps = 40
KINDS = ("dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4")


def sample(n: int, seed: int) -> list[complex]:
    """Give complex samples whose parts are exact in f32."""
    chance = random.Random(seed)
    parts = [chance.randint(-256, 256) / 64 for _ in range(2 * n)]
    return [complex(a, b) for a, b in zip(parts[::2], parts[1::2], strict=True)]


def pairs(values: list[complex]) -> list[float]:
    """Give real and imaginary parts one after the other."""
    return [p for v in values for p in (float(v.real), float(v.imag))]


def total(values: Sequence[complex]) -> str:
    """Give the sum of the sizes, for the error limit."""
    return repr(max(1.0, float(sum(abs(v) for v in values))))


def dft(x: list[mp.mpc], sign: int) -> list[mp.mpc]:
    """Sum the definition with 40 digits."""
    n = len(x)
    return [
        mp.fsum(v * mp.expjpi(mp.mpf(2 * sign * (j * k % n)) / n) for j, v in enumerate(x))
        for k in range(n)
    ]


def real_kind(x: list[mp.mpf], kind: str) -> list[mp.mpf]:
    """Give one of the eight real transforms, in the unnormalised form of scipy.fft."""
    n, c, s = len(x), mp.cospi, mp.sinpi
    last = n - 1
    out = []
    for k in range(n):
        sign = (-1) ** k
        if kind == "dct1":
            inner = mp.fsum(x[j] * c(mp.mpf(k * j) / last) for j in range(1, last))
            out.append(x[0] + sign * x[last] + 2 * inner)
        elif kind == "dct2":
            out.append(2 * mp.fsum(x[j] * c(mp.mpf(k * (2 * j + 1)) / (2 * n)) for j in range(n)))
        elif kind == "dct3":
            inner = mp.fsum(x[j] * c(mp.mpf((2 * k + 1) * j) / (2 * n)) for j in range(1, n))
            out.append(x[0] + 2 * inner)
        elif kind == "dct4":
            angle = [mp.mpf((2 * k + 1) * (2 * j + 1)) / (4 * n) for j in range(n)]
            out.append(2 * mp.fsum(x[j] * c(angle[j]) for j in range(n)))
        elif kind == "dst1":
            angle = [mp.mpf((k + 1) * (j + 1)) / (n + 1) for j in range(n)]
            out.append(2 * mp.fsum(x[j] * s(angle[j]) for j in range(n)))
        elif kind == "dst2":
            angle = [mp.mpf((k + 1) * (2 * j + 1)) / (2 * n) for j in range(n)]
            out.append(2 * mp.fsum(x[j] * s(angle[j]) for j in range(n)))
        elif kind == "dst3":
            angle = [mp.mpf((2 * k + 1) * (j + 1)) / (2 * n) for j in range(last)]
            out.append(sign * x[last] + 2 * mp.fsum(x[j] * s(angle[j]) for j in range(last)))
        else:
            angle = [mp.mpf((2 * k + 1) * (2 * j + 1)) / (4 * n) for j in range(n)]
            out.append(2 * mp.fsum(x[j] * s(angle[j]) for j in range(n)))
    return out


def fourier() -> None:
    """Rows of dft and rfft: direction, norm, samples. Lengths have small and large primes."""
    for n in (1, 2, 3, 4, 5, 7, 8, 12, 15, 16, 17, 30, 37, 64):
        x = sample(n, n)
        exact = [mp.mpc(v) for v in x]
        for direction, sign in (("forward", -1), ("inverse", 1)):
            out = dft(exact, sign)
            for norm in ("backward", "ortho", "forward"):
                if norm == "ortho":
                    c = 1 / mp.sqrt(n)
                else:
                    c = mp.mpf(1) / n if (norm == "forward") == (sign == -1) else mp.mpf(1)
                row("dft", [direction, norm, pairs(x)], pairs([v * c for v in out]), scale=total(x))
        real = [mp.mpf(v.real) for v in x]
        half = dft([mp.mpc(v) for v in real], -1)[: n // 2 + 1]
        row("rfft", [[v.real for v in x]], pairs(half), scale=total(x))


def variances() -> None:
    """Rows of dft_u: direction, std_dev of the parts; variance re, im and covariance."""
    for n in (1, 2, 5, 8, 9):
        errors = [complex(abs(v.real), abs(v.imag)) for v in sample(n, 100 + n)]
        for direction in ("forward", "inverse"):
            found = []
            for k in range(n):
                sums = [mp.mpf(0)] * 3
                for j, e in enumerate(errors):
                    turn = mp.mpf(2 * j * k) / n * (1 if direction == "inverse" else -1)
                    c, s = mp.cospi(turn), mp.sinpi(turn)
                    a, b = mp.mpf(e.real) ** 2, mp.mpf(e.imag) ** 2
                    sums[0] += a * c * c + b * s * s
                    sums[1] += a * s * s + b * c * c
                    sums[2] += (a - b) * c * s
                found += [float(v) for v in sums]
            size = repr(float(sum(abs(e) ** 2 for e in errors)))
            row("dft_u", [direction, pairs(errors)], found, scale=size)


def cosines() -> None:
    """Rows of real_transform: kind, samples. No factor, as scipy.fft with norm backward."""
    for n in (2, 3, 4, 7, 8, 15, 16):
        x = [v.real for v in sample(n, 200 + n)]
        for kind in KINDS:
            out = [float(v) for v in real_kind([mp.mpf(v) for v in x], kind)]
            row("real_transform", [kind, x], out, scale=total([complex(v) for v in x]))


def axes() -> None:
    """Rows of fftn (shape, axes, samples) and mixed (shape, kind of each axis, samples)."""
    for shape, chosen in (
        ((3, 4), (0, 1)),
        ((3, 4), (1,)),
        ((2, 3, 5), (0, 2)),
        ((2, 2, 2), (0, 1, 2)),
    ):
        size = math.prod(shape)
        x = sample(size, 300 + size)
        out = along([mp.mpc(v) for v in x], shape, dict.fromkeys(chosen, "fft"))
        row("fftn", [list(shape), list(chosen), pairs(x)], pairs(out), scale=total(x))
    for shape, kinds in (
        ((4, 5), ("dct2", "fft")),
        ((3, 4), ("dst1", "dct1")),
        ((2, 3, 4), ("fft", "none", "dct4")),
    ):
        size = math.prod(shape)
        x = sample(size, 400 + size)
        out = along([mp.mpc(v) for v in x], shape, dict(enumerate(kinds)))
        row("mixed", [list(shape), list(kinds), pairs(x)], pairs(out), scale=total(x))


def along(x: list[mp.mpc], shape: tuple[int, ...], kinds: dict[int, str]) -> list[mp.mpc]:
    """Transform each line along each axis, last index fastest."""
    for axis, kind in kinds.items():
        if kind == "none":
            continue
        step, n = math.prod(shape[axis + 1 :]), shape[axis]
        for start in range(len(x)):
            if start // step % n == 0:
                line = x[start : start + step * n : step]
                if kind == "fft":
                    line = dft(line, -1)
                else:
                    re = real_kind([v.real for v in line], kind)
                    im = real_kind([v.imag for v in line], kind)
                    line = [mp.mpc(a, b) for a, b in zip(re, im, strict=True)]
                x[start : start + step * n : step] = line
    return x


def helpers() -> None:
    """Rows of next_fast_len (n; the next product of 2, 3, 5), fftfreq and rfftfreq (n, spacing)."""
    good = sorted(2**a * 3**b * 5**c for a in range(12) for b in range(8) for c in range(6))
    for n in (*range(1, 60), 1001, 1025, 2049):
        row("next_fast_len", [n], next(v for v in good if v >= n))
    for n in (1, 2, 5, 8):
        for spacing in (1.0, 0.25):
            half = (n - 1) // 2
            order = [*range(half + 1), *range(-(n // 2), 0)]
            row("fftfreq", [n, spacing], [i / (n * spacing) for i in order])
            row("rfftfreq", [n, spacing], [i / (n * spacing) for i in range(n // 2 + 1)])


def polar() -> None:
    """Rows of polar: re, im, var re, var im, covariance; amplitude, u, phase, u."""
    for re, im in ((3.0, 4.0), (-2.0, 0.5), (0.0, -7.0), (-1.5, -1.5)):
        for a, b, c in ((0.25, 0.25, 0.0), (0.5, 0.125, 0.125), (0.0, 0.0625, 0.0)):
            size = mp.sqrt(mp.mpf(re) ** 2 + mp.mpf(im) ** 2)
            spreads = []
            for f in (lambda x, y: mp.sqrt(x * x + y * y), lambda x, y: mp.arg(mp.mpc(x, y))):
                dx, dy = mp.diff(f, (re, im), (1, 0)), mp.diff(f, (re, im), (0, 1))
                spreads.append(float(mp.sqrt(a * dx**2 + b * dy**2 + 2 * c * dx * dy)))
            value = [float(size), spreads[0], float(mp.arg(mp.mpc(re, im))), spreads[1]]
            row("polar", [re, im, a, b, c], value)


def hartley_rows() -> None:
    """Direct sums of the definitions in docs/methods/trig.md, at 40 digits.

    Args are norm, Walsh order, samples, window or standard uncertainties, output length.
    Sequency rows are sorted by counted sign changes, not by a bit permutation.
    """
    norms = ("backward", "forward", "ortho")
    for n in (1, 2, 3, 5, 8, 16):
        x = [v.real for v in sample(n, 700 + n)]
        sd = [abs(v.real) / 8 for v in sample(n, 800 + n)]
        matrix = [
            [
                mp.cospi(mp.mpf(2 * j * k) / n) + mp.sinpi(mp.mpf(2 * j * k) / n)
                for j in range(n)
            ]
            for k in range(n)
        ]
        values = [
            mp.fsum(a * b for a, b in zip(kernel, x, strict=True)) for kernel in matrix
        ]
        for norm in norms:
            scale = mp.mpf(1) / (
                mp.sqrt(n) if norm == "ortho" else n if norm == "forward" else 1
            )
            inverse_scale = mp.mpf(1) / (
                mp.sqrt(n) if norm == "ortho" else n if norm == "backward" else 1
            )
            for name, factor in (
                ("hartley", scale),
                ("inverse_hartley", inverse_scale),
            ):
                row(
                    name,
                    [norm, "natural", x, [], n],
                    [float(v * factor) for v in values],
                    scale=total(x),
                )
            for uncertainty in (sd, [0.125], [0.0]):
                expanded = uncertainty * n if len(uncertainty) == 1 else uncertainty
                spreads = [
                    mp.sqrt(
                        mp.fsum(
                            (a * b) ** 2 for a, b in zip(kernel, expanded, strict=True)
                        )
                    )
                    for kernel in matrix
                ]
                row(
                    "hartley_u",
                    [norm, "natural", x, uncertainty, n],
                    [float(v * scale) for v in values + spreads],
                    scale=total(x + expanded),
                )


def walsh_rows() -> None:
    """Natural rows and rows sorted by counted sign changes, plus their transposes."""
    norms = ("backward", "forward", "ortho")
    for n in (1, 2, 8, 16):
        x = [v.real for v in sample(n, 700 + n)]
        natural = [[(-1) ** (j & k).bit_count() for j in range(n)] for k in range(n)]
        sequency = sorted(
            natural, key=lambda r: sum(a != b for a, b in itertools.pairwise(r))
        )
        for order, kernel in (("natural", natural), ("sequency", sequency)):
            for norm in norms:
                for inverse in (False, True):
                    factor = mp.mpf(1) / (
                        mp.sqrt(n)
                        if norm == "ortho"
                        else n
                        if (norm == "backward") == inverse
                        else 1
                    )
                    matrix = list(zip(*kernel, strict=True)) if inverse else kernel
                    out = [
                        float(
                            factor * mp.fsum(a * b for a, b in zip(r, x, strict=True))
                        )
                        for r in matrix
                    ]
                    name = "inverse_walsh_hadamard" if inverse else "walsh_hadamard"
                    row(name, [norm, order, x, [], n], out, scale=total(x))


def mdct_rows() -> None:
    """Forward and inverse MDCT sums with unit and nonuniform windows."""
    for n in (1, 2, 3, 5, 8, 16):
        for inverse in (False, True):
            x = [v.real for v in sample(n if inverse else 2 * n, 900 + n)]
            coefficients = [
                [
                    mp.cospi(mp.mpf((2 * j + 1 + n) * (2 * k + 1)) / (4 * n))
                    for k in range(n)
                ]
                for j in range(2 * n)
            ]
            for window in ([1.0] * (2 * n), [0.25, 0.75] * n):

                if inverse:
                    values = [
                        mp.mpf(2)
                        / n
                        * window[j]
                        * mp.fsum(x[k] * coefficients[j][k] for k in range(n))
                        for j in range(2 * n)
                    ]
                else:
                    values = [
                        mp.fsum(
                            x[j] * window[j] * coefficients[j][k] for j in range(2 * n)
                        )
                        for k in range(n)
                    ]
                name = "imdct" if inverse else "mdct"
                row(
                    name,
                    ["backward", "natural", x, window, len(values)],
                    [float(v) for v in values],
                    scale=total(x)
                    if not inverse
                    else repr(max(1.0, float(2 * mp.fsum(abs(v) for v in x) / n))),
                )


def trig_error_rows() -> None:
    """Invalid inputs with their specified error kind and argument name."""
    for name in (
        "hartley",
        "inverse_hartley",
        "hartley_u",
        "mdct",
        "imdct",
        "walsh_hadamard",
        "inverse_walsh_hadamard",
    ):
        aux = (
            [1.0]
            if name == "hartley_u"
            else [1.0] * 4
            if name in ("mdct", "imdct")
            else []
        )
        nout = 4 if name == "imdct" else 1 if name == "mdct" else 2
        cases = [
            ([1.0, 2.0], aux, nout + 1, "length:out"),
            ([float("nan"), 2.0], aux, nout, "invalid_input:x"),
        ]
        if name in ("mdct", "imdct"):
            valid = [1.0] * (4 if name == "mdct" else 2)
            cases = [
                (valid, [1.0] * 4, (2 if name == "mdct" else 4) + 1, "length:out"),
                (
                    [float("nan"), *valid[1:]],
                    [1.0] * 4,
                    2 if name == "mdct" else 4,
                    "invalid_input:x",
                ),
                (valid, [1.0], 2 if name == "mdct" else 4, "length:window"),
                (
                    valid,
                    [float("inf")] * 4,
                    2 if name == "mdct" else 4,
                    "invalid_input:window",
                ),
                ([], [], 0, "invalid_input:x"),
            ]
            if name == "mdct":
                cases.append(([1.0] * 3, [1.0] * 3, 1, "invalid_input:x"))
        else:
            cases.append(([], aux, 0, "length:x"))
        if "walsh" in name:
            cases.append(([1.0] * 3, [], 3, "invalid_input:x"))
        if name == "hartley_u":
            cases += [
                ([1.0, 2.0], [-1.0], 2, "invalid_input:std_dev"),
                ([1.0, 2.0], [1.0] * 3, 2, "length:std_dev"),
                ([1.0, 2.0], [float("inf")], 2, "invalid_input:std_dev"),
            ]
        for x, aux, count, error in cases:
            row(name, ["backward", "natural", x, aux, count], "", error=error)


GROUPS = (
    fourier,
    variances,
    cosines,
    axes,
    helpers,
    polar,
    hartley_rows,
    walsh_rows,
    mdct_rows,
    trig_error_rows,
)


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = f"Python {platform.python_version()}, mpmath {mp.__version__}"
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    trig_out = OUT.with_name("trig.tsv")
    ordinary = [r for r in ROWS if r.split("\t", 1)[0] not in TRIG_NAMES]
    trig = [r for r in ROWS if r.split("\t", 1)[0] in TRIG_NAMES]
    for path, rows in ((OUT, ordinary), (trig_out, trig)):
        path.write_text("\n".join(head + rows) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in ((OUT, len(ordinary)), (trig_out, len(trig)),
                        (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
