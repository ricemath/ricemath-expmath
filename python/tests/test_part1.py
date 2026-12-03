"""Part-one contracts using hex bit patterns from one native Rust core run."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_expmath as rm
from ricemath_expmath._functions import FUNCTIONS, PUBLIC
from ricemath_expmath._native import LIB, PROTOTYPES, Detail

ROOT = Path(__file__).resolve().parents[2]


def cases() -> list[list[str]]:
    """Select two distinct valid Rust inputs per function and precision."""
    selected, seen = [], {}
    for line in Path(os.environ["RICEMATH_EXPMATH_RESULTS"]).read_text().splitlines():
        row = line.split("\t")
        if row[0] != "R" or int(row[2]) >= len(FUNCTIONS) or row[6] != "0":
            continue
        key = tuple(row[1:3])
        inputs = seen.setdefault(key, set())
        if row[4] not in inputs and len(inputs) < 2:
            inputs.add(row[4])
            selected.append(row)
    selected += [[r[0], "f32", *r[2:]] for r in selected if r[1] == "f64" and 4 <= int(r[2]) <= 7]
    assert len(selected) == 56
    return selected


def decode(raw: str, kind: str = "d") -> list:
    """Decode the native runner's f64 slots or signed integer bit containers."""
    return [
        struct.unpack("<" + kind, int(h, 16).to_bytes(8, "little"))[0] for h in raw.split(",") if h
    ]


def prepare(name: str, raw: str) -> tuple:
    """Map the native runner's packed input slots to Rust-shaped arguments."""
    a, i = decode(raw), decode(raw, "q")

    def zero(n: float) -> list[int]:
        return [0] * int(n)

    if name == "convergents":
        result = i, zero(len(i)), zero(len(i))
    elif name == "cf_value":
        result = (i,)
    elif name in {"lll_reduce", "hermite_normal_form"}:
        result = i[1:], int(a[0])
    elif name in {"smith_normal_form", "integer_kernel"}:
        result = i[2:], int(a[0]), zero(a[1])
    elif name == "solve_integer":
        end = len(i) - int(a[1])
        result = i[3:end], int(a[0]), i[end:], zero(a[2])
    elif name == "pade":
        result = a[3:], zero(a[0]), zero(a[1]), zero(a[2])
    elif name == "pade_eval":
        end = int(a[1]) + 2
        result = a[2:end], a[end:], a[0]
    elif name == "pslq":
        result = a[2:], i[0], int(a[1]), zero(len(a) - 2)
    else:
        result = (a[0], zero(a[1])) if name == "cf_terms" else (a, zero(len(a)))
    return result


@pytest.mark.parametrize("row", cases())
def test_core_bits(row: list[str]) -> None:
    """Given two valid inputs, each precision returns the Rust core's exact bits."""
    _, precision, number, _, raw, expected, *_ = row
    name = list(FUNCTIONS)[int(number)]
    args = prepare(name, raw)
    result = getattr(rm, name + ("_f32" if precision == "f32" else ""))(*args)
    buffers = {
        "cf_terms": [1],
        "convergents": [1, 2],
        "lll_reduce": [0],
        "hermite_normal_form": [0],
        "smith_normal_form": [2, 0],
        "integer_kernel": [2],
        "solve_integer": [3],
        "pade": [1, 2],
        "series_reciprocal": [1],
        "series_exp": [1],
        "series_log": [1],
        "pslq": [3],
    }
    values = list(result) if isinstance(result, tuple) else [] if result is None else [result]
    scalar_count = len(values)
    for j in buffers.get(name, []):
        values.extend(args[j])
    integer = name not in {
        "pade",
        "pade_eval",
        "series_reciprocal",
        "series_exp",
        "series_log",
        "cf_value",
    }
    for j, (actual, bits) in enumerate(zip(values, expected.split(","), strict=True)):
        if integer and j >= scalar_count:
            assert actual == decode(bits, "q")[0]
        else:
            # f32 Rust results are widened exactly in the native runner's f64 slots.
            fmt = "<f" if precision == "f32" else "<d"
            assert struct.pack(fmt, actual) == struct.pack(fmt, decode(bits)[0])


