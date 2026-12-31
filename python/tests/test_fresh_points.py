"""Replay the f64 rows of tests/sverif/generated/fresh_points.tsv against column O."""

import math

import pytest
from collections.abc import Callable
from itertools import chain
from pathlib import Path

import pyrmathexpmath as rm

FRESH = Path(__file__).resolve().parents[2] / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FLOATS = frozenset(
    ["cf_value", "pade", "pade_eval", "series_reciprocal", "series_exp", "series_log"]
)
Run = Callable[[list[str]], list]


def _ints(a: list[str]) -> list[int]:
    return [int(v) for v in a]


def _floats(a: list[str]) -> list[float]:
    return [float(v) for v in a]


def _filled(size: int, call: Callable[[list], object], keep: Callable = lambda _, o: o) -> list:
    out = [0] * size
    return keep(call(out), out)


def _series(fn: Callable) -> Run:
    return lambda a: _filled(len(a), lambda o: fn(_floats(a), o))


def _relation(fn: Callable[[list[float], list[int]], object]) -> Run:
    return lambda a: _filled(2, lambda o: fn(_floats(a), o))


def _lattice(fn: Callable[[list[int], int], list]) -> Run:
    return lambda a: fn(_ints(a[1:]), int(a[0]))


def _into(size: Callable[[int], int], fn: Callable) -> Callable[[list[int], int], list]:
    return lambda b, c: _filled(size(c), lambda o: fn(b, c, o), lambda r, o: [r, *o])


def _pairs(call: Callable[[list, list], object], p: list, q: list) -> list:
    call(p, q)
    return p + q


def _pell_general(a: list[str]) -> list:
    out = [(0, 0)] * int(a[2])
    count = rm.pell_general(int(a[0]), int(a[1]), out)
    return [count, *chain.from_iterable(out[:count])]


# Each entry calls the Python binding; outputs follow the order of column O.
EVALUATE: dict[str, Run] = {
    "cf_terms": lambda a: _filled(
        int(a[1]), lambda t: rm.cf_terms(float(a[0]), t), lambda r, t: [r[0], int(r[1]), *t[: r[0]]]
    ),
    "convergents": lambda a: _pairs(
        lambda p, q: rm.convergents(_ints(a), p, q), [0] * len(a), [0] * len(a)
    ),
    "cf_value": lambda a: [rm.cf_value(_ints(a))],
    "best_rational": lambda a: list(rm.best_rational(float(a[0]), int(a[1]))),
    "rational_within": lambda a: list(rm.rational_within(*_floats(a))),
    "farey_neighbors": lambda a: list(chain.from_iterable(rm.farey_neighbors(*_ints(a)))),
    "simplest_between": lambda a: list(rm.simplest_between(*_ints(a))),
    "sqrt_cf": lambda a: _filled(
        int(a[1]), lambda t: rm.sqrt_cf(int(a[0]), t), lambda r, t: [*r, *t[: r[1]]]
    ),
    "pell": lambda a: list(rm.pell(*_ints(a))),
    "pell_negative": lambda a: list(rm.pell_negative(*_ints(a))),
    "pell_nth": lambda a: list(rm.pell_nth(*_ints(a))),
    "pell_general_next": lambda a: list(rm.pell_general_next(*_ints(a))),
    "quadratic_cf": lambda a: _filled(
        int(a[3]),
        lambda t: rm.quadratic_cf(int(a[0]), int(a[1]), int(a[2]), t),
        lambda r, t: [*r, *t[: r[0] + r[1]]],
    ),
    "pell_general": _pell_general,
    "pade": lambda a: _pairs(
        lambda p, q: rm.pade(_floats(a[2:]), p, q, [0.0] * 64), [0.0] * int(a[0]), [0.0] * int(a[1])
    ),
    "pade_eval": lambda a: [rm.pade_eval(_floats(a[0:2]), _floats(a[2:4]), float(a[4]))],
    "series_reciprocal": _series(rm.series_reciprocal),
    "series_exp": _series(rm.series_exp),
    "series_log": _series(rm.series_log),
    "pslq": _relation(lambda f, rel: rm.pslq(f, 1000, 1000, rel)),
    "find_poly": _relation(lambda f, rel: rm.find_poly(f[0], 1000, 1000, rel)),
    "identify_linear": _relation(lambda f, rel: rm.identify_linear(f[0], [f[1]], 1000, 1000, rel)),
    "lll_reduce": _lattice(lambda b, c: [rm.lll_reduce(b, c), *b]),
    "hermite_normal_form": _lattice(lambda b, c: [rm.hermite_normal_form(b, c), *b]),
    "smith_normal_form": _lattice(_into(lambda _: 2, rm.smith_normal_form)),
    "integer_kernel": _lattice(_into(lambda c: c * c + 2, rm.integer_kernel)),
    "solve_integer": _lattice(
        lambda b, c: _filled(c + 2, lambda x: rm.solve_integer(b[:4], c, b[4:], x))
    ),
}


def test_fresh_points_f64() -> None:
    """Every f64 fresh row equals column O to the row bound k * eps * scale."""
    rows = [r.split("\t") for r in FRESH.read_text(encoding="utf-8").splitlines()]
    rows = [r for r in rows if r[0] == "f64" and len(r) == 13]
    for _, name, *rest in rows:
        args = [v for v in rest[:7] if v != "-"]
        scale, bound = float(rest[8]), float(rest[9]) * 2.0**-52 * float(rest[8])
        got, want = EVALUATE[name](args), rest[7].split(",")
        assert len(got) == len(want), (name, args, got, want)
        for g, w in zip(got, want, strict=True):
            label = (name, args, g, w, bound)
            if name not in FLOATS:
                assert int(g) == int(w), label
            elif scale == 0:
                assert (g, math.copysign(1.0, g)) == (float(w), math.copysign(1.0, float(w))), label
            else:
                assert abs(g - float(w)) <= bound, label
    assert len(rows) >= 60, "fresh f64 coverage"


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_contract_and_reset(suffix: str) -> None:
    """Core failures keep their C details, and the next call has fresh output."""
    call = getattr(rm, "cf_terms" + suffix)
    for x, kind, code, name, reason in [
        (math.nan, rm.InvalidInputError, 257, "x", "must be finite"),
        (2.0**-63, rm.NoValueError, 2, "", "x is outside the range 2^-62 <= |x| < 2^62"),
    ]:
        with pytest.raises(kind) as caught:
            call(x, [0] * 4)
        error = caught.value
        assert isinstance(error, rm.ExpmathError)
        assert error.status == code
        assert error.kind == (code & 255)
        assert error.kind_name == ("invalid_input" if code == 257 else "no_value")
        assert error.name == name
        assert error.reason == reason
        assert error.position == (0 if code == 257 else None)
        assert str(error) == f"{error.kind_name}: {name}: {reason}"
        assert (error.expected, error.found, error.index) == (None, None, None)
        assert (error.expected_value, error.found_value) == (None, None)
        out = [0] * 4
        assert call(1.5, out) == (2, True)
        assert out[:2] == [1, 2]
        assert error.reason == reason  # A later call cannot mutate the exception.


def test_missing_native_library(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    """An explicit missing override cannot fall back to an available library."""
    from pyrmathexpmath import _native

    missing = str(tmp_path / "missing-native-library")
    monkeypatch.setenv("RICEMATH_EXPMATH_LIB", missing)
    with pytest.raises(rm.LibraryNotFoundError) as caught:
        _native.load()
    assert missing in str(caught.value)
    assert isinstance(caught.value.__cause__, OSError)
    assert rm.cf_value([1, 2]) == 1.5
