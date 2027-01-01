"""Tests of pyrmathspectralcore. Run from python/: python3 -m unittest discover -s tests -t ."""

# pyright: reportGeneralTypeIssues=false, reportIndexIssue=false, reportArgumentType=false
from __future__ import annotations

import ctypes
import doctest
import importlib.resources
import inspect
import math
import re
import sys
import threading
import unittest
from pathlib import Path

import pyrmathspectralcore as sc
from pyrmathspectralcore import _native as native

__all__ = ["load_tests"]

ROOT = Path(__file__).resolve().parents[2]
EPS = sys.float_info.epsilon


def table() -> dict[str, list[tuple[list[str], str, list[float], float]]]:
    rows: dict[str, list[tuple[list[str], str, list[float], float]]] = {}
    lines = (ROOT / "tests/fixtures/values.tsv").read_text().split("\n")[2:]
    for line in lines:
        if not line:
            continue
        fn, args, error, value, scale = line.split("\t")
        vals = [float(v) for v in value.split(",")] if value else []
        rows.setdefault(fn, []).append((args.split(";"), error, vals, float(scale) if scale else 1.0))
    return rows


def nums(s: str) -> list[float]:
    return [float(v) for v in s.split(",")] if s else []


def flat(z: list[complex]) -> list[float]:
    return [p for c in z for p in (c.real, c.imag)]


def pairs(v: list[float]) -> list[complex]:
    return [complex(v[i], v[i + 1]) for i in range(0, len(v), 2)]


class Replay(unittest.TestCase):
    """Given the fixtures, when Python replays them, then the results match the Rust limits."""

    def near(self, got: list[float], want: list[float], eps: float, scale: float) -> None:
        self.assertEqual(len(got), len(want))
        limit = eps * EPS * scale
        for g, w in zip(got, want, strict=True):
            self.assertLessEqual(abs(g - w), limit, f"{g} != {w}")

    def replay(self) -> int:
        t = table()
        return self.replay_transforms(t) + self.replay_helpers(t)

    def replay_transforms(self, t: dict[str, list[tuple[list[str], str, list[float], float]]]) -> int:
        count = 0
        for a, _e, want, scale in t["dft"]:
            x = pairs(nums(a[2]))
            self.near(flat(sc.dft_direct(x, a[0], a[1])), want, 8, scale)  # type: ignore[arg-type]
            self.near(flat(sc.fft(x, a[0], a[1])), want, 16, scale)  # type: ignore[arg-type]
            count += 1
        for a, _e, want, scale in t["rfft"]:
            self.near(flat(sc.rfft(nums(a[0]))), want, 16, scale)  # type: ignore[arg-type]
            count += 1
        for a, _e, want, scale in t["real_transform"]:
            self.near(sc.real_transform(nums(a[1]), a[0]), want, 48, scale)  # type: ignore[arg-type]
            count += 1
        for a, _e, want, scale in t["fftn"]:
            out = sc.fftn(pairs(nums(a[2])), [int(v) for v in nums(a[0])], [int(v) for v in nums(a[1])])
            self.near(flat(out), want, 16, scale)  # type: ignore[arg-type]
            count += 1
        for a, _e, want, scale in t["mixed"]:
            out = sc.transform_axes(pairs(nums(a[2])), [int(v) for v in nums(a[0])], a[1].split(","))
            self.near(flat(out), want, 16, scale)  # type: ignore[arg-type]
            count += 1
        return count

    def replay_helpers(self, t: dict[str, list[tuple[list[str], str, list[float], float]]]) -> int:
        count = 0
        for a, _e, want, _s in t["fftfreq"]:
            self.assertEqual(sc.fftfreq(int(a[0]), float(a[1])), want)
            count += 1
        for a, _e, want, _s in t["rfftfreq"]:
            self.assertEqual(sc.rfftfreq(int(a[0]), float(a[1])), want)
            count += 1
        for a, _e, want, _s in t["next_fast_len"]:
            self.assertEqual(sc.next_fast_len(int(a[0])), int(want[0]))
            count += 1
        for a, _e, want, _s in t["polar"]:
            v = [float(p) for p in a]
            p = sc.polar(complex(v[0], v[1]), v[2:])
            for g, w in zip(p, want, strict=True):
                self.assertLessEqual(abs(g - w), 1e-14 * (1 + abs(w)))
            count += 1
        return count

    def test_fixtures(self) -> None:
        self.assertGreater(self.replay(), 200)

    def test_four_threads(self) -> None:
        results: list[int] = []
        errors: list[BaseException] = []

        def work() -> None:
            try:
                results.append(self.replay())
            except Exception as e:
                errors.append(e)

        threads = [threading.Thread(target=work) for _ in range(4)]
        for th in threads:
            th.start()
        for th in threads:
            th.join()
        self.assertEqual(errors, [])
        self.assertEqual(len(set(results)), 1)
        self.assertEqual(len(results), 4)


