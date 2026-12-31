"""Fourier, cosine and sine transforms with exact output uncertainties.

The package calls the C library of ricemath-spectral-core with ctypes. It has no dependency.
Each function has the Rust name. A complex number is a Python ``complex``. Give ``std_dev`` to
get the uncertainty of each output: the call then returns the pair ``(value, uncertainty)``.
The errors of two samples are independent. For a complex output the uncertainty is the
variance of the real part, the variance of the imaginary part and their covariance.
"""

from __future__ import annotations

import ctypes
import importlib
import typing
from collections.abc import Iterator, Sequence

from . import _native as _n
from ._dispatch import RealInput
from ._native import SpectralError, SpectralOverflowError

__all__ = [
    "Polar",
    "SpectralError",
    "SpectralOverflowError",
    "dft_direct",
    "fft",
    "fft_batch",
    "fftfreq",
    "fftn",
    "fftshift",
    "hartley",
    "ifftshift",
    "imdct",
    "inverse_hartley",
    "inverse_real_transform",
    "inverse_walsh_hadamard",
    "irfft",
    "irfftn",
    "iter_fast_len",
    "next_fast_len",
    "polar",
    "mdct",
    "real_transform",
    "rfft",
    "rfftfreq",
    "rfftn",
    "transform_axes",
    "walsh_hadamard",
]

Variance = tuple[float, float, float]
StdDev = RealInput | complex | Sequence[RealInput] | Sequence[complex]
ComplexResult = list[complex] | tuple[list[complex], list[Variance]]
RealResult = list[float] | tuple[list[float], list[float]]


def _complex_result(r: tuple[list[float], list[float] | None], n: int) -> ComplexResult:
    value = _n.complex_list(r[0], n)
    if r[1] is None:
        return value
    return value, _n.variance_list(r[1], n)


def _real_result(r: tuple[list[float], list[float] | None]) -> RealResult:
    return r[0] if r[1] is None else (r[0], r[1])


def _dirnorm(direction: str, norm: str) -> list[object]:
    return [
        _n.i32(_n.choice(_n.DIRECTIONS, direction, "direction")),
        _n.i32(_n.choice(_n.NORMS, norm, "norm")),
    ]


def dft_direct(
    x: Sequence[complex],
    direction: str = "forward",
    norm: str = "backward",
    *,
    std_dev: StdDev | None = None,
) -> ComplexResult:
    """Discrete Fourier transform by the direct sum, for any length.

    ``x`` holds samples in any unit; the output has the same unit. ``direction`` is ``"forward"``
    or ``"inverse"``. ``norm`` is ``"backward"``, ``"ortho"`` or ``"forward"`` (numpy rules).
    ``std_dev`` is one standard uncertainty for each sample, or one for all, in the unit of ``x``;
    then the call returns ``(value, variance)``.

    >>> [round(abs(v), 6) for v in dft_direct([1, 2, 3, 4])]
    [10.0, 2.828427, 2.0, 2.828427]
    """
    xs = _n.floats(x, "x", True)
    mid = _dirnorm(direction, norm)
    return _complex_result(_n.run("dft_direct", xs, True, std_dev, mid, xs[1], True, None), xs[1])


def fft(
    x: Sequence[complex],
    direction: str = "forward",
    norm: str = "backward",
    *,
    std_dev: StdDev | None = None,
) -> ComplexResult:
    """Fast Fourier transform of any length (numpy conventions).

    ``x`` holds samples in any unit; the output has the same unit. With ``std_dev`` (one
    standard uncertainty for each sample, or one for all, in the unit of ``x``) the call returns
    ``(value, variance)``. Each variance is ``(var Re y, var Im y, covariance)``; it is exact.

    >>> [round(abs(v), 6) for v in fft([1, 2, 3, 4])]
    [10.0, 2.828427, 2.0, 2.828427]
    """
    xs = _n.floats(x, "x", True)
    mid = _dirnorm(direction, norm)
    return _complex_result(_n.run("fft", xs, True, std_dev, mid, xs[1], True, _n.scratch_fft(xs[1])), xs[1])


