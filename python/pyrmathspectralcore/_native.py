"""Loads the C library and holds the ctypes helpers. Not public."""

from __future__ import annotations

import ctypes
import os
from collections.abc import Iterable, Sequence
from contextvars import ContextVar
from fractions import Fraction
from numbers import Complex as NumericComplex
from numbers import Real as NumericReal
from pathlib import Path
from typing import Any, NamedTuple, cast

KINDS = ("invalid-input", "length", "overflow", "null-pointer", "internal")
DIRECTIONS = ("forward", "inverse")
NORMS = ("backward", "ortho", "forward")
REAL_KINDS = (
    "dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4",
    "dct5", "dct6", "dct7", "dct8", "dst5", "dst6", "dst7", "dst8",
)  # fmt: skip
WALSH_ORDERS = ("natural", "sequency")
AXIS_KINDS = ("none", "fft", "ifft", *REAL_KINDS[:8])


class SpectralError(ValueError):
    """An input that the library rejects.

    Fields: ``kind`` (``invalid-input``, ``length``, ``overflow``, ``null-pointer`` or
    ``internal``), ``name`` (the argument, or an empty string) and ``reason``.
    """

    def __init__(self, kind: str, name: str, reason: str) -> None:
        super().__init__(f"{name}: {reason}" if name else reason)
        self.kind = kind
        self.name = name
        self.reason = reason


class SpectralOverflowError(SpectralError, OverflowError):
    """A result or a size that does not fit. It is also an ``OverflowError``."""


def error(kind: str, name: str, reason: str) -> SpectralError:
    cls = SpectralOverflowError if kind == "overflow" else SpectralError
    return cls(kind, name, reason)


class Detail(ctypes.Structure):
    _fields_ = [("kind", ctypes.c_int32), ("argument", ctypes.c_char * 32), ("reason", ctypes.c_char * 64)]


class C64(ctypes.Structure):
    _fields_ = [("re", ctypes.c_double), ("im", ctypes.c_double)]


class Var64(ctypes.Structure):
    _fields_ = [("re", ctypes.c_double), ("im", ctypes.c_double), ("covariance", ctypes.c_double)]


class Polar64(ctypes.Structure):
    _fields_ = [
        ("amplitude", ctypes.c_double),
        ("amplitude_std_dev", ctypes.c_double),
        ("phase", ctypes.c_double),
        ("phase_std_dev", ctypes.c_double),
    ]


class C32(ctypes.Structure):
    _fields_ = [("re", ctypes.c_float), ("im", ctypes.c_float)]


class Var32(ctypes.Structure):
    _fields_ = [("re", ctypes.c_float), ("im", ctypes.c_float), ("covariance", ctypes.c_float)]


class Polar32(ctypes.Structure):
    _fields_ = [(name, ctypes.c_float) for name, *_ in Polar64._fields_]


class Ratio(ctypes.Structure):
    _fields_ = [("num", ctypes.c_int64), ("den", ctypes.c_int64)]


class NumberForm(NamedTuple):
    small: bool = False
    ratios: Sequence[int | Fraction] | None = None


_DEFAULT_FORM = NumberForm()
number_form: ContextVar[NumberForm] = ContextVar("number_form", default=_DEFAULT_FORM)


def scalar(value: float) -> Any:
    return (ctypes.c_float if number_form.get().small else ctypes.c_double)(value)


def function(name: str) -> Any:
    suffix = "_f32" if number_form.get().small else ""
    return getattr(lib, f"rm_spectralcore_{name}{suffix}")


def ratio_buffer(values: Sequence[int | Fraction]) -> Any:
    pairs = []
    for value in values:
        ratio = Fraction(value)
        if not -(2**63) <= ratio.numerator < 2**63 or not 0 < ratio.denominator < 2**63:
            raise error("overflow", "x", "ratio numerator and denominator must fit in i64")
        pairs.append(Ratio(ratio.numerator, ratio.denominator))
    return (Ratio * len(pairs))(*pairs)


def _load() -> ctypes.CDLL:
    env = os.environ.get("PYRMATHSPECTRALCORE_LIB")
    if env:
        return ctypes.CDLL(env)
    here = Path(__file__).resolve().parent
    names = (
        "libricemath_spectral_core_capi.so",
        "libricemath_spectral_core_capi.dylib",
        "ricemath_spectral_core_capi.dll",
    )
    dirs = [here / "_lib"]
    if len(here.parents) > 1:
        dirs.append(here.parents[1] / "target" / "release")
    for d in dirs:
        for n in names:
            if (d / n).is_file():
                return ctypes.CDLL(str(d / n))
    raise ImportError("the C library of ricemath-spectral-core was not found; set PYRMATHSPECTRALCORE_LIB")


lib = _load()
lib.rm_spectralcore_polar.argtypes = [C64, Var64, ctypes.POINTER(Polar64), ctypes.POINTER(Detail)]
lib.rm_spectralcore_polar.restype = ctypes.c_int32
lib.rm_spectralcore_polar_f32.argtypes = [C32, Var32, ctypes.POINTER(Polar32), ctypes.POINTER(Detail)]
lib.rm_spectralcore_polar_f32.restype = ctypes.c_int32
for _n in ("fft", "real", "fftn", "rfftn", "irfftn", "transform_axes", "fft_batch"):
    getattr(lib, f"rm_spectralcore_{_n}_scratch_len").restype = ctypes.c_size_t