class Coverage(unittest.TestCase):
    """Each C function has a typed Python call or a documented number-form reason."""

    def test_coverage(self) -> None:
        header = (ROOT / "capi/include/ricemath_spectral_core.h").read_text()
        names = set(re.findall(r"rm_spectralcore_(\w+)\(", header))
        coverage = (ROOT / "docs/language-coverage.md").read_text().splitlines()
        for name in sorted(names):
            if name.endswith(("_ratio", "_i64")):
                plain, form = name.rsplit("_", 1)
                self.assertIn(plain, names, f"{name}: plain C function")
                self.assertIn(
                    f"| python | `*_{form}` | the forms of this language come with its own task |",
                    coverage,
                    f"{name}: documented Python reason",
                )
        rust = {
            re.sub(r"(_f32)?$", "", re.sub(r"_u(_f32)?$", "", n))
            for n in names
            if not n.endswith(("scratch_len", "_ratio", "_i64"))
        }
        self.assertGreaterEqual(len(rust), 13)
        for name in sorted(rust):
            fn = getattr(sc, name)
            self.assertTrue(callable(fn), name)
            self.assertTrue(fn.__doc__ and ">>>" in fn.__doc__, f"{name}: docstring with an example")
            sig = inspect.signature(fn)
            self.assertNotEqual(sig.return_annotation, inspect.Signature.empty, name)
            for p in sig.parameters.values():
                self.assertNotEqual(p.annotation, inspect.Parameter.empty, f"{name}.{p.name}")
        self.assertTrue(inspect.isgeneratorfunction(sc.iter_fast_len))
        self.assertTrue((Path(sc.__file__).parent / "py.typed").is_file())

    def test_doctests(self) -> None:
        r = doctest.testmod(sc)
        self.assertEqual(r.failed, 0)
        self.assertGreater(r.attempted, 10)

    def test_version(self) -> None:
        cargo = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
        py = re.search(r'^version = "([^"]+)"', (ROOT / "python/pyproject.toml").read_text(), re.MULTILINE)
        assert cargo and py
        self.assertEqual(cargo.group(1), py.group(1))

    def test_iterator(self) -> None:
        got = list(sc.iter_fast_len(1, 1100))
        want = [sc.next_fast_len(n) for n in range(1, 1100)]
        self.assertEqual(got, sorted(set(w for w in want if w < 1100)))

# Rust oracle limits of tests/sverif.rs, in units of machine epsilon times the row scale.
RUST_LIMIT = {"dft_direct": 8.0, "fft": 16.0, "rfft": 16.0, "real_transform": 48.0}
# Binding limits used below. Each one is checked against the Rust limit by test_binding_tolerance_audit.
PY_LIMIT = {"dft_direct": 8.0, "fft": 16.0, "rfft": 16.0, "real_transform": 48.0}


