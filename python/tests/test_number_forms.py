"""Number dispatch must follow the shared registry without changing plain results."""

from __future__ import annotations

import csv
import ctypes
import inspect
import subprocess
import sys
import unittest
from fractions import Fraction
from pathlib import Path

import pyrmathspectralcore as sc

ROOT = Path(__file__).resolve().parents[2]


class NumberForms(unittest.TestCase):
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
        for fn, rest in ((sc.rfft, ()), (sc.rfftn, ([2], [0]))):
            for values in ([2**53 + 1, 0], [2**53 + 1, 0.0]):
                with self.subTest(function=fn.__name__, values=values), self.assertRaises(sc.SpectralError):
                    fn(values, *rest)
            self.assertEqual(fn([2**53 + 2, 0], *rest), fn([float(2**53 + 2), 0.0], *rest))

    def test_ratio_examples(self) -> None:
        for fn, rest in ((sc.rfft, ()), (sc.rfftn, ([2, 2], [0, 1]))):
            want = fn([1.0, 2.0, 3.0, 4.0], *rest)
            self.assertEqual(fn([1, 2, 3, 4], *rest), want)
            self.assertEqual(fn([Fraction(i) for i in range(1, 5)], *rest), want)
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
        self.assertEqual(list(inspect.signature(sc.rfft).parameters), ["x", "norm", "std_dev"])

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