def dbl(values: list[float]) -> Any:
    ctype = ctypes.c_float if number_form.get().small else ctypes.c_double
    return (ctype * len(values))(*values)


def size(n: int) -> ctypes.c_size_t:
    return ctypes.c_size_t(n)


def i32(v: int) -> ctypes.c_int32:
    return ctypes.c_int32(v)


def check(status: int, detail: Detail) -> None:
    if status == 0:
        return
    k = detail.kind
    kind = KINDS[k - 1] if 1 <= k <= len(KINDS) else "internal"
    raise error(kind, detail.argument.decode("ascii", "replace"), detail.reason.decode("ascii", "replace"))


def items(v: object, name: str) -> list[Any]:
    if isinstance(v, (str, bytes)):
        raise error("invalid-input", name, "must be a sequence of numbers")
    try:
        return list(cast(Iterable[Any], v))
    except TypeError:
        raise error("invalid-input", name, "must be a sequence of numbers") from None


def floats(v: object, name: str, cplx: bool) -> tuple[list[float], int]:
    """Flat list of floats (pairs when ``cplx``) and the number of samples."""
    flat: list[float] = []
    its = items(v, name)
    for it in its:
        try:
            if cplx:
                c = complex(it)
                flat += [c.real, c.imag]
            else:
                flat.append(float(it))
        except (TypeError, ValueError):
            raise error("invalid-input", name, "must hold numbers") from None
    return flat, len(its)


def std(v: object, cplx: bool) -> tuple[list[float], int]:
    if isinstance(v, (NumericComplex, Fraction)) and not isinstance(v, bool):
        if isinstance(v, NumericComplex) and not isinstance(v, NumericReal):
            return ([float(v.real), float(v.imag)] if cplx else [float(v.real)]), 1
        return ([float(v), float(v)] if cplx else [float(v)]), 1
    flat: list[float] = []
    its = items(v, "std_dev")
    for it in its:
        try:
            if cplx:
                c = it if isinstance(it, complex) else complex(float(it), float(it))
                flat += [c.real, c.imag]
            else:
                flat.append(float(it))
        except (TypeError, ValueError):
            raise error("invalid-input", "std_dev", "must hold numbers") from None
    return flat, len(its)


def sizes(v: object, name: str) -> Any:
    vals: list[int] = []
    for it in items(v, name):
        if isinstance(it, bool) or not isinstance(it, int) or not 0 <= it < 2**64:
            raise error("invalid-input", name, "must hold integers that are not negative")
        vals.append(it)
    return (ctypes.c_size_t * len(vals))(*vals)


def count(n: object, name: str) -> int:
    if isinstance(n, bool) or not isinstance(n, int) or not 0 <= n < 2**64:
        raise error("invalid-input", name, "must be an integer that is not negative")
    return n


def choice(names: Sequence[str], v: object, name: str) -> int:
    if not isinstance(v, str) or v not in names:
        raise error("invalid-input", name, "must be one of " + ", ".join(names))
    return names.index(v)


def complex_list(a: list[float], n: int) -> list[complex]:
    return [complex(a[2 * i], a[2 * i + 1]) for i in range(n)]


def variance_list(a: list[float], n: int) -> list[tuple[float, float, float]]:
    return [(a[3 * i], a[3 * i + 1], a[3 * i + 2]) for i in range(n)]


def run(
    name: str,
    x: tuple[list[float], int],
    cin: bool,
    std_dev: object,
    mid: list[Any],
    out_count: int,
    cout: bool,
    scratch: int | None,
) -> tuple[list[float], list[float] | None]:
    """Calls one C function. Returns the flat value list and the flat uncertainty list."""
    args: list[Any] = [dbl(x[0]), size(x[1])]
    if std_dev is not None:
        sd, sn = std(std_dev, cin)
        args += [dbl(sd), size(sn)]
    args += mid
    out = dbl([0.0] * (out_count * (2 if cout else 1)))
    args += [out, size(out_count)]
    unc = None
    if std_dev is not None:
        unc = dbl([0.0] * (out_count * (3 if cout else 1)))
        args += [unc, size(out_count)]
    if scratch is not None:
        args += [dbl([0.0] * (2 * scratch)), size(scratch)]
    detail = Detail()
    form = number_form.get()
    if form.ratios is not None:
        args[0] = ratio_buffer(form.ratios)
        args += [dbl([0.0] * x[1]), size(x[1])]
        fn = getattr(lib, f"rm_spectralcore_{name}_ratio")
    else:
        fn = function(name + ("" if std_dev is None else "_u"))
    check(fn(*args, ctypes.byref(detail)), detail)
    return list(out), (None if unc is None else list(unc))


def scratch_fft(n: int) -> int:
    return int(lib.rm_spectralcore_fft_scratch_len(size(n)))
