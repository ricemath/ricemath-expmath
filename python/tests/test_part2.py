"""Part-two calls compared with hex bits from one Rust core runner execution."""

import ctypes as ct
import os
import struct
from pathlib import Path
from unittest.mock import patch

import pytest
import ricemath_expmath as rm
from ricemath_expmath._native import LIB, Detail

NAMES = [
    "find_poly",
    "identify_linear",
    "sqrt_cf",
    "pell",
    "quadratic_cf",
    "pell_negative",
    "pell_nth",
    "pell_general",
    "pell_general_next",
    "farey_neighbors",
    "simplest_between",
    "best_rational",
    "rational_within",
]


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


def decode(raw: str, kind: str = "d") -> list:
    """Decode the runner's f64 slots or exact integer bit containers."""
    return [struct.unpack("<" + kind, int(h, 16).to_bytes(8, "little"))[0] for h in raw.split(",")]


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
    return (
        [item for v in value for item in flatten(v)]
        if isinstance(value, (tuple, list))
        else [value]
    )


@pytest.mark.parametrize("row", cases())
def test_core_bits(row: list[str]) -> None:
    """Given two valid inputs, both precision names return exact Rust core bits."""
    _, precision, number, _, raw, expected, *_ = row
    name = NAMES[int(number) - 14]
    args = prepare(name, raw)
    result = getattr(rm, name + ("_f32" if precision == "f32" else ""))(*args)
    values = [] if result is None else flatten(result)
    count = len(values)
    if name in ("find_poly", "identify_linear", "sqrt_cf", "quadratic_cf", "pell_general"):
        values += flatten(args[-1])
    assert all(type(value) is int for value in values)
    expected_bits = expected.split(",")
    assert len(values) == len(expected_bits)
    for j, (actual, bits) in enumerate(zip(values, expected_bits, strict=True)):
        integer = name not in ("quadratic_cf", "pell_general") or j >= count
        if (
            name in ("farey_neighbors", "simplest_between", "best_rational", "rational_within")
            and j % 2
        ):
            integer = False
        if name == "sqrt_cf" and j == 1:
            integer = False
        if integer:
            kind = (
                "q"
                if name in ("find_poly", "identify_linear", "quadratic_cf")
                or (
                    name
                    in ("farey_neighbors", "simplest_between", "best_rational", "rational_within")
                    and j % 2 == 0
                )
                else "Q"
            )
            assert actual == decode(bits, kind)[0]
        else:
            # f32 uses struct.pack("<f", v); the runner widens float slots to f64.
            fmt = "<f" if precision == "f32" else "<d"
            assert struct.pack(fmt, actual) == struct.pack(fmt, decode(bits)[0])


@pytest.mark.parametrize(
    ("name", "args"),
    [("find_poly", (float("nan"), 10, 20, [0, 0])), ("pell", (4,)), ("best_rational", (1.0, 0))],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_detail(name: str, args: tuple, suffix: str) -> None:
    """Given invalid input, preserve class, status, name, reason and C position."""
    native_name = "rm_expmath_" + name + (suffix if name != "pell" else "")
    function, calls = getattr(LIB, native_name), []

    def record(*args: object) -> int:
        code = function(*args)
        detail = Detail.from_buffer_copy(ct.cast(args[-1], ct.POINTER(Detail)).contents)
        calls.append((code, detail))
        return code

    with (
        patch.object(LIB, native_name, side_effect=record),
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
