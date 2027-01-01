"""Select generated number forms without loading an optional numeric package."""

import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from importlib import import_module
from typing import SupportsFloat, cast

from ._forms import FORMS


def _is_float32(value: object) -> bool:
    """Recognize the already imported NumPy scalar class without importing NumPy."""
    numpy = sys.modules.get("numpy")
    kind = getattr(numpy, "float32", None)
    return kind is not None and isinstance(value, kind)


def _real(value: object, *, single: bool = False) -> float:
    """Reject boolean and lossy integer conversions before entering native code."""
    if isinstance(value, bool):
        message = "bool is not a real argument"
        raise TypeError(message)
    result = float(cast("SupportsFloat", value))
    if isinstance(value, int) and (not math.isfinite(result) or int(result) != value):
        message = "integer is not exactly representable in f64"
        raise OverflowError(message)
    if isinstance(value, Fraction) and value.denominator == 1:
        return _real(value.numerator, single=single)
    if single and math.isfinite(result) and abs(result) > float.fromhex("0x1.fffffep127"):
        message = "real argument is outside f32 range"
        raise OverflowError(message)
    return result


def _factory(name: str, public: dict[str, Callable[..., object]]) -> Callable[..., object]:
    """Wrap one existing function using only the generated input metadata."""
    function = public[name]
    signature = inspect.signature(function)
    base = name.removesuffix("_f32")
    reals, ratio, single_available = FORMS.get(base, ({}, False, False))

    @wraps(function)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [
            v
            for key, sequence in reals.items()
            for v in (bound.arguments[key] if sequence else [bound.arguments[key]])
        ]
        if any(isinstance(v, bool) for v in bound.arguments.values()) or any(
            isinstance(v, bool) for v in values
        ):
            message = "bool arguments are refused"
            raise TypeError(message)
        single = name.endswith("_f32") or (
            bool(values) and single_available and all(map(_is_float32, values))
        )
        exact = not single and any(isinstance(v, int | Fraction) for v in values)
        mixed = any(isinstance(v, float) or _is_float32(v) for v in values)
        if exact and not mixed and ratio:
            # Imported lazily: the plain PyO3 path does not need the ctypes layer.
            ratio_call = cast(
                "Callable[..., object]",
                getattr(import_module("pyrmathexpmath._functions"), "_ratio_call", None),
            )
            errors = import_module("pyrmathexpmath._errors")
            try:
                return ratio_call(base, bound.arguments)
            except errors.ExpmathError as error:
                layer = sys.modules.get("pyrmathexpmath._native_pyo3")
                if layer is not None:
                    vars(layer)["_raise_for_status"](error.status, error.name, error.reason)
                raise
        if exact and not mixed and any(isinstance(v, Fraction) for v in values):
            message = f"{base} has no ratio form for its present aggregate ABI"
            raise TypeError(message)
        for key, sequence in reals.items():
            value = bound.arguments[key]
            bound.arguments[key] = (
                [_real(v, single=single and not name.endswith("_f32")) for v in value]
                if sequence
                else _real(value, single=single and not name.endswith("_f32"))
            )
        target = public[base + "_f32"] if single else function
        return target(*bound.args, **bound.kwargs)

    call.__dict__["__signature__"] = signature
    return call


def _install(public: dict[str, Callable[..., object]]) -> dict[str, Callable[..., object]]:
    """Keep raw callables as targets so precision dispatch cannot recurse."""
    return {name: _factory(name, public) for name in public}
