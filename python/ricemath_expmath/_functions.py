"""Generate Python calls with the Rust parameter names and mutable buffers."""

import ctypes as ct
from collections.abc import Callable
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, Detail, kind_type

FUNCTIONS = {
    "cf_terms": "x terms",
    "convergents": "terms p q",
    "cf_value": "terms",
    "lll_reduce": "basis dim",
    "hermite_normal_form": "a cols",
    "smith_normal_form": "a cols diag",
    "integer_kernel": "a cols kernel",
    "solve_integer": "a cols b x",
    "pade": "c num den work",
    "pade_eval": "num den x",
    "series_reciprocal": "f out",
    "series_exp": "f out",
    "series_log": "f out",
    "pslq": "x max_coeff max_iter rel",
}


def buffer(ctype: type, value: list, kind: str, parameter: str) -> ct.Array:
    """Copy a sequence into disjoint native storage, rejecting integer overflow."""
    if kind.startswith(("i", "u")) and any(ctype._type_(v).value != v for v in value):
        raise OverflowError(parameter)
    return (ctype._type_ * len(value))(*value)


def factory(name: str, params: str) -> Callable[..., object]:
    """Create a callable that owns every buffer and error detail for its call."""
    base = name.removesuffix("_f32")
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in FUNCTIONS[base].split()]
    )

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        native, outputs, buffers = [], [], []
        for declaration in params.split():
            parameter, kind = declaration.split(":")
            ctype = kind_type(kind, name)
            if parameter.endswith("_len"):
                native.append(len(bound[parameter[:-4]]))
            elif parameter in bound:
                value = bound[parameter]
                if kind.endswith(("_in", "_out")):
                    array = buffer(ctype, value, kind, parameter)
                    native.append(array)
                    if kind.endswith("_out"):
                        buffers.append((value, array))
                else:
                    converted = ctype(value)
                    if kind != "num" and converted.value != value:
                        raise OverflowError(parameter)
                    native.append(converted)
            else:
                output = ctype._type_()
                outputs.append(output)
                native.append(ct.byref(output))
        detail = Detail()
        code = getattr(LIB, "rm_expmath_" + name)(*native, ct.byref(detail))
        for value, array in buffers:
            value[:] = array[:]
        check(code, detail)
        result = [out.value for out in outputs]
        if base == "cf_terms":
            return result[0], bool(result[1])
        return result[0] if result else None

    call.__name__, call.__doc__, call.__signature__ = (
        name,
        f"Call {base}; output buffers are updated in place.",
        signature,
    )
    return call


PUBLIC = {
    name: factory(name, params)
    for name, params in PROTOTYPES
    if name.removesuffix("_f32") in FUNCTIONS
}
# Integer-only core functions have no float parameter and share the same ABI.
for _name in ("convergents", "lll_reduce"):
    PUBLIC[_name + "_f32"] = factory(_name, dict(PROTOTYPES)[_name])
    PUBLIC[_name + "_f32"].__name__ = _name + "_f32"
