"""Replay the f64 rows of tests/sverif/generated/fresh_points.tsv against column O."""

import math
from collections.abc import Callable
from pathlib import Path

import ricemath_expmath as rm

FRESH = Path(__file__).resolve().parents[2] / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FLOAT_OUTPUTS = frozenset(
    ["cf_value", "pade", "pade_eval", "series_reciprocal", "series_exp", "series_log"]
)


def _ints(a: list[str]) -> list[int]:
    return [int(v) for v in a]


def _floats(a: list[str]) -> list[float]:
    return [float(v) for v in a]


def _cf_terms(a: list[str]) -> list:
    t = [0] * int(a[1])
    n, done = rm.cf_terms(float(a[0]), t)
    return [n, int(done), *t[:n]]


def _convergents(a: list[str]) -> list:
    t = _ints(a)
    p, q = [0] * len(t), [0] * len(t)
    rm.convergents(t, p, q)
    return p + q


def _farey(a: list[str]) -> list:
    (p1, q1), (p2, q2) = rm.farey_neighbors(*_ints(a))
    return [p1, q1, p2, q2]


def _sqrt_cf(a: list[str]) -> list:
    n, size = _ints(a)
    t = [0] * size
    a0, period = rm.sqrt_cf(n, t)
    return [a0, period, *t[: min(period, size)]]


def _quadratic_cf(a: list[str]) -> list:
    p, q, d, size = _ints(a)
    t = [0] * size
    pre, period = rm.quadratic_cf(p, q, d, t)
    return [pre, period, *t[: min(pre + period, size)]]


def _pell_general(a: list[str]) -> list:
    n, c, size = _ints(a)
    out = [(0, 0)] * size
    count = rm.pell_general(n, c, out)
    return [count, *(v for pair in out[: min(count, size)] for v in pair)]


def _pade(a: list[str]) -> list:
    f = _floats(a)
    num, den = [0.0] * int(f[0]), [0.0] * int(f[1])
    rm.pade(f[2:], num, den, [0.0] * 64)
    return num + den


def _series(fn: Callable) -> Callable[[list[str]], list]:
    def run(a: list[str]) -> list:
        out = [0.0] * len(a)
        fn(_floats(a), out)
        return out

    return run


def _relation(call: Callable[[list[float], list[int]], object]) -> Callable[[list[str]], list]:
    def run(a: list[str]) -> list:
        rel = [0, 0]
        call(_floats(a), rel)
        return rel

    return run


def _lattice(call: Callable[[list[int], int], list]) -> Callable[[list[str]], list]:
    def run(a: list[str]) -> list:
        return call(_ints(a[1:]), int(a[0]))

    return run


def _lll(b: list[int], cols: int) -> list:
    return [rm.lll_reduce(b, cols), *b]


def _hermite(b: list[int], cols: int) -> list:
    return [rm.hermite_normal_form(b, cols), *b]


def _smith(b: list[int], cols: int) -> list:
    d = [0, 0]
    return [rm.smith_normal_form(b, cols, d), *d]


def _kernel(b: list[int], cols: int) -> list:
    k = [0] * (cols * cols + 2)
    return [rm.integer_kernel(b, cols, k), *k]


def _solve(b: list[int], cols: int) -> list:
    x = [0] * (cols + 2)
    rm.solve_integer(b[:4], cols, b[4:], x)
    return x


# Each entry calls the Python binding; outputs follow the order of column O.
EVALUATE: dict[str, Callable[[list[str]], list]] = {
    "cf_terms": _cf_terms,
    "convergents": _convergents,
    "cf_value": lambda a: [rm.cf_value(_ints(a))],
    "best_rational": lambda a: list(rm.best_rational(float(a[0]), int(a[1]))),
    "rational_within": lambda a: list(rm.rational_within(*_floats(a))),
    "farey_neighbors": _farey,
    "simplest_between": lambda a: list(rm.simplest_between(*_ints(a))),
    "sqrt_cf": _sqrt_cf,
    "pell": lambda a: list(rm.pell(*_ints(a))),
    "pell_negative": lambda a: list(rm.pell_negative(*_ints(a))),
    "pell_nth": lambda a: list(rm.pell_nth(*_ints(a))),
    "pell_general_next": lambda a: list(rm.pell_general_next(*_ints(a))),
    "quadratic_cf": _quadratic_cf,
    "pell_general": _pell_general,
    "pade": _pade,
    "pade_eval": lambda a: [rm.pade_eval(_floats(a[0:2]), _floats(a[2:4]), float(a[4]))],
    "series_reciprocal": _series(rm.series_reciprocal),
    "series_exp": _series(rm.series_exp),
    "series_log": _series(rm.series_log),
    "pslq": _relation(lambda f, rel: rm.pslq(f, 1000, 1000, rel)),
    "find_poly": _relation(lambda f, rel: rm.find_poly(f[0], 1000, 1000, rel)),
    "identify_linear": _relation(
        lambda f, rel: rm.identify_linear(f[0], [f[1]], 1000, 1000, rel)
    ),
    "lll_reduce": _lattice(_lll),
    "hermite_normal_form": _lattice(_hermite),
    "smith_normal_form": _lattice(_smith),
    "integer_kernel": _lattice(_kernel),
    "solve_integer": _lattice(_solve),
}


def test_fresh_points_f64() -> None:
    """Every f64 fresh row equals column O to the row bound k * eps * scale."""
    count = 0
    for row in FRESH.read_text(encoding="utf-8").splitlines():
        if not row.startswith("f64\t"):
            continue
        fields = row.split("\t")
        assert len(fields) == 13, row
        name = fields[1]
        args = [v for v in fields[2:9] if v != "-"]
        want = fields[9].split(",")
        scale = float(fields[10])
        bound = float(fields[11]) * 2.0**-52 * scale
        got = EVALUATE[name](args)
        assert len(got) == len(want), (name, args, got, want)
        for j, (g, w) in enumerate(zip(got, want, strict=True)):
            label = (name, args, j, g, w, bound)
            if name not in FLOAT_OUTPUTS:
                assert int(g) == int(w), label
            elif scale == 0:
                assert math.copysign(1.0, g) == math.copysign(1.0, float(w)), label
                assert g == float(w), label
            else:
                assert abs(g - float(w)) <= bound, label
        count += 1
    assert count >= 60, "fresh f64 coverage"
