"""Parity of pyrmathexpmath._native_pyo3 with the ctypes package: names, signatures, errors, bits."""

import ast
import copy
import importlib
import inspect
import math
import re
import struct
from array import array
from collections.abc import Callable
from pathlib import Path

import pyrmathexpmath
import pytest

PYO3 = importlib.import_module("pyrmathexpmath._native_pyo3")
ROOT = Path(__file__).resolve().parents[3]
SOURCES = ROOT / "python" / "pyo3" / "src"
STUBS = ROOT / "python" / "pyrmathexpmath" / "__init__.pyi"
FIELDS = [
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
]
SQRT2 = math.sqrt(2.0)

# Inputs that the library accepts: (name, args).
VALID = [
    ("cf_terms", (math.pi, [0] * 8)),
    ("convergents", ([3, 7, 15, 1], [0] * 4, [0] * 4)),
    ("cf_value", ([3, 7, 15, 1],)),
    ("best_rational", (math.pi, 1000)),
    ("rational_within", (0.333, 0.01)),
    ("farey_neighbors", (1, 3, 5)),
    ("simplest_between", (1, 3, 1, 2)),
    ("sqrt_cf", (7, [0] * 8)),
    ("pell", (7,)),
    ("quadratic_cf", (1, 2, 5, [0] * 8)),
    ("pell_negative", (2,)),
    ("pell_nth", (2, 3)),
    ("pell_general", (7, 2, [(0, 0)] * 4)),
    ("pell_general_next", (7, 3, 1)),
    ("pade", ([1.0, 1.0, 0.5, 1 / 6, 1 / 24], [0.0] * 3, [0.0] * 3, [0.0] * 64)),
    ("pade_eval", ([1.0, 0.5], [1.0, -0.5], 0.25)),
    ("series_reciprocal", ([1.0, 1.0, 0.5], [0.0] * 3)),
    ("series_exp", ([0.0, 1.0, 0.0], [0.0] * 3)),
    ("series_log", ([1.0, 1.0, 0.0], [0.0] * 3)),
    ("pslq", ([1.0, SQRT2, 1.0 + SQRT2], 1000, 100, [0] * 3)),
    ("lll_reduce", ([1, 1, 1, -1, 0, 2, 3, 5, 6], 3)),
    ("hermite_normal_form", ([2, 3, 4, 5], 2)),
    ("smith_normal_form", ([2, 4, 6, 8], 2, [0] * 2)),
    ("integer_kernel", ([1, 2, 3, 4, 5, 6], 3, [0] * 9)),
    ("solve_integer", ([2, 0, 0, 3], 2, [4, 9], [0] * 2)),
    ("find_poly", (SQRT2, 100, 100, [0] * 3)),
    ("identify_linear", (1.0 + 2.0 * SQRT2, [1.0, SQRT2], 100, 100, [0] * 3)),
]

# Inputs that the library rejects: (name, args).
INVALID = [
    ("cf_terms", (math.nan, [0] * 4)),
    ("convergents", ([1, 2, 3], [0], [0])),
    ("cf_value", ([],)),
    ("best_rational", (math.nan, 10)),
    ("rational_within", (0.3, -1.0)),
    ("farey_neighbors", (1, 0, 5)),
    ("simplest_between", (1, 0, 1, 2)),
    ("pell", (4,)),
    ("quadratic_cf", (1, 0, 5, [0] * 4)),
    ("pell_negative", (3,)),
    ("pell_nth", (2, 0)),
    ("pell_general", (4, 1, [])),
    ("pell_general_next", (4, 1, 0)),
    ("pade", ([], [0.0], [0.0], [0.0])),
    ("pade_eval", ([1.0], [], 0.0)),
    ("series_reciprocal", ([0.0], [0.0])),
    ("series_exp", ([], [0.0])),
    ("series_log", ([0.0], [0.0])),
    ("pslq", ([1.0], 10, 10, [0])),
    ("lll_reduce", ([1, 2, 3], 2)),
    ("hermite_normal_form", ([1, 2, 3], 2)),
    ("smith_normal_form", ([1, 2, 3], 2, [0])),
    ("integer_kernel", ([1, 2, 3], 2, [0])),
    ("solve_integer", ([1, 2, 3], 2, [1], [0])),
    ("find_poly", (math.nan, 10, 10, [0] * 3)),
    ("identify_linear", (math.nan, [1.0], 10, 10, [0] * 2)),
]


# The class for a C library that cannot be loaded belongs to the ctypes layer only.
CTYPES_ONLY = {"LibraryNotFoundError"}


def public_functions() -> list[str]:
    """Return the public names of the ctypes package that the pyo3 module also has."""
    return sorted(
        name
        for name in pyrmathexpmath.__all__
        if callable(getattr(pyrmathexpmath, name)) and name not in CTYPES_ONLY
    )


