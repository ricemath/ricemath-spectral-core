"""Select numeric forms without importing an optional array package."""

from __future__ import annotations

import inspect
import math
import sys
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from fractions import Fraction
from functools import wraps
from typing import Any, SupportsFloat

from . import _native as _n

RealInput = float | int | Fraction | SupportsFloat
ComplexInput = complex | RealInput


def _leaves(value: Any, name: str) -> Iterator[Any]:
    if value is None:
        return
    if isinstance(value, (str, bytes)):
        raise _n.error("invalid-input", name, "must hold numbers")
    try:
        iterator = iter(value)
    except TypeError:
        yield value
    else:
        for item in iterator:
            yield from _leaves(item, name)


def _checked(value: ComplexInput, name: str) -> None:
    if isinstance(value, bool):
        raise _n.error("invalid-input", name, "bool is not a real number")
    if isinstance(value, int):
        try:
            rounded = float(value)
        except OverflowError:
            raise _n.error("invalid-input", name, "integer must fit exactly in f64") from None
        if int(rounded) != value:
            raise _n.error("invalid-input", name, "integer must fit exactly in f64")
    if isinstance(value, Fraction):
        try:
            rounded = float(value)
        except OverflowError:
            raise _n.error("overflow", name, "ratio must fit in f64") from None
        if not math.isfinite(rounded):
            raise _n.error("overflow", name, "ratio must fit in f64")


@contextmanager
def select(name: str, values: dict[str, Any], forms: tuple[str, str, str]) -> Iterator[None]:
    """Check integers and select one precision for all real arguments of a call."""
    leaves = [(key, item) for key, value in values.items() for item in _leaves(value, key)]
    for key, item in leaves:
        _checked(item, key)
    numpy = sys.modules.get("numpy")
    small_types = () if numpy is None else (numpy.float32, numpy.complex64)
    small = bool(leaves) and all(isinstance(item, small_types) for _, item in leaves)
    if small and forms[0] == "-":
        raise _n.error("invalid-input", name, "no f32 form in the shared list")
    if small and any(not math.isfinite(abs(complex(item))) for _, item in leaves):
        raise _n.error("overflow", name, "input must fit in f32")
    samples = values.get("x", ())
    exact = forms[1] != "-" and values.get("std_dev") is None and isinstance(samples, (list, tuple)) and bool(samples)
    exact = exact and all(isinstance(item, (int, Fraction)) for item in samples)
    state = _n.NumberForm(small, samples if exact else None)
    token = _n.number_form.set(state)
    try:
        yield
    finally:
        _n.number_form.reset(token)


def wrap(original: Callable[..., Any], forms: tuple[str, str, str]) -> Callable[..., Any]:
    """Add numeric dispatch while preserving the public call signature and documentation."""
    signature = inspect.signature(original)
    numeric_names = {"x", "window", "spacing", "value", "variance", "std_dev"}

    @wraps(original)
    def dispatched(*args: Any, **kwargs: Any) -> Any:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = {key: value for key, value in bound.arguments.items() if key in numeric_names}
        with select(original.__name__, values, forms):
            return original(*args, **kwargs)

    return dispatched
