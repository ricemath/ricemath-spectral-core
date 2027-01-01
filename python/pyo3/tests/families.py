"""Independent definition replay, executed by the Rust integration test.

The caller supplies the module, tables and machine epsilon as globals.
"""

import math
import struct
from itertools import chain, starmap

m = globals()["m"]
fresh = globals()["fresh"]
trig = globals()["trig"]
eps = globals()["eps"]


def real(s):
    return list(map(float, s.split(","))) if s else []


def complex_list(s):
    v = real(s)
    return list(starmap(complex, zip(v[::2], v[1::2], strict=True)))


def flat(v):
    return [p for z in v for p in (z.real, z.imag)]


def check(actual, expected, limit):
    assert len(actual) == len(expected)
    assert all(abs(a - b) <= limit for a, b in zip(actual, expected, strict=True)), (actual, expected, limit)


counts = {}
for row in fresh.splitlines()[2:]:
    family, text, expected, _upstream, scale = row.split("\t")
    args = text.split(";")
    factor = 16
    if family == "dft":
        actual = flat(m.dft_direct(complex_list(args[2]), args[0], args[1]))
        factor = 8
    elif family == "real_transform":
        actual = m.real_transform(real(args[1]), args[0])
        factor = 48
    elif family in ("fftn", "mixed"):
        shape = list(map(int, args[0].split(",")))
        selectors = args[1].split(",")
        if family == "fftn":
            actual = m.fftn(complex_list(args[2]), shape, list(map(int, selectors)))
        else:
            actual = m.transform_axes(complex_list(args[2]), shape, selectors)
        actual = flat(actual)
    elif family == "rfftfreq":
        actual = m.rfftfreq(int(args[0]), float(args[1]))
        factor = 4
    elif family == "polar":
        v = list(map(float, args))
        a, phase, au, pu = m.polar(complex(v[0], v[1]), tuple(v[2:]))
        actual = [a, au, phase, pu]
        for value, want in zip(actual, real(expected), strict=True):
            check([value], [want], 1e-14 * (1 + abs(want)))
        counts[family] = counts.get(family, 0) + 1
        continue
    else:
        continue
    check(actual, real(expected), factor * eps * float(scale))
    counts[family] = counts.get(family, 0) + 1
assert set(counts) == {"dft", "real_transform", "fftn", "mixed", "rfftfreq", "polar"}
assert all(n >= 10 for n in counts.values())

counts = {}
for row in trig.splitlines()[2:]:
    family, text, error, expected, scale = row.split("\t")
    if error:
        continue
    norm, order, samples, extra, _length = text.split(";")
    x = real(samples)
    if family == "hartley_u":
        value, spread = m.hartley(x, norm, std_dev=real(extra))
        actual = value + spread
    elif family in ("mdct", "imdct"):
        actual = getattr(m, family)(x, real(extra))
    elif "walsh" in family:
        actual = getattr(m, family)(x, order, norm)
    else:
        actual = getattr(m, family)(x, norm)
    factor = 8 if "walsh" in family else 64
    check(actual, real(expected), factor * eps * float(scale))
    counts[family] = counts.get(family, 0) + 1
assert len(counts) == 7 and all(n >= 10 for n in counts.values())

# Each uncertainty form is checked against the columns of its plain linear map.
# Real-input spreads are real; complex-input spreads have separate real and imaginary parts.
x = [0.25, -0.5, 0.75, 1.0]
cases = [
    (m.dft_direct, (), False, True),
    (m.fft, (), False, True),
    (m.rfft, (), True, True),
    (m.irfft, (6,), False, False),
    (m.real_transform, ("dct2",), True, False),
    (m.hartley, (), True, False),
    (m.fftn, ([2, 2], [1, 0]), False, True),
    (m.rfftn, ([2, 2], [1, 0]), True, True),
    (m.irfftn, ([2, 2], [1, 0]), False, False),
    (m.transform_axes, ([2, 2], ["dct2", "fft"]), False, True),
    (m.fft_batch, ([0, 1, 4],), False, True),
]
for fn, args, real_in, complex_out in cases:
    data = x if real_in else [complex(a, a / 2) for a in x]
    sigma = [0.125 * (j + 1) for j in range(4)]
    sd = sigma if real_in else [complex(v, v / 2) for v in sigma]
    plain = fn(data, *args)
    value, uncertainty = fn(data, *args, std_dev=sd)
    assert [struct.pack("dd", z.real, z.imag) for z in plain] == [struct.pack("dd", z.real, z.imag) for z in value]
    expected = [0.0] * (len(plain) * (3 if complex_out else 1))
    for j in range(4):
        for component in (0,) if real_in else (0, 1):
            basis: list[float | complex] = [0.0] * 4
            basis[j] = 1.0 if component == 0 else 1j
            response = fn(basis, *args)
            variance = (sigma[j] * (1 if component == 0 else 0.5)) ** 2
            for k, z in enumerate(response):
                if complex_out:
                    expected[3 * k] += z.real**2 * variance
                    expected[3 * k + 1] += z.imag**2 * variance
                    expected[3 * k + 2] += z.real * z.imag * variance
                else:
                    expected[k] += z**2 * variance
    if complex_out:
        check(list(chain.from_iterable(uncertainty)), expected, 48 * eps * max(1.0, sum(sigma) ** 2))
    else:
        check(uncertainty, list(map(math.sqrt, expected)), 48 * eps * max(1.0, sum(sigma)))
    zero_value, zero = fn(data, *args, std_dev=0.0)
    assert zero_value == plain
    assert all(all(v == 0 for v in u) if complex_out else u == 0 for u in zero)

# Round trips exercise the inverse real, real N-d and shift wrappers.
for kind in ("dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4"):
    check(m.inverse_real_transform(m.real_transform(x, kind), kind), x, 48 * eps * sum(map(abs, x)))
for norm in ("backward", "forward", "ortho"):
    check(m.irfftn(m.rfftn(x, [2, 2], [0, 1], norm), [2, 2], [0, 1], norm), x, 16 * eps * sum(map(abs, x)))
assert m.ifftshift(m.fftshift(x, [2, 2], [0, 1]), [2, 2], [0, 1]) == x

for call, name in (
    (lambda: m.real_transform(x, "bad"), "kind"),
    (lambda: m.walsh_hadamard(x, "bad"), "order"),
    (lambda: m.fftn(x, [2, 2], [0, 0]), "axes"),
    (lambda: m.fftn(x, [2, 0], [0]), "shape"),
    (lambda: m.mdct(x, []), "window"),
    (lambda: m.rfftfreq(4, 0.0), "spacing"),
    (lambda: m.hartley([float("nan")]), "x"),
):
    try:
        call()
    except m.SpectralError as error:
        assert error.name == name, (error.name, name)
    else:
        raise AssertionError("missing error")