def test_public_signatures() -> None:
    """Given every public name, the static stub exposes the same parameter names."""
    tree = ast.parse((ROOT / "python/ricemath_expmath/__init__.pyi").read_text())
    functions = {
        n.name: tuple(a.arg for a in n.args.args)
        for n in tree.body
        if isinstance(n, ast.FunctionDef)
    }
    assert set(functions) == set(PUBLIC)
    for name, declaration in PROTOTYPES:
        function = getattr(LIB, "rm_expmath_" + name)
        assert function.restype is ct.c_int32
        assert len(function.argtypes) == len(declaration.split()) + 1
    for name in rm.__all__:
        if name in functions:
            function = getattr(rm, name)
            assert function.__doc__
            assert function.__signature__ == inspect.signature(function)
            assert tuple(inspect.signature(getattr(rm, name)).parameters) == functions[name]
        else:
            assert name in ast.unparse(tree)
    version = next(
        line.split('"')[1]
        for line in (ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version =")
    )
    assert rm.__version__ == version


@pytest.mark.parametrize("name", ["cf_terms", "lll_reduce", "series_log", "pslq"])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_detail(name: str, suffix: str) -> None:
    """Given invalid input, preserve each module's C detail at both precisions."""
    scalar = ct.c_float if suffix else ct.c_double
    ints, floats = (ct.c_int64 * 1)(1), (scalar * 1)(-1)
    count, complete, iterations = ct.c_size_t(), ct.c_int32(), ct.c_uint32()
    args, native = {
        "cf_terms": (
            (float("nan"), [0]),
            (float("nan"), ints, 1, ct.byref(count), ct.byref(complete)),
        ),
        "lll_reduce": (([1], 0), (ints, 1, 0, ct.byref(iterations))),
        "series_log": (([-1.0], [0.0]), (floats, 1, (scalar * 1)(), 1)),
        "pslq": (([1.0], 10, 20, [0]), (floats, 1, 10, 20, ints, 1, ct.byref(iterations))),
    }[name]
    with pytest.raises(rm.InvalidInputError) as caught:
        getattr(rm, name + suffix)(*args)
    error, detail = caught.value, Detail()
    # The two integer-only Python twins call the same existing C export.
    c_name = name if name == "lll_reduce" else name + suffix
    code = getattr(LIB, "rm_expmath_" + c_name)(*native, ct.byref(detail))
    assert (error.status, error.name, error.reason) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
    )
    assert error.position == (code >> 8) - 1
    assert error.kind_name == "invalid_input"
    assert error.expected is None
    assert error.found is None
    assert error.index is None
    assert error.expected_value is None
    assert error.found_value is None


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, importing raises the loader's named exception."""
    env = os.environ | {"RICEMATH_EXPMATH_LIB": str(tmp_path / "missing.so")}
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_expmath"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(tmp_path / "missing.so") in result.stderr
    assert "target/release" in result.stderr


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("cf_value", ([2**64 + 1],)),
        ("lll_reduce", ([1], 2**64 + 1)),
        ("pslq", ([1.0, 2.0], 10, 2**32, [0, 0])),
    ],
)
def test_integer_range(name: str, args: tuple) -> None:
    """Given an integer outside the ABI width, refuse silent ctypes wrapping."""
    with pytest.raises(OverflowError):
        getattr(rm, name)(*args)


def test_numeric_failure() -> None:
    """Given a pole, expose an arithmetic error without a parameter position."""
    with pytest.raises(rm.NoValueError) as caught:
        rm.pade_eval([1.0], [1.0, -1.0], 1.0)
    assert isinstance(caught.value, ArithmeticError)
    assert caught.value.status == 2
    assert caught.value.position is None
