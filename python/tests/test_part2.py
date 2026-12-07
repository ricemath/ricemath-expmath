"""Part-two calls compared with hex bits from one Rust core runner execution."""

import ctypes as ct
import os
import struct
from importlib import import_module
from pathlib import Path
from typing import cast
from unittest.mock import patch

import pyrmexpmath as rm
import pytest
from test_part1 import decode


def cases() -> list[list[str]]:
    """Select two distinct successful inputs per function from the Rust run."""
    groups = {}
    for line in Path(os.environ["RICEMATH_EXPMATH_RESULTS"]).read_text().splitlines():
        row = line.split("\t")
        if row[0] == "R" and 14 <= int(row[2]) <= 26 and row[6] == "0":
            groups.setdefault(tuple(row[1:3]), {})[row[4]] = row
    selected = [r for group in groups.values() for r in list(group.values())[:2]]
    selected += [
        [r[0], "f32", *r[2:]]
        for r in selected
        if r[1] == "f64" and 16 <= int(r[2]) <= 24 and ("f32", r[2]) not in groups
    ]
    assert len(selected) == 52
    return selected


def prepare(name: str, raw: str) -> tuple:
    """Map packed runner arguments to the public Rust-shaped signature."""
    a, i, u = decode(raw), decode(raw, "q"), decode(raw, "Q")
    return {
        "find_poly": lambda: (a[0], i[1], int(a[2]), [0] * int(a[3])),
        "identify_linear": lambda: (a[0], a[3:], i[1], int(a[2]), [0] * (len(a) - 2)),
        "sqrt_cf": lambda: (u[0], [0] * int(a[1])),
        "pell": lambda: (u[0],),
        "quadratic_cf": lambda: (i[0], i[1], u[2], [0] * int(a[3])),
        "pell_negative": lambda: (u[0],),
        "pell_nth": lambda: (u[0], int(a[1])),
        "pell_general": lambda: (u[0], i[1], [(0, 0)] * int(a[2])),
        "pell_general_next": lambda: tuple(u),
        "farey_neighbors": lambda: (i[0], int(a[1]), int(a[2])),
        "simplest_between": lambda: (i[0], int(a[1]), i[2], int(a[3])),
        "best_rational": lambda: (a[0], int(a[1])),
        "rational_within": lambda: tuple(a),
    }[name]()


def flatten(value: object) -> list:
    """Flatten nested output pairs while preserving every integer bit."""
    if isinstance(value, (tuple, list)):
        return [item for v in value for item in flatten(v)]
    return [value]


@pytest.mark.parametrize("row", cases())
def test_core_bits(row: list[str]) -> None:
    """Given two valid inputs, both precision names return exact Rust core bits."""
    _, precision, number, _, raw, expected, *_ = row
    name = list(import_module("pyrmexpmath._functions").PART2)[int(number) - 14]
    args = prepare(name, raw)
    result = getattr(rm, name + ("_f32" if precision == "f32" else ""))(*args)
    values = [] if result is None else flatten(result)
    if name in ("find_poly", "identify_linear", "sqrt_cf", "quadratic_cf", "pell_general"):
        values += flatten(args[-1])
    assert all(type(value) is int for value in values)
    expected_bits = expected.split(",")
    assert len(values) == len(expected_bits)
    kinds = {
        "sqrt_cf": "Qd",
        "quadratic_cf": "dd",
        "pell_general": "d",
        "farey_neighbors": "qdqd",
        "simplest_between": "qd",
        "best_rational": "qd",
        "rational_within": "qd",
    }.get(name, "")
    tail = "q" if name in ("find_poly", "identify_linear", "quadratic_cf") else "Q"
    for j, (actual, bits) in enumerate(zip(values, expected_bits, strict=True)):
        kind = kinds[j] if j < len(kinds) else tail
        if kind == "d":
            # f32 packs with struct.pack("<f", v); runner float slots widen to f64.
            fmt = "<f" if precision == "f32" else "<d"
            assert struct.pack(fmt, actual) == struct.pack(fmt, decode(bits)[0])
        else:
            assert actual == decode(bits, kind)[0]


@pytest.mark.parametrize(
    ("name", "args"),
    [("find_poly", (float("nan"), 10, 20, [0, 0])), ("pell", (4,)), ("best_rational", (1.0, 0))],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_detail(name: str, args: tuple, suffix: str) -> None:
    """Given invalid input, preserve class, status, name, reason and C position."""
    # The ctypes layer loads here, so test_replay can import flatten from an installed wheel.
    native = import_module("pyrmexpmath._native")
    LIB, Detail = native.LIB, native.Detail
    native_name = "rm_expmath_" + name + (suffix if name != "pell" else "")
    function, calls = getattr(LIB, native_name), []

    def record(*args: object) -> int:
        code = function(*args)
        detail = Detail.from_buffer_copy(
            ct.cast(cast("ct.c_void_p", args[-1]), ct.POINTER(Detail)).contents
        )
        calls.append((code, detail))
        return code

    with (
        patch.object(LIB, native_name, side_effect=record),
        pytest.raises(rm.InvalidInputError) as caught,
    ):
        getattr(rm, name + suffix)(*args)
    code, detail = calls.pop()
    error = caught.value
    assert error.status == code
    assert error.name == detail.field.decode()
    assert error.reason == detail.reason.decode()
    assert error.position == (code >> 8) - 1


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_buffers_and_ranges(suffix: str) -> None:
    """Given short buffers or extreme integers, preserve counts and exact values."""
    general = getattr(rm, "pell_general" + suffix)
    full = [(99, 99)] * 4
    count = general(n=13, c=-3, out=full)
    short = [(0, 0)]
    assert general(13, -3, short) == count
    assert short == full[:1]
    assert general(13, -3, []) == count
    assert full[count:] == [(99, 99)] * (len(full) - count)
    with pytest.raises(ValueError, match="unpack"):
        general(13, -3, [(0,)])
    terms = [0] * 4
    sqrt = getattr(rm, "sqrt_cf" + suffix)
    assert sqrt(2**64 - 1, terms) == sqrt(2**64 - 1, [])
    with pytest.raises(OverflowError):
        sqrt(2**64, terms)
    with pytest.raises(rm.NoValueError) as caught:
        getattr(rm, "pell_negative" + suffix)(3)
    assert caught.value.status == 2
    assert caught.value.position is None