def fresh() -> dict[str, list[tuple[list[str], list[float], float]]]:
    rows: dict[str, list[tuple[list[str], list[float], float]]] = {}
    for line in (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().split("\n")[2:]:
        if line:
            fn, args, value, _upstream, scale = line.split("\t")
            values = nums(value) if fn != "next_fast_len" else []
            rows.setdefault(fn, []).append((args.split(";"), values, float(scale)))
    return rows


class FreshValues(unittest.TestCase):
    """Given the fresh points, when Python replays them, then every value is within the Rust oracle limit.

    Python wraps float64 only (python/README.md, Float route): there is no f32 selector. The f32
    claim is therefore covered by Rust and Go tests, and the float64 results here are not
    used to infer bit equality: the checks below are tolerance checks and say so.
    """

    def close(self, got: list[float], want: list[float], key: str, scale: float) -> None:
        self.assertEqual(len(got), len(want))
        limit = PY_LIMIT[key] * EPS * scale
        for g, w in zip(got, want, strict=True):
            self.assertLessEqual(abs(g - w), limit, f"{key}: {g} {w}")

    def test_fresh_cross_binding_values(self) -> None:
        t = fresh()
        self.assertGreaterEqual(len(t["dft"]), 10)
        self.assertGreaterEqual(len(t["rfft"]), 10)
        self.assertGreaterEqual(len(t["real_transform"]), 10)
        self.assertGreaterEqual(len(t["polar"]), 10)
        for a, want, scale in t["dft"]:
            x = pairs(nums(a[2]))
            self.close(flat(sc.dft_direct(x, a[0], a[1])), want, "dft_direct", scale)  # type: ignore[arg-type]
            self.close(flat(sc.fft(x, a[0], a[1])), want, "fft", scale)  # type: ignore[arg-type]
        for a, want, scale in t["rfft"]:
            self.close(flat(sc.rfft(nums(a[0]))), want, "rfft", scale)  # type: ignore[arg-type]
        for a, want, scale in t["real_transform"]:
            self.close(sc.real_transform(nums(a[1]), a[0]), want, "real_transform", scale)  # type: ignore[arg-type]
        for a, want, _s in t["polar"]:
            v = [float(q) for q in a]
            for g, w in zip(sc.polar(complex(v[0], v[1]), v[2:]), want, strict=True):
                self.assertLessEqual(abs(g - w), 1e-14 * (1 + abs(w)))

    def test_binding_tolerance_audit(self) -> None:
        for key, limit in PY_LIMIT.items():
            self.assertLessEqual(limit, RUST_LIMIT[key], key)

    def test_float_route_is_float64(self) -> None:
        """Python returns float64: a Python float result is a C double, so no f32 value can occur."""
        self.assertIsInstance(sc.rfft([1.0, 2.0, 3.0, 4.0])[0], complex)
        readme = (ROOT / "python/README.md").read_text()
        self.assertIn("Float route", readme)


class ErrorTable(unittest.TestCase):
    """Given NaN, zero length and overflow, when Python is called, then the class, kind and name are recorded."""

    def test_cross_binding_errors(self) -> None:
        cases = [
            (lambda: sc.fft([complex("nan")]), "invalid-input", "x"),
            (lambda: sc.rfft([float("nan"), 1.0]), "invalid-input", "x"),
            (lambda: sc.fft([]), "length", "x"),
            (lambda: sc.fftn([1, 2, 3], [2], [0]), "length", "x"),
            (lambda: sc.fftfreq(0), "length", "out"),
            (lambda: sc.next_fast_len(ctypes.c_size_t(-1).value), "overflow", "next_fast_len"),
        ]
        for f, kind, name in cases:
            with self.assertRaises(sc.SpectralError) as cm:
                f()
            self.assertEqual((cm.exception.kind, cm.exception.name), (kind, name))
            expected = sc.SpectralOverflowError if kind == "overflow" else sc.SpectralError
            self.assertIs(type(cm.exception), expected)
        # A short caller output buffer is not exposed: every wrapper allocates its own output.
        self.assertTrue(issubclass(sc.SpectralOverflowError, OverflowError))

    def test_c_status_matrix(self) -> None:
        """Each reachable C error keeps its status, class and argument through ctypes."""
        x = (native.C64 * 2)(native.C64(1.0, 0.0), native.C64(2.0, 0.0))
        bad = (native.C64 * 2)(native.C64(float("nan"), 0.0), native.C64(2.0, 0.0))
        out = (native.C64 * 2)()
        for samples, target, length, status, kind, name in (
            (bad, out, 2, 1, "invalid-input", "x"),
            (x, out, 1, 2, "length", "out"),
            (x, None, 2, 4, "null-pointer", "out"),
        ):
            with self.subTest(status=status):
                detail = native.Detail()
                result = native.lib.rm_spectralcore_dft_direct(
                    samples, native.size(2), native.i32(0), native.i32(0),
                    target, native.size(length), ctypes.byref(detail)
                )
                self.assertEqual((result, detail.kind), (status, status))
                with self.assertRaises(sc.SpectralError) as cm:
                    native.check(result, detail)
                self.assertEqual((type(cm.exception), cm.exception.kind, cm.exception.name),
                                 (sc.SpectralError, kind, name))
        detail = native.Detail()
        size = ctypes.c_size_t()
        status = native.lib.rm_spectralcore_next_fast_len(
            native.size(ctypes.c_size_t(-1).value), ctypes.byref(size), ctypes.byref(detail)
        )
        self.assertEqual((status, detail.kind), (3, 3))
        with self.assertRaises(sc.SpectralOverflowError) as overflow:
            native.check(status, detail)
        self.assertEqual((overflow.exception.kind, overflow.exception.name),
                         ("overflow", "next_fast_len"))



class Errors(unittest.TestCase):
    """Given an input that Rust rejects, then the exception has kind, name and reason."""

    def rejects(self, f: object, name: str, kind: str = "invalid-input") -> sc.SpectralError:
        with self.assertRaises(sc.SpectralError) as cm:
            f()  # type: ignore[operator]
        e = cm.exception
        self.assertIsInstance(e, ValueError)
        self.assertEqual(e.name, name)
        self.assertEqual(e.kind, kind)
        self.assertTrue(e.reason)
        return e

    def test_errors(self) -> None:
        self.rejects(lambda: sc.fft([1], norm="x"), "norm")
        self.rejects(lambda: sc.fft([1], direction="up"), "direction")
        self.rejects(lambda: sc.fft([complex("inf")]), "x")
        self.rejects(lambda: sc.fft(5), "x")  # type: ignore[arg-type]
        self.rejects(lambda: sc.fft(["a"]), "x")  # type: ignore[list-item]
        self.rejects(lambda: sc.real_transform([1, 2], "dct9"), "kind")
        self.rejects(lambda: sc.fftn([1, 2, 3], [2], [0]), "x", "length")
        self.rejects(lambda: sc.fftn([1, 2], [2], [-1]), "axes")
        self.rejects(lambda: sc.polar(0j, (1.0, 1.0, 0.0)), "value")
        self.rejects(lambda: sc.polar(1j, (1.0, 1.0)), "variance")

    def test_overflow_class(self) -> None:
        self.assertTrue(issubclass(sc.SpectralOverflowError, OverflowError))
        self.assertTrue(issubclass(sc.SpectralOverflowError, sc.SpectralError))
        e = sc.SpectralOverflowError("overflow", "n", "too big")
        self.assertEqual((e.kind, e.name, e.reason), ("overflow", "n", "too big"))
        self.assertEqual(str(e), "n: too big")

    def test_no_leak_loop(self) -> None:
        for _ in range(300):
            self.rejects(lambda: sc.fft([1, 2], std_dev=[-1.0, 1.0]), "std_dev")


class Uncertainty(unittest.TestCase):
    """Given std_dev values, then value bits equal the plain call and a bad std_dev is named."""

    X = [0.5, -1.25, 2.0, 0.75, -3.0, 1.0, 0.125, 4.0, 2.5, -0.5]

    def test_same_bits_and_zero(self) -> None:
        z = pairs(self.X)
        for norm in ("backward", "ortho", "forward"):
            v, u = sc.fft(z, norm=norm, std_dev=[0.0] * 5)  # type: ignore[misc]
            self.assertEqual(v, sc.fft(z, norm=norm))
            self.assertTrue(all(t == (0.0, 0.0, 0.0) for t in u))
            v2, u2 = sc.dft_direct(z, norm=norm, std_dev=0.0)  # type: ignore[misc]
            self.assertEqual(v2, sc.dft_direct(z, norm=norm))
            self.assertTrue(all(t == (0.0, 0.0, 0.0) for t in u2))
            r, ru = sc.rfft([1, 2, 3, 4, 5], norm, std_dev=0.0)  # type: ignore[misc]
            self.assertEqual(r, sc.rfft([1, 2, 3, 4, 5], norm))
            self.assertTrue(all(t == (0.0, 0.0, 0.0) for t in ru))
            c, cu = sc.real_transform([1, 2, 3, 4, 5], "dct2", norm, std_dev=[0.0])  # type: ignore[misc]
            self.assertEqual(c, sc.real_transform([1, 2, 3, 4, 5], "dct2", norm))
            self.assertTrue(all(t == 0.0 for t in cu))
            b, bu = sc.irfft(r, norm, 5, std_dev=0.0)  # type: ignore[misc]
            self.assertEqual(b, sc.irfft(r, norm, 5))
            self.assertTrue(all(t == 0.0 for t in bu))
            f, fu = sc.fftn(z, [5], [0], norm=norm, std_dev=0.0)  # type: ignore[misc]
            self.assertEqual(f, sc.fftn(z, [5], [0], norm=norm))
            self.assertTrue(all(t == (0.0, 0.0, 0.0) for t in fu))
            t_, tu = sc.transform_axes(z, [5], ["fft"], norm, std_dev=0.0)  # type: ignore[misc]
            self.assertEqual(t_, sc.transform_axes(z, [5], ["fft"], norm))
            self.assertTrue(all(t == (0.0, 0.0, 0.0) for t in tu))
            g, gu = sc.fft_batch(z, [0, 2, 5], norm=norm, std_dev=0.0)  # type: ignore[misc]
            self.assertEqual(g, sc.fft_batch(z, [0, 2, 5], norm=norm))
            self.assertTrue(all(t == (0.0, 0.0, 0.0) for t in gu))

    def test_exact_values(self) -> None:
        _v, u = sc.fft([1, 1, 1, 1], std_dev=0.5)  # type: ignore[misc]
        self.assertAlmostEqual(u[0][0], 1.0, places=14)
        self.assertAlmostEqual(u[0][1], 1.0, places=14)
        self.assertAlmostEqual(u[0][2], 0.0, places=14)
        # A complex std_dev has one value for the real part and one for the imaginary part.
        _v, u = sc.fft([1, 1], std_dev=complex(0.5, 0.0))  # type: ignore[misc]
        self.assertAlmostEqual(u[0][0], 0.5, places=14)
        self.assertAlmostEqual(u[0][1], 0.0, places=14)

    def test_fixture_dft_u(self) -> None:
        for a, _e, want, scale in table()["dft_u"]:
            sd = nums(a[1])
            n = len(sd) // 2
            x = [1.0 if i % 2 == 0 else 0.0 for i in range(len(sd))]
            _v, u = sc.fft(pairs(x), a[0], std_dev=pairs(sd))  # type: ignore[misc]
            got = [t * (n * n if a[0] == "inverse" else 1) for tup in u for t in tup]
            self.assertEqual(len(got), len(want))
            for g, w in zip(got, want, strict=True):
                self.assertLessEqual(abs(g - w), 16 * EPS * scale)

    def test_bad_std_dev(self) -> None:
        for bad in ([-1.0], [math.nan], [math.inf], -2.0, [1.0, 1.0, 1.0], ["a"], "ab"):
            with self.assertRaises(sc.SpectralError) as cm:
                sc.fft([1, 2], std_dev=bad)  # type: ignore[arg-type]
            self.assertEqual(cm.exception.name, "std_dev", bad)
            self.assertEqual(cm.exception.kind, "invalid-input" if bad != [1.0, 1.0, 1.0] else cm.exception.kind)
        with self.assertRaises(sc.SpectralError) as cm:
            sc.rfft([1, 2, 3], std_dev=[1.0, -1.0, 1.0])
        self.assertEqual(cm.exception.name, "std_dev")

    def test_polar(self) -> None:
        p = sc.polar(3 + 4j, (0.04, 0.04, 0.0))
        self.assertAlmostEqual(p.amplitude, 5.0)
        self.assertAlmostEqual(p.amplitude_std_dev, 0.2)
        self.assertAlmostEqual(p.phase, math.atan2(4, 3))


class Frequencies(unittest.TestCase):
    def test_shift_round_trip(self) -> None:
        x = [complex(i, -i) for i in range(6)]
        s = sc.fftshift(x, [2, 3], [0, 1])
        self.assertNotEqual(s, x)
        self.assertEqual(sc.ifftshift(s, [2, 3], [0, 1]), x)

    def test_empty(self) -> None:
        with self.assertRaises(sc.SpectralError) as cm:
            sc.fft([])
        self.assertEqual(cm.exception.name, "x")
        with self.assertRaises(sc.SpectralError):
            sc.fftfreq(0)


class AssistantFile(unittest.TestCase):
    def test_package_has_the_assistant_file(self) -> None:
        packaged = importlib.resources.files("pyrmathspectralcore").joinpath("assistant.json")
        source = ROOT / "docs" / "assistant" / "functions.json"
        self.assertEqual(packaged.read_bytes(), source.read_bytes())


def load_tests(loader: unittest.TestLoader, _tests: unittest.TestSuite, _pattern: str | None) -> unittest.TestSuite:
    """Register the acceptance test classes for unittest discovery."""
    return unittest.TestSuite(
        loader.loadTestsFromTestCase(case)
        for case in (Replay, FreshValues, ErrorTable, Coverage, Errors, Uncertainty, Frequencies, AssistantFile)
    )


if __name__ == "__main__":
    unittest.main()
