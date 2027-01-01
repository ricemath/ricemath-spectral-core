"""Number dispatch must follow the shared registry without changing plain results."""

from __future__ import annotations

import csv
import ctypes
import inspect
import subprocess
import sys
import unittest
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from typing import Any, cast

import pyrmathspectralcore as sc

ROOT = Path(__file__).resolve().parents[2]


def _f32_arguments(fn: Callable[..., Any], args: tuple[Any, ...]) -> inspect.BoundArguments:
    """Convert the real arguments while keeping shape and axis arguments intact."""
    import numpy as np

    bound = inspect.signature(fn).bind(*args)
    for key, value in bound.arguments.items():
        if key in ("x", "window", "spacing", "value", "variance"):
            if isinstance(value, list):
                bound.arguments[key] = [
                    np.complex64(v) if isinstance(v, complex) else np.float32(v) for v in value
                ]
            else:
                bound.arguments[key] = (
                    np.complex64(value) if isinstance(value, complex) else np.float32(value)
                )
    return bound


class TestNumberForms(unittest.TestCase):
    def test_registry_coverage(self) -> None:
        from pyrmathspectralcore import _number_forms

        with (ROOT / "docs/number-forms.tsv").open() as stream:
            rows = list(csv.DictReader(stream, delimiter="\t"))
        for row in rows:
            if row["f64"] == "-":
                continue
            with self.subTest(function=row["function"]):
                self.assertIn(row["function"], _number_forms.FORMS)
                self.assertEqual(_number_forms.FORMS[row["function"]], (row["f32"], row["ratio"], row["integer"]))
                self.assertTrue(callable(getattr(sc, row["function"])))

    def test_rounded_integer_limit(self) -> None:
        for name, rest in (("rfft", ()), ("rfftn", ([2], [0]))):
            fn = getattr(sc, name)
            for values in ([2**53 + 1, 0], [2**53 + 1, 0.0]):
                with self.subTest(function=fn.__name__, values=values), self.assertRaises(sc.SpectralError):
                    fn(values, *rest)
            self.assertEqual(fn([2**53 + 2, 0], *rest), fn([float(2**53 + 2), 0.0], *rest))

    def test_ratio_examples(self) -> None:
        from unittest.mock import patch

        from pyrmathspectralcore import _native

        for name, rest in (("rfft", ()), ("rfftn", ([2, 2], [0, 1]))):
            fn = getattr(sc, name)
            want = fn([1.0, 2.0, 3.0, 4.0], *rest)
            symbol = "rm_spectralcore_" + fn.__name__ + "_ratio"
            with patch.object(_native.lib, symbol, wraps=getattr(_native.lib, symbol)) as native:
                self.assertEqual(fn([1, 2, 3, 4], *rest), want)
                self.assertEqual(fn([Fraction(i) for i in range(1, 5)], *rest), want)
                self.assertEqual(native.call_count, 2)
        self.assertEqual(sc.rfft([Fraction(1, 2), Fraction(3, 2)]), sc.rfft([0.5, 1.5]))
        with self.assertRaises(ZeroDivisionError):
            Fraction(1, 0)

    def test_bool_refused(self) -> None:
        for call in (lambda: sc.rfft([True, False]), lambda: sc.fftfreq(2, True), lambda: sc.fft([True])):
            with self.assertRaises(sc.SpectralError):
                call()

    def test_no_numpy_import(self) -> None:
        result = subprocess.run(
            [sys.executable, "-c", "import sys; import pyrmathspectralcore; assert 'numpy' not in sys.modules"],
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_signatures(self) -> None:
        from pyrmathspectralcore import _number_forms

        for name, original in _number_forms._originals.items():
            with self.subTest(function=name):
                wrapped = getattr(sc, name)
                self.assertEqual(inspect.signature(wrapped), inspect.signature(original))
                self.assertEqual(wrapped.__name__, original.__name__)
                self.assertEqual(wrapped.__module__, original.__module__)
                self.assertEqual(wrapped.__doc__, original.__doc__)

    def test_uncertainty_deferrals(self) -> None:
        """Each deferred Rust form has a plain C call and no uncertainty C export."""
        import re

        header = (ROOT / "capi/include/ricemath_spectral_core.h").read_text()
        exports = set(re.findall(r"rm_spectralcore_(\w+)\(", header))
        page = (ROOT / "python/README.md").read_text()
        section = page.split("### Forms with uncertainty that are not in this language yet\n", 1)[1]
        section = section.split("\n## ", 1)[0]
        deferred = set(re.findall(r"^\| `(\w+)` \| not exported; the C form comes with its own task \|$",
                                   section, re.MULTILINE))
        with (ROOT / "docs/number-forms.tsv").open() as stream:
            rows = list(csv.DictReader(stream, delimiter="\t"))
        missing = {row["function"] + "_u" for row in rows
                   if row["uncertain"] == "yes" and row["function"] + "_u" not in exports}
        self.assertEqual(deferred, missing)
        for name in deferred:
            self.assertTrue(name.endswith("_u"), name)
            self.assertIn(name.removesuffix("_u"), exports)
            self.assertNotIn(name + "_f32", exports)

    def test_native_f32(self) -> None:
        import numpy as np

        from pyrmathspectralcore import _native as native

        x = [np.float32(v) for v in (1, 2, 3, 4)]
        out = (ctypes.c_float * 6)()
        work = (ctypes.c_float * (2 * native.scratch_fft(4)))()
        detail = native.Detail()
        status = native.lib.rm_spectralcore_rfft_f32(
            (ctypes.c_float * 4)(*x), native.size(4), native.i32(0), out, native.size(3),
            work, native.size(len(work) // 2), ctypes.byref(detail),
        )
        native.check(status, detail)
        self.assertEqual(sc.rfft(x), native.complex_list(list(out), 3))
        self.assertEqual(sc.rfft(x), sc.rfft([1.0, 2.0, 3.0, 4.0]))
        with self.assertRaises(sc.SpectralError):
            sc.rfft([np.float32(float("inf"))])

    def test_each_example_and_f32_export(self) -> None:
        """Given each registry row, its example must reach the named C precision."""
        import ast
        import re
        from unittest.mock import patch

        import numpy as np

        from pyrmathspectralcore import _native, _number_forms

        missing: dict[str, tuple[Any, ...]] = {
            "fft": ([1.0, 2.0, 3.0, 4.0],),
            "dft_direct": ([1.0, 2.0, 3.0, 4.0],),
            "fftn": ([1.0, 2.0, 3.0, 4.0], [2, 2], [0, 1]),
            "irfft": ([10.0, -2 + 2j, -2.0],),
            "irfftn": ([10.0, -2.0, -4.0, 0.0], [2, 2], [0, 1]),
            "transform_axes": ([1.0, 2.0, 3.0, 4.0], [2, 2], ["fft", "none"]),
            "fft_batch": ([1.0, 2.0, 3.0, 4.0], [0, 2, 4]),
            "polar": (3 + 4j, [0.0, 0.0, 0.0]),
        }
        with (ROOT / "docs/number-forms.tsv").open() as stream:
            rows = list(csv.DictReader(stream, delimiter="\t"))
        header = (ROOT / "capi/include/ricemath_spectral_core.h").read_text()
        exports = set(re.findall(r"rm_spectralcore_(\w+)\(", header))
        page = (ROOT / "python/README.md").read_text()
        for row in rows:
            if row["f64"] == "-":
                continue
            name = row["function"]
            if row["example"]:
                text = re.sub(r"&mut \[.*?\]", "None", row["example"])
                text = text.replace("&[", "[")
                text = re.sub(r"\[([^][;]+); (\d+)\]", lambda m: "[" + ", ".join([m[1]] * int(m[2])) + "]", text)
                text = re.sub(r"\w+::(\w+)", lambda m: repr(m[1].lower()), text)
                args = tuple(value for value in ast.literal_eval("(" + text + ",)") if value is not None)
                if name == "fftfreq":
                    match = re.search(r"&mut \[0\.0; (\d+)\]", row["example"])
                    if match is None:
                        self.fail("fftfreq example must give an output length")
                    count = int(match[1])
                    args = (count, *args)
            else:
                args = missing[name]
            with self.subTest(function=name):
                fn = getattr(sc, name)
                plain = _number_forms._originals[name](*args)
                self.assertEqual(fn(*args), plain)
                bound = _f32_arguments(fn, args)
                symbol = "rm_spectralcore_" + name + "_f32"
                with patch.object(_native.lib, symbol, wraps=getattr(_native.lib, symbol)) as native:
                    small = fn(*bound.args, **bound.kwargs)
                    native.assert_called_once()
                np.testing.assert_allclose(small, plain, atol=2e-5, rtol=2e-5)
                if row["uncertain"] != "-":
                    if name + "_u" not in exports:
                        self.assertIn(
                            f"| `{name}_u` | not exported; the C form comes with its own task |", page,
                        )
                        continue
                    samples = args[0]
                    if not isinstance(samples, list):
                        self.fail("uncertainty examples must use a sample list")
                    count = len(samples)
                    with patch.object(_native.lib, symbol.replace("_f32", "_u_f32"),
                                      wraps=getattr(_native.lib, symbol.replace("_f32", "_u_f32"))) as native:
                        value, uncertainty = fn(*bound.args, **bound.kwargs, std_dev=[np.float32(0)] * count)
                        native.assert_called_once()
                    self.assertEqual(value, small)
                    self.assertTrue(all(np.all(np.asarray(item) == 0) for item in uncertainty))

    def test_native_zero_denominator(self) -> None:
        """Python rejects zero denominators before dispatch; the C boundary rejects them too."""
        from pyrmathspectralcore import _native as native

        ratios = (native.Ratio * 1)(native.Ratio(1, 0))
        out = (ctypes.c_double * 2)()
        work = (ctypes.c_double * 2)()
        scratch = (ctypes.c_double * 128)()
        detail = native.Detail()
        status = native.lib.rm_spectralcore_rfft_ratio(
            ratios, native.size(1), native.i32(0), out, native.size(1),
            scratch, native.size(64), work, native.size(1), ctypes.byref(detail),
        )
        with self.assertRaises(sc.SpectralError):
            native.check(status, detail)

    def test_mixed_inputs_and_context_reset(self) -> None:
        import numpy as np

        from pyrmathspectralcore import _native as native

        self.assertEqual(sc.rfft([Fraction(1, 2), 1.5]), sc.rfft([0.5, 1.5]))
        self.assertEqual(sc.rfft([np.float32(1), 2.0]), sc.rfft([1.0, 2.0]))
        with self.assertRaises(sc.SpectralError):
            sc.rfft([np.float32(1)], norm="bad")
        self.assertFalse(native.number_form.get().small)
        with self.assertRaises(sc.SpectralError):
            sc.rfft([])
        with self.assertRaises(sc.SpectralError):
            cast(Callable[..., Any], sc.rfft)(5)
        value, uncertainty = sc.rfft([np.float32(1), np.float32(2)], std_dev=np.float32(0))
        self.assertEqual(value, sc.rfft([np.float32(1), np.float32(2)]))
        self.assertEqual(uncertainty, [(0.0, 0.0, 0.0)] * 2)


if __name__ == "__main__":
    unittest.main()
