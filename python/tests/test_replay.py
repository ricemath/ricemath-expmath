"""Replay every native Rust fixture result through the public Python package."""

import os
import struct
from collections.abc import Callable
from dataclasses import dataclass
from itertools import starmap
from operator import itemgetter
from pathlib import Path

import pytest
import ricemath_expmath as rm


@dataclass(frozen=True)
class Layout:
    """Runner slot kinds, Python argument builder, and ordered result buffers."""

    inputs: str
    prepare: Callable
    scalars: str = ""
    buffers: tuple = ()


# d: f64 number (including sizes); q/Q: signed/unsigned integer bit container.
# A final input kind repeats over the remaining slots. Buffer indices refer to
# the Python signature; output scalar kinds precede buffers in runner order.
FUNCTIONS = {
    "cf_terms": Layout("dd", lambda a: (a[0], [0] * int(a[1])), "dd", ((1, "q"),)),
    "convergents": Layout("q", lambda a: (a, [0] * len(a), [0] * len(a)), "", ((1, "q"), (2, "q"))),
    "cf_value": Layout("q", lambda a: (a,), "d"),
    "lll_reduce": Layout("dq", lambda a: (a[1:], int(a[0])), "d", ((0, "q"),)),
    "hermite_normal_form": Layout("dq", lambda a: (a[1:], int(a[0])), "d", ((0, "q"),)),
    "smith_normal_form": Layout(
        "ddq", lambda a: (a[2:], int(a[0]), [0] * int(a[1])), "d", ((2, "q"), (0, "q"))
    ),
    "integer_kernel": Layout(
        "ddq", lambda a: (a[2:], int(a[0]), [0] * int(a[1])), "d", ((2, "q"),)
    ),
    "solve_integer": Layout(
        "dddq",
        lambda a: (a[3 : len(a) - int(a[1])], int(a[0]), a[len(a) - int(a[1]) :], [0] * int(a[2])),
        "",
        ((3, "q"),),
    ),
    "pade": Layout(
        "d",
        lambda a: (a[3:], [0.0] * int(a[0]), [0.0] * int(a[1]), [0.0] * int(a[2])),
        "",
        ((1, "d"), (2, "d")),
    ),
    "pade_eval": Layout(
        "d", lambda a: itemgetter(slice(2, 2 + int(a[1])), slice(2 + int(a[1]), None), 0)(a), "d"
    ),
    "series_reciprocal": Layout("d", lambda a: (a, [0.0] * len(a)), "", ((1, "d"),)),
    "series_exp": Layout("d", lambda a: (a, [0.0] * len(a)), "", ((1, "d"),)),
    "series_log": Layout("d", lambda a: (a, [0.0] * len(a)), "", ((1, "d"),)),
    "pslq": Layout("qdd", lambda a: (a[2:], a[0], int(a[1]), [0] * (len(a) - 2)), "d", ((3, "q"),)),
    "find_poly": Layout(
        "dqdd", lambda a: (a[0], a[1], int(a[2]), [0] * int(a[3])), "", ((3, "q"),)
    ),
    "identify_linear": Layout(
        "dqdd", lambda a: (a[0], a[3:], a[1], int(a[2]), [0] * (len(a) - 2)), "", ((4, "q"),)
    ),
    "sqrt_cf": Layout("Qd", lambda a: (a[0], [0] * int(a[1])), "Qd", ((1, "Q"),)),
    "pell": Layout("Q", tuple, "QQ"),
    "quadratic_cf": Layout(
        "qqQd", lambda a: (a[0], a[1], a[2], [0] * int(a[3])), "dd", ((3, "q"),)
    ),
    "pell_negative": Layout("Q", tuple, "QQ"),
    "pell_nth": Layout("Qd", lambda a: (a[0], int(a[1])), "QQ"),
    "pell_general": Layout("Qqd", lambda a: (a[0], a[1], [(0, 0)] * int(a[2])), "d", ((2, "Q"),)),
    "pell_general_next": Layout("Q", tuple, "QQ"),
    "farey_neighbors": Layout("qdd", lambda a: (a[0], int(a[1]), int(a[2])), "qdqd"),
    "simplest_between": Layout("qdqd", lambda a: (a[0], int(a[1]), a[2], int(a[3])), "qd"),
    "best_rational": Layout("dd", lambda a: (a[0], int(a[1])), "qd"),
    "rational_within": Layout("dd", tuple, "qd"),
}


