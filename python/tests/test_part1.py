"""Part-one contracts using hex bit patterns from one native Rust core run."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from importlib import import_module
from pathlib import Path
from unittest.mock import patch

import pyrmathexpmath as rm
import pytest

ROOT = Path(__file__).resolve().parents[2]


def cases() -> list[list[str]]:
    """Select two distinct valid Rust inputs per function and precision."""
    groups, count = {}, len(import_module("pyrmathexpmath._functions").FUNCTIONS)
    for line in Path(os.environ["RICEMATH_EXPMATH_RESULTS"]).read_text().splitlines():
        row = line.split("\t")
        if row[0] == "R" and int(row[2]) < count and row[6] == "0":
            groups.setdefault(tuple(row[1:3]), {})[row[4]] = row
    selected = [r for group in groups.values() for r in list(group.values())[:2]]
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

    end = len(i) - int(a[1]) if name == "solve_integer" else int(a[1]) + 2 if len(a) > 1 else 0
    return {
        "convergents": lambda: (i, zero(len(i)), zero(len(i))),
        "cf_value": lambda: (i,),
        "lll_reduce": lambda: (i[1:], int(a[0])),
        "hermite_normal_form": lambda: (i[1:], int(a[0])),
        "smith_normal_form": lambda: (i[2:], int(a[0]), zero(a[1])),
        "integer_kernel": lambda: (i[2:], int(a[0]), zero(a[1])),
        "solve_integer": lambda: (i[3:end], int(a[0]), i[end:], zero(a[2])),
        "pade": lambda: (a[3:], zero(a[0]), zero(a[1]), zero(a[2])),
        "pade_eval": lambda: (a[2:end], a[end:], a[0]),
        "pslq": lambda: (a[2:], i[0], int(a[1]), zero(len(a) - 2)),
        "cf_terms": lambda: (a[0], zero(a[1])),
    }.get(name, lambda: (a, zero(len(a))))()


@pytest.mark.parametrize("row", cases())
def test_core_bits(row: list[str]) -> None:
    """Given two valid inputs, each precision returns the Rust core's exact bits."""
    _, precision, number, _, raw, expected, *_ = row
    name = list(import_module("pyrmathexpmath._functions").FUNCTIONS)[int(number)]
    args = prepare(name, raw)
    result = getattr(rm, name + ("_f32" if precision == "f32" else ""))(*args)
    values = list(result) if isinstance(result, tuple) else [] if result is None else [result]
    scalar_count = len(values)
    # Mutable result buffers in native-runner order, indexed by its function number.
    layout = "1;1 2;;0;0;2 0;2;3;1 2;;1;1;1;3"
    positions = [tuple(map(int, item.split())) for item in layout.split(";")]
    for j in positions[int(number)]:
        values.extend(args[j])
    integer = int(number) not in (2, 8, 9, 10, 11, 12)
    for j, (actual, bits) in enumerate(zip(values, expected.split(","), strict=True)):
        if integer and j >= scalar_count:
            assert actual == decode(bits, "q")[0]
        else:
            # f32 Rust results are widened exactly in the native runner's f64 slots.
            fmt = "<f" if precision == "f32" else "<d"
            assert struct.pack(fmt, actual) == struct.pack(fmt, decode(bits)[0])


def test_public_signatures() -> None:
    """Given every public name, the static stub exposes the same parameter names."""
    tree = ast.parse((ROOT / "python/pyrmathexpmath/__init__.pyi").read_text())
    functions = {
        n.name: tuple(a.arg for a in n.args.args)
        for n in tree.body
        if isinstance(n, ast.FunctionDef)
    }
    assert set(functions) == set(import_module("pyrmathexpmath._functions").PUBLIC)
    for name in rm.__all__:
        assert name in ast.unparse(tree)
        if name in functions:
            function = getattr(rm, name)
            assert function.__name__ == name
            assert function.__doc__
            assert tuple(inspect.signature(function).parameters) == functions[name]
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
    args = {
        "cf_terms": (float("nan"), [0]),
        "lll_reduce": ([1], 0),
        "series_log": ([-1.0], [0.0]),
        "pslq": ([1.0], 10, 20, [0]),
    }[name]
    # The ctypes layer loads here, so test_replay can import from an installed wheel.
    native = import_module("pyrmathexpmath._native")
    native_name = "rm_expmath_" + name + (suffix if name != "lll_reduce" else "")
    function, calls = getattr(native.LIB, native_name), []

    def record(*args: object) -> int:
        code = function(*args)
        calls.append((code, ct.cast(args[-1], ct.POINTER(native.Detail)).contents))
        return code

    with (
        patch.object(native.LIB, native_name, side_effect=record),
        pytest.raises(rm.InvalidInputError) as caught,
    ):
        getattr(rm, name + suffix)(*args)
    code, detail = calls.pop()
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        (code >> 8) - 1,
    )


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, importing raises the loader's named exception."""
    env = os.environ | {"RICEMATH_EXPMATH_LIB": str(tmp_path / "missing.so")}
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathexpmath"],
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
    ("name", "args", "error"),
    [
        ("cf_value", ([2**64 + 1],), OverflowError),
        ("lll_reduce", ([1], 2**64 + 1), OverflowError),
        ("pslq", ([1.0, 2.0], 10, 2**32, [0, 0]), OverflowError),
        ("pade_eval", ([1.0], [1.0, -1.0], 1.0), rm.NoValueError),
    ],
)
def test_boundaries(name: str, args: tuple, error: type[Exception]) -> None:
    """Given overflow or a pole, reject narrowing or report an arithmetic failure."""
    with pytest.raises(error):
        getattr(rm, name)(*args)