def rfft(x: Sequence[float], norm: str = "backward", *, std_dev: StdDev | None = None) -> ComplexResult:
    """Fourier transform of real samples. The output has ``len(x) // 2 + 1`` values.

    ``x`` is in any unit; the output has the same unit. ``std_dev`` is in the unit of ``x``.

    >>> [round(abs(v), 6) for v in rfft([1, 2, 3, 4])]
    [10.0, 2.828427, 2.0]
    """
    xs = _n.floats(x, "x", False)
    n = xs[1]
    out = 0 if n == 0 else n // 2 + 1
    mid = [_n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    return _complex_result(_n.run("rfft", xs, False, std_dev, mid, out, True, _n.scratch_fft(n)), out)


def irfft(
    x: Sequence[complex], norm: str = "backward", n: int | None = None, *, std_dev: StdDev | None = None
) -> RealResult:
    """Inverse of :func:`rfft`. The output has ``n`` real values (default ``2 * (len(x) - 1)``).

    ``x`` is in any unit; the output has the same unit. With ``std_dev`` the call returns
    ``(value, std_dev_out)``, one standard uncertainty for each output.

    >>> [round(v, 9) for v in irfft([10, -2 + 2j, -2])]
    [1.0, 2.0, 3.0, 4.0]
    """
    xs = _n.floats(x, "x", True)
    out = max(0, 2 * (xs[1] - 1)) if n is None else _n.count(n, "n")
    mid = [_n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    return _real_result(_n.run("irfft", xs, True, std_dev, mid, out, False, _n.scratch_fft(out)))


def _real(name: str, x: Sequence[float], kind: str, norm: str, std_dev: StdDev | None) -> RealResult:
    xs = _n.floats(x, "x", False)
    k = _n.choice(_n.REAL_KINDS, kind, "kind")
    mid = [_n.i32(k), _n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    scratch = int(_n.lib.rm_spectralcore_real_scratch_len(_n.size(xs[1]), _n.i32(k)))
    return _real_result(_n.run(name, xs, False, std_dev, mid, xs[1], False, scratch))


def real_transform(
    x: Sequence[float], kind: str, norm: str = "backward", *, std_dev: StdDev | None = None
) -> RealResult:
    """Cosine or sine transform. ``kind`` is ``"dct1"`` to ``"dct8"`` or ``"dst1"`` to ``"dst8"``.

    Types 5 to 8 use the defining sum, so their cost grows with the square of the length.

    ``x`` is in any unit; the output has the same unit. With ``std_dev`` (in the unit of ``x``)
    the call returns ``(value, std_dev_out)``.

    >>> [round(v, 6) for v in real_transform([1, 2, 3], "dct2")]
    [12.0, -3.464102, 0.0]
    """
    return _real("real_transform", x, kind, norm, std_dev)


def inverse_real_transform(x: Sequence[float], kind: str, norm: str = "backward") -> list[float]:
    """Inverse of :func:`real_transform` for the same ``kind`` and ``norm``.

    ``x`` is in any unit; the output has the same unit.

    >>> [round(v, 9) for v in inverse_real_transform(real_transform([1, 2, 3], "dct2"), "dct2")]
    [1.0, 2.0, 3.0]
    """
    r = _real("inverse_real_transform", x, kind, norm, None)
    assert isinstance(r, list)
    return r


def fftn(
    x: Sequence[complex],
    shape: Sequence[int],
    axes: Sequence[int],
    direction: str = "forward",
    norm: str = "backward",
    *,
    std_dev: StdDev | None = None,
) -> ComplexResult:
    """Fourier transform along some axes of an N-d array in C order.

    ``x`` has ``prod(shape)`` samples in any unit; the output has the same unit.

    >>> fftn([1, 2, 3, 4], [2, 2], [0, 1])
    [(10+0j), (-2+0j), (-4+0j), 0j]
    """
    xs = _n.floats(x, "x", True)
    sh = _n.sizes(shape, "shape")
    ax = _n.sizes(axes, "axes")
    mid = [sh, _n.size(len(sh)), ax, _n.size(len(ax)), *_dirnorm(direction, norm)]
    scratch = int(_n.lib.rm_spectralcore_fftn_scratch_len(sh, _n.size(len(sh)), ax, _n.size(len(ax))))
    return _complex_result(_n.run("fftn", xs, True, std_dev, mid, xs[1], True, scratch), xs[1])


def transform_axes(
    x: Sequence[complex],
    shape: Sequence[int],
    kinds: Sequence[str],
    norm: str = "backward",
    *,
    std_dev: StdDev | None = None,
) -> ComplexResult:
    """A different transform on each axis. ``kinds`` has one name for each axis.

    A name is ``"none"``, ``"fft"``, ``"ifft"``, ``"dct1"`` to ``"dct4"`` or ``"dst1"`` to
    ``"dst4"``. ``x`` is in any unit; the output has the same unit.

    >>> transform_axes([1, 2, 3, 4], [2, 2], ["fft", "none"])
    [(4+0j), (6+0j), (-2+0j), (-2+0j)]
    """
    xs = _n.floats(x, "x", True)
    sh = _n.sizes(shape, "shape")
    codes = [_n.choice(_n.AXIS_KINDS, k, "kinds") for k in _n.items(kinds, "kinds")]
    ka = (ctypes.c_int32 * len(codes))(*codes)
    mid = [sh, _n.size(len(sh)), ka, _n.size(len(codes)), _n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    scratch_fn = _n.lib.rm_spectralcore_transform_axes_scratch_len
    scratch = int(scratch_fn(sh, _n.size(len(sh)), ka, _n.size(len(codes))))
    return _complex_result(_n.run("transform_axes", xs, True, std_dev, mid, xs[1], True, scratch), xs[1])


def fft_batch(
    x: Sequence[complex],
    offsets: Sequence[int],
    direction: str = "forward",
    norm: str = "backward",
    *,
    std_dev: StdDev | None = None,
) -> ComplexResult:
    """Fourier transform of rows of unequal length: row ``i`` is ``x[offsets[i]:offsets[i + 1]]``.

    ``x`` is in any unit; the output has the same unit.

    >>> fft_batch([1, 2, 3], [0, 1, 3])
    [(1+0j), (5+0j), (-1+0j)]
    """
    xs = _n.floats(x, "x", True)
    off = _n.sizes(offsets, "offsets")
    mid = [off, _n.size(len(off)), *_dirnorm(direction, norm)]
    scratch = int(_n.lib.rm_spectralcore_fft_batch_scratch_len(off, _n.size(len(off))))
    return _complex_result(_n.run("fft_batch", xs, True, std_dev, mid, xs[1], True, scratch), xs[1])


def fftfreq(n: int, spacing: float = 1.0) -> list[float]:
    """The ``n`` sample frequencies of a transform, in 1 / (unit of ``spacing``).

    >>> fftfreq(4)
    [0.0, 0.25, -0.5, -0.25]
    """
    c = _n.count(n, "n")
    out = _n.dbl([0.0] * c)
    detail = _n.Detail()
    _n.check(_n.function("fftfreq")(_n.scalar(spacing), out, _n.size(c), ctypes.byref(detail)), detail)
    return list(out)


def rfftfreq(n: int, spacing: float = 1.0) -> list[float]:
    """The ``n // 2 + 1`` frequencies of :func:`rfft` of ``n`` samples, in 1 / (unit of ``spacing``).

    >>> rfftfreq(4)
    [0.0, 0.25, 0.5]
    """
    c = _n.count(n, "n")
    m = c // 2 + 1
    out = _n.dbl([0.0] * m)
    detail = _n.Detail()
    fn = _n.function("rfftfreq")
    status = fn(_n.size(c), _n.scalar(spacing), out, _n.size(m), ctypes.byref(detail))
    _n.check(status, detail)
    return list(out)


def _shift(name: str, x: Sequence[complex], shape: Sequence[int], axes: Sequence[int]) -> list[complex]:
    xs = _n.floats(x, "x", True)
    buf = _n.dbl(xs[0])
    sh = _n.sizes(shape, "shape")
    ax = _n.sizes(axes, "axes")
    detail = _n.Detail()
    fn = getattr(_n.lib, f"rm_spectralcore_{name}")
    _n.check(fn(buf, _n.size(xs[1]), sh, _n.size(len(sh)), ax, _n.size(len(ax)), ctypes.byref(detail)), detail)
    return _n.complex_list(list(buf), xs[1])


def fftshift(x: Sequence[complex], shape: Sequence[int], axes: Sequence[int]) -> list[complex]:
    """Moves the zero frequency to the centre along ``axes``. Returns a new list.

    >>> fftshift([0, 1, 2, 3], [4], [0])
    [(2+0j), (3+0j), 0j, (1+0j)]
    """
    return _shift("fftshift", x, shape, axes)


def ifftshift(x: Sequence[complex], shape: Sequence[int], axes: Sequence[int]) -> list[complex]:
    """Inverse of :func:`fftshift`. Returns a new list.

    >>> ifftshift([2, 3, 0, 1], [4], [0])
    [0j, (1+0j), (2+0j), (3+0j)]
    """
    return _shift("ifftshift", x, shape, axes)


def next_fast_len(n: int) -> int:
    """The least length that is at least ``n`` and a product of 2, 3 and 5.

    >>> next_fast_len(1009)
    1024
    """
    m = _n.count(n, "n")
    out = ctypes.c_size_t(0)
    detail = _n.Detail()
    _n.check(_n.lib.rm_spectralcore_next_fast_len(_n.size(m), ctypes.byref(out), ctypes.byref(detail)), detail)
    return int(out.value)


def iter_fast_len(start: int = 1, stop: int | None = None) -> Iterator[int]:
    """Iterator of :func:`next_fast_len`: the fast lengths from ``start`` on, in order.

    It stops before the first length that is at least ``stop`` (never when ``stop`` is None).

    >>> list(iter_fast_len(1, 10))
    [1, 2, 3, 4, 5, 6, 8, 9]
    """
    n = _n.count(start, "start")
    while True:
        n = next_fast_len(n)
        if stop is not None and n >= stop:
            return
        yield n
        n += 1


class Polar(typing.NamedTuple):
    """Amplitude and phase (radian) with their standard uncertainties."""

    amplitude: float
    amplitude_std_dev: float
    phase: float
    phase_std_dev: float


def polar(value: complex, variance: Sequence[float]) -> Polar:
    """Amplitude and phase with standard uncertainties from a complex value and its variance.

    ``variance`` is ``(var Re, var Im, covariance)``, in the square of the unit of ``value``.
    The first derivative gives the result. A value that is zero within its uncertainty raises
    :class:`SpectralError`.

    >>> polar(3 + 4j, (0.0, 0.0, 0.0)).amplitude
    5.0
    """
    v = value
    var = _n.items(variance, "variance")
    if len(var) != 3:
        raise _n.error("invalid-input", "variance", "must hold 3 numbers")
    try:
        a, b, c = (float(t) for t in var)
    except (TypeError, ValueError):
        raise _n.error("invalid-input", "variance", "must hold numbers") from None
    small = _n.number_form.get().small
    out = _n.Polar32() if small else _n.Polar64()
    detail = _n.Detail()
    status = _n.function("polar")(
        (_n.C32 if small else _n.C64)(v.real, v.imag),
        (_n.Var32 if small else _n.Var64)(a, b, c), ctypes.byref(out), ctypes.byref(detail)
    )
    _n.check(status, detail)
    return Polar(out.amplitude, out.amplitude_std_dev, out.phase, out.phase_std_dev)


def _half_count(shape: Sequence[int], axes: Sequence[int]) -> int:
    """The number of bins of a real transform: the last of ``axes`` keeps ``n // 2 + 1``."""
    dims = list(shape)
    last = list(axes)[-1] if axes else None
    if isinstance(last, int) and 0 <= last < len(dims):
        dims[last] = dims[last] // 2 + 1
    total = 1
    for d in dims:
        total *= d
    return total


def rfftn(
    x: Sequence[float],
    shape: Sequence[int],
    axes: Sequence[int],
    norm: str = "backward",
    *,
    std_dev: StdDev | None = None,
) -> ComplexResult:
    """Fourier transform of real samples of an N-d array in C order, along some axes.

    ``x`` has ``prod(shape)`` samples in any unit; the output has the same unit. The last of
    ``axes`` keeps ``n // 2 + 1`` bins. ``std_dev`` is in the unit of ``x``.

    >>> rfftn([1, 2, 3, 4], [2, 2], [0, 1])
    [(10+0j), (-2+0j), (-4+0j), 0j]
    """
    xs = _n.floats(x, "x", False)
    sh = _n.sizes(shape, "shape")
    ax = _n.sizes(axes, "axes")
    out = _half_count(shape, axes)
    mid = [sh, _n.size(len(sh)), ax, _n.size(len(ax)), _n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    scratch = int(_n.lib.rm_spectralcore_rfftn_scratch_len(sh, _n.size(len(sh)), ax, _n.size(len(ax))))
    return _complex_result(_n.run("rfftn", xs, False, std_dev, mid, out, True, scratch), out)


def irfftn(
    x: Sequence[complex],
    shape: Sequence[int],
    axes: Sequence[int],
    norm: str = "backward",
    *,
    std_dev: StdDev | None = None,
) -> RealResult:
    """Inverse of :func:`rfftn`. ``shape`` is the shape of the real result.

    ``x`` is in any unit; the output has the same unit. With ``std_dev`` the call returns
    ``(value, std_dev_out)``.

    >>> irfftn([10, -2, -4, 0], [2, 2], [0, 1])
    [1.0, 2.0, 3.0, 4.0]
    """
    xs = _n.floats(x, "x", True)
    sh = _n.sizes(shape, "shape")
    ax = _n.sizes(axes, "axes")
    out = 1
    for d in sh:
        out *= d
    mid = [sh, _n.size(len(sh)), ax, _n.size(len(ax)), _n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    scratch = int(_n.lib.rm_spectralcore_irfftn_scratch_len(sh, _n.size(len(sh)), ax, _n.size(len(ax))))
    return _real_result(_n.run("irfftn", xs, True, std_dev, mid, out, False, scratch))


def hartley(x: Sequence[float], norm: str = "backward", *, std_dev: StdDev | None = None) -> RealResult:
    """Discrete Hartley transform: the sum of ``x[j] * (cos(2 pi j k / n) + sin(2 pi j k / n))``.

    ``x`` is in any unit; the output has the same unit. With ``std_dev`` the call returns
    ``(value, std_dev_out)``. The cost grows with the square of the length.

    >>> [round(v, 6) for v in hartley([1, 2, 3, 4])]
    [10.0, -4.0, -2.0, 0.0]
    """
    xs = _n.floats(x, "x", False)
    mid = [_n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    return _real_result(_n.run("hartley", xs, False, std_dev, mid, xs[1], False, None))


def inverse_hartley(x: Sequence[float], norm: str = "backward") -> list[float]:
    """Inverse of :func:`hartley` for the same ``norm``.

    >>> [round(v, 9) for v in inverse_hartley(hartley([1, 2, 3, 4]))]
    [1.0, 2.0, 3.0, 4.0]
    """
    xs = _n.floats(x, "x", False)
    mid = [_n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    return _n.run("inverse_hartley", xs, False, None, mid, xs[1], False, None)[0]


def _mdct(name: str, x: Sequence[float], window: Sequence[float], out: int | None) -> list[float]:
    xs = _n.floats(x, "x", False)
    w = _n.floats(window, "window", False)
    count = (xs[1] // 2) if out is None else 2 * xs[1]
    return _n.run(name, xs, False, None, [_n.dbl(w[0]), _n.size(w[1])], count, False, None)[0]


def mdct(x: Sequence[float], window: Sequence[float]) -> list[float]:
    """MDCT of a block of ``2N`` samples. It gives ``N`` coefficients.

    ``window`` has the same length as ``x``. ``x`` is in any unit; the output has the same unit.

    >>> [round(v, 6) for v in mdct([1, 2, 3, 4], [1, 1, 1, 1])]
    [-6.84984, -1.754904]
    """
    return _mdct("mdct", x, window, None)


def imdct(x: Sequence[float], window: Sequence[float]) -> list[float]:
    """Inverse MDCT of ``N`` coefficients. It gives a block of ``2N`` samples.

    ``window`` has ``2N`` values. Add blocks that overlap by ``N`` to get the signal back.

    >>> len(imdct([1, 2], [1, 1, 1, 1]))
    4
    """
    return _mdct("imdct", x, window, 0)


def _walsh(name: str, x: Sequence[float], order: str, norm: str) -> list[float]:
    xs = _n.floats(x, "x", False)
    mid = [_n.i32(_n.choice(_n.WALSH_ORDERS, order, "order")), _n.i32(_n.choice(_n.NORMS, norm, "norm"))]
    return _n.run(name, xs, False, None, mid, xs[1], False, None)[0]


def walsh_hadamard(
    x: Sequence[float], order: str = "natural", norm: str = "backward"
) -> list[float]:
    """Walsh-Hadamard transform. The length is a power of two. ``order`` is ``"natural"`` or ``"sequency"``.

    >>> walsh_hadamard([1, 2, 3, 4])
    [10.0, -2.0, -4.0, 0.0]
    """
    return _walsh("walsh_hadamard", x, order, norm)


def inverse_walsh_hadamard(
    x: Sequence[float], order: str = "natural", norm: str = "backward"
) -> list[float]:
    """Inverse of :func:`walsh_hadamard` for the same ``order`` and ``norm``.

    >>> inverse_walsh_hadamard(walsh_hadamard([1, 2, 3, 4]))
    [1.0, 2.0, 3.0, 4.0]
    """
    return _walsh("inverse_walsh_hadamard", x, order, norm)


# Install the generated functions after the plain implementations and result types.
_number_forms = importlib.import_module("._number_forms", __name__)

for _name in _number_forms.FORMS:
    _function = getattr(_number_forms, _name)
    _function.__module__ = __name__
    globals()[_name] = _function