@dataclass(frozen=True)
class Row:
    """One R line, retaining hex output slots without rounding or conversion."""

    precision: str
    number: int
    label: str
    inputs: tuple[str, ...]
    outputs: tuple[str, ...]
    status: int
    field: str


def slots(raw: str) -> tuple[str, ...]:
    """Split a slot list, accepting the runner's empty-list marker."""
    values = () if raw == "-" else tuple(raw.split(","))
    assert all(len(v) == 16 and all(c in "0123456789abcdef" for c in v) for v in values)
    return values


def decode_line(line: str) -> Row:
    """Decode and validate one runner R line for replay or concurrent callers."""
    tag, precision, number, label, inputs, outputs, status, field = line.split("\t")
    assert tag == "R"
    assert precision in ("f32", "f64")
    return Row(precision, int(number), label, slots(inputs), slots(outputs), int(status), field)


def read_rows() -> tuple[list[Row], int]:
    """Read the required reference file, validating its terminal count marker."""
    path = os.environ.get("RICEMATH_EXPMATH_RESULTS")
    assert path, "RICEMATH_EXPMATH_RESULTS must name the Rust fixture_results.tsv"
    rows, end = [], None
    for line in Path(path).read_text().splitlines():
        assert end is None, "END must be the last line"
        if line.startswith("END "):
            end = int(line.removeprefix("END "))
        elif line.startswith("S\t"):
            assert len(line.split("\t")) == 4
        else:
            rows.append(decode_line(line))
    assert end is not None, "missing END count"
    return rows, end


def flatten(value: object) -> list:
    """Flatten public scalar tuples and mutable pair buffers in their order."""
    if value is None:
        return []
    if isinstance(value, (tuple, list)):
        return [item for part in value for item in flatten(part)]
    return [value]


def bits(value: float, kind: str) -> str:
    """Encode an exact integer container or an f64 slot (also for widened f32)."""
    return struct.pack("<" + kind, value if kind == "d" else int(value))[::-1].hex()


def compare_call(row: Row) -> None:
    """Call the public wrapper and compare status, detail field and every bit."""
    assert 0 <= row.number < len(FUNCTIONS), f"unmapped function number {row.number}"
    name, layout = tuple(FUNCTIONS.items())[row.number]
    decoded = [
        struct.unpack("<" + layout.inputs[min(j, len(layout.inputs) - 1)], bytes.fromhex(h)[::-1])[
            0
        ]
        for j, h in enumerate(row.inputs)
    ]
    args = layout.prepare(decoded)
    function = getattr(rm, name + ("_f32" if row.precision == "f32" else ""))
    status, field, result = 0, "-", None
    try:
        result = function(*args)
    except rm.ExpmathError as error:
        status, field = error.status, error.name or "-"
    assert (status, field) == (row.status, row.field)
    if status:
        assert not row.outputs, "an error must have no result slots"
    else:
        values = flatten(result)
        assert len(values) == len(layout.scalars), "unexpected scalar result count"
        actual = list(starmap(bits, zip(values, layout.scalars, strict=True)))
        for position, kind in layout.buffers:
            actual.extend(bits(v, kind) for v in flatten(args[position]))
        assert tuple(actual) == row.outputs


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when Python replays them, then all bits and errors agree."""
    rows, _ = read_rows()
    differences = []
    count = 0
    for row in rows:
        try:
            compare_call(row)
        except (AssertionError, ValueError, TypeError, OverflowError, AttributeError) as error:
            count += 1
            if len(differences) < 10:
                differences.append(f"{row.precision} {row.label}: {type(error).__name__}: {error}")
    assert count == 0, f"{count} fixture differences (first ten):\n" + "\n".join(differences)


def test_every_function_covered() -> None:
    """Given the runner file, when counted, then END and all table entries agree."""
    rows, end = read_rows()
    assert len(rows) == end
    assert {row.number for row in rows} == set(range(len(FUNCTIONS)))
    labels = [row.label.split(":")[:2] for row in rows]
    assert len({tuple(label) for label in labels}) == len(rows), "duplicate fixture rows"
    for name in FUNCTIONS:
        assert callable(getattr(rm, name))
        assert callable(getattr(rm, name + "_f32"))


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when read, then fail with its explicit name."""
    monkeypatch.delenv("RICEMATH_EXPMATH_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_EXPMATH_RESULTS"):
        read_rows()
