"""Generate Python calls with the Rust parameter names and mutable buffers."""

import ctypes as ct
from collections.abc import Callable, Sequence
from fractions import Fraction
from inspect import Parameter, Signature
from typing import cast

from ._errors import check
from ._native import LIB, PROTOTYPES, Detail, Ratio, argument

PARAMETERS = (
    "cf_terms:x terms;convergents:terms p q;cf_value:terms;lll_reduce:basis dim;"
    "hermite_normal_form:a cols;smith_normal_form:a cols diag;integer_kernel:a cols kernel;"
    "solve_integer:a cols b x;pade:c num den work;pade_eval:num den x;"
    "series_reciprocal:f out;series_exp:f out;series_log:f out;pslq:x max_coeff max_iter rel"
)
FUNCTIONS = {name: params for row in PARAMETERS.split(";") for name, params in (row.split(":"),)}

PART2_PARAMETERS = (
    "find_poly:x max_coeff max_iter coeffs;identify_linear:x basis max_coeff max_iter coeffs;"
    "sqrt_cf:n terms;pell:n;quadratic_cf:p q d terms;pell_negative:n;pell_nth:n k;"
    "pell_general:n c out;pell_general_next:n x y;farey_neighbors:p q n;"
    "simplest_between:p1 q1 p2 q2;best_rational:x max_den;rational_within:x tol"
)
PART2 = {name: params for row in PART2_PARAMETERS.split(";") for name, params in (row.split(":"),)}
INTEGER_ALIASES = ("convergents", "lll_reduce", "sqrt_cf", "pell")


def converted(ctype: type, value: object) -> object:
    """Convert a scalar or buffer, rejecting silent integer narrowing."""
    if ctype is Ratio:
        fraction = Fraction(cast("int | Fraction", value))
        numerator = cast("ct.c_int64", converted(ct.c_int64, fraction.numerator))
        denominator = cast("ct.c_int64", converted(ct.c_int64, fraction.denominator))
        return Ratio(numerator.value, denominator.value)
    scalar = getattr(ctype, "_type_", None)
    if isinstance(scalar, type):
        values: Sequence[object] = cast("Sequence[object]", value)
        element = ctype._type_
        result = (element * len(values))(*(converted(element, v) for v in values))
    else:
        result = ctype(value)
        if ctype not in (ct.c_float, ct.c_double) and result.value != value:
            raise OverflowError(value)
    return result


def returned(base: str, result: list) -> object:
    """Preserve integer tuples and convert only the documented boolean output."""
    if base == "cf_terms":
        return result[0], bool(result[1])
    if base == "farey_neighbors":
        return (result[0], result[1]), (result[2], result[3])
    return tuple(result) if len(result) > 1 else next(iter(result), None)


def factory(name: str, params: str) -> Callable[..., object]:
    """Create a callable that owns every buffer and error detail for its call."""
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD)
            for p in (FUNCTIONS | PART2)[name.removesuffix("_f32")].split()
        ]
    )

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        base = name.removesuffix("_f32")
        pairs = bound.get("out") if base == "pell_general" else None
        if pairs is not None:
            bound["out"] = [v for x, y in pairs for v in (x, y)]
        native, outputs, buffers = [], [], []
        for parameter, ctype, mutable in map(argument, params.split(", ")[:-1]):
            if parameter.endswith("_len"):
                native.append(
                    len(pairs)
                    if pairs is not None and parameter == "out_len"
                    else len(bound[parameter[:-4]])
                )
            elif parameter in bound:
                value = converted(ctype, bound[parameter])
                native.append(value)
                if isinstance(value, ct.Array) and mutable:
                    buffers.append((bound[parameter], value))
            else:
                outputs.append(ctype._type_())
                native.append(ct.byref(outputs[-1]))
        detail = Detail()
        code = getattr(
            LIB,
            "rm_expmath_"
            + (name.removesuffix("_f32") if name.removesuffix("_f32") in INTEGER_ALIASES else name),
        )(*native, ct.byref(detail))
        for value, array in buffers:
            value[:] = array[:]
        if pairs is not None:
            pairs[:] = list(zip(bound["out"][::2], bound["out"][1::2], strict=True))
        check(code, detail)
        result = [out.value for out in outputs]
        return returned(base, result)

    call.__dict__.update(__signature__=signature)
    call.__name__, call.__doc__ = name, f"Call {name}; output buffers are updated in place."
    return call


PUBLIC = {
    name: factory(name, params)
    for _, name, params in PROTOTYPES
    if name.removesuffix("_f32") in (FUNCTIONS | PART2)
}
# The integer-only functions share their native ABI at both precisions.
PUBLIC.update(
    {
        name + "_f32": factory(name + "_f32", params)
        for _, name, params in PROTOTYPES
        if name in INTEGER_ALIASES
    }
)


def _ratio_call(name: str, bound: dict) -> object:
    """Use the scalar ratio ABI and preserve its exact fraction result."""
    params = next(p for _, n, p in PROTOTYPES if n == name + "_ratio")
    native, outputs, buffers = [], [], []
    for parameter, ctype, mutable in map(argument, params.split(", ")[:-1]):
        if parameter.endswith("_len"):
            native.append(len(bound[parameter[:-4]]))
        elif parameter in bound:
            value = converted(ctype, bound[parameter])
            native.append(value)
            if isinstance(value, ct.Array) and mutable:
                buffers.append((bound[parameter], value))
        else:
            outputs.append(ctype._type_())
            native.append(ct.byref(outputs[-1]))
    detail = Detail()
    code = getattr(LIB, "rm_expmath_" + name + "_ratio")(*native, ct.byref(detail))
    check(code, detail)
    for target, buffer in buffers:
        target[:] = buffer[:]
    if outputs and isinstance(outputs[0], Ratio):
        return Fraction(outputs[0].num, outputs[0].den)
    return returned(name, [out.value for out in outputs])