def bits(value: object) -> object:
    """Replace each float by its bytes, recursively, so equality means equal bits."""
    if isinstance(value, float):
        return struct.pack("<d", value)
    if isinstance(value, (list, tuple)):
        return type(value)(bits(v) for v in value)
    return value


def outcome(function: Callable[..., object], args: tuple) -> tuple[object, object]:
    """Return the result (or the error class and fields) and the arguments after the call."""
    args = copy.deepcopy(args)
    try:
        result: object = function(*args)
    except (pyrmathexpmath.ExpmathError, PYO3.ExpmathError) as error:
        result = (type(error).__name__, tuple(getattr(error, f) for f in FIELDS), str(error))
    return bits(result), bits(list(args))


def forms(name: str) -> list[str]:
    """Return the f64 name and the f32 name."""
    return [name, name + "_f32"]


def test_public_names_and_signatures_match() -> None:
    """Public names and signatures match (python/tests/features/pyo3_parity.feature)."""
    names = public_functions()
    errors = [n for n in names if isinstance(getattr(pyrmathexpmath, n), type)]
    assert len(names) - len(errors) == 54
    for name in names:
        assert hasattr(PYO3, name), name
        if name in errors:
            continue
        ours = inspect.signature(getattr(PYO3, name))
        theirs = inspect.signature(getattr(pyrmathexpmath, name))
        assert [(p.name, p.kind, p.default) for p in ours.parameters.values()] == [
            (p.name, p.kind, p.default) for p in theirs.parameters.values()
        ], name
    assert {n for n, _ in VALID} == {n for n, _ in INVALID} | {"sqrt_cf"}


@pytest.mark.parametrize(("name", "args"), INVALID)
def test_error_classes_match(name: str, args: tuple) -> None:
    """Error classes and fields match (python/tests/features/pyo3_parity.feature)."""
    for form in forms(name):
        with pytest.raises(pyrmathexpmath.ExpmathError):
            getattr(pyrmathexpmath, form)(*copy.deepcopy(args))
        expected = outcome(getattr(pyrmathexpmath, form), args)
        assert outcome(getattr(PYO3, form), args) == expected, form
        with pytest.raises(getattr(PYO3, expected[0][0])):
            getattr(PYO3, form)(*copy.deepcopy(args))


@pytest.mark.parametrize(("name", "args"), VALID)
def test_f64_and_f32_results_match_the_ctypes_layer(name: str, args: tuple) -> None:
    """f64 and f32 results match in bits (python/tests/features/pyo3_parity.feature)."""
    for form in forms(name):
        getattr(pyrmathexpmath, form)(*copy.deepcopy(args))  # the input is valid: no error
        expected = outcome(getattr(pyrmathexpmath, form), args)
        assert outcome(getattr(PYO3, form), args) == expected, form


def test_slice_inputs_use_the_buffer_protocol() -> None:
    """array.array and memoryview inputs (python/tests/features/pyo3_parity.feature)."""
    num, den = array("d", [1.0, 0.5]), array("d", [1.0, -0.5])
    for form in forms("pade_eval"):
        expected = getattr(pyrmathexpmath, form)(list(num), list(den), 0.25)
        for kind in (array, memoryview):
            a, b = (num, den) if kind is array else (memoryview(num), memoryview(den))
            assert bits(getattr(PYO3, form)(a, b, 0.25)) == bits(expected)
            assert bits(getattr(pyrmathexpmath, form)(a, b, 0.25)) == bits(expected)
    terms = array("q", [3, 7, 15, 1])
    for view in (terms, memoryview(terms)):
        assert bits(PYO3.cf_value(view)) == bits(pyrmathexpmath.cf_value(view))
    wrong = array("d", [1.5, 2.0])
    for module in (pyrmathexpmath, PYO3):
        with pytest.raises(TypeError):
            module.cf_value(memoryview(wrong))
        with pytest.raises(TypeError):
            module.cf_value(wrong)


def test_stubs_match_the_pyo3_module() -> None:
    """Each public name has a stub with the same signature (pyo3_parity.feature)."""
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in public_functions():
        if isinstance(getattr(pyrmathexpmath, name), type):
            continue
        params = list(inspect.signature(getattr(PYO3, name)).parameters)
        assert stubs.get(name) == params, name


def test_pure_math_releases_the_gil() -> None:
    """Each body calls Python::detach and no unsafe occurs (pyo3_package.feature)."""
    text = (SOURCES / "functions.rs").read_text(encoding="utf-8")
    bodies = re.findall(r"\nfn (\w+_body)\b.*?\n}\n", text, re.DOTALL)
    assert len(bodies) == 27
    for match in re.finditer(r"\nfn (\w+_body)\b(.*?)\n}\n", text, re.DOTALL):
        body = match.group(2)
        assert ".detach(" in body or "series(m, f, out," in body, match.group(1)
    assert ".detach(" in text.split("\nfn series<", 1)[1].split("\n}\n", 1)[0]
    for path in SOURCES.glob("*.rs"):
        assert not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path
