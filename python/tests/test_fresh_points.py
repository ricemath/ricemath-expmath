"""Replay the f64 rows of tests/sverif/generated/fresh_points.tsv against column O."""

import math
from pathlib import Path

import ricemath_expmath as rm

FRESH = Path(__file__).resolve().parents[2] / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FLOAT_OUTPUTS = frozenset(
    ["cf_value", "pade", "pade_eval", "series_reciprocal", "series_exp", "series_log"]
)


def _cf(name: str, a: list[str]) -> list | None:
    """Continued fraction and rational rows, or None for another function."""
    if name == "cf_terms":
        t = [0] * int(a[1])
        n, done = rm.cf_terms(float(a[0]), t)
        return [n, int(done), *t[:n]]
    if name == "convergents":
        t = [int(v) for v in a]
        p, q = [0] * len(t), [0] * len(t)
        rm.convergents(t, p, q)
        return p + q
    if name == "cf_value":
        return [rm.cf_value([int(v) for v in a])]
    if name == "best_rational":
        return list(rm.best_rational(float(a[0]), int(a[1])))
    if name == "rational_within":
        return list(rm.rational_within(float(a[0]), float(a[1])))
    if name == "farey_neighbors":
        (p1, q1), (p2, q2) = rm.farey_neighbors(int(a[0]), int(a[1]), int(a[2]))
        return [p1, q1, p2, q2]
    if name == "simplest_between":
        return list(rm.simplest_between(*(int(v) for v in a)))
    return None


def _quadratic(name: str, a: list[str]) -> list | None:
    """Quadratic and Pell rows, or None for another function."""
    i = [int(v) if "." not in v else 0 for v in a]
    pairs = {
        "pell": rm.pell,
        "pell_negative": rm.pell_negative,
        "pell_nth": rm.pell_nth,
        "pell_general_next": rm.pell_general_next,
    }
    if name in pairs:
        return list(pairs[name](*i))
    if name == "sqrt_cf":
        t = [0] * i[1]
        a0, n = rm.sqrt_cf(i[0], t)
        return [a0, n, *t[: min(n, len(t))]]
    if name == "quadratic_cf":
        t = [0] * i[3]
        pre, period = rm.quadratic_cf(i[0], i[1], i[2], t)
        return [pre, period, *t[: min(pre + period, len(t))]]
    if name == "pell_general":
        out = [(0, 0)] * i[2]
        n = rm.pell_general(i[0], i[1], out)
        return [n, *(v for pair in out[: min(n, len(out))] for v in pair)]
    return None


def _more(name: str, a: list[str]) -> list:
    """Pade, series, relation and lattice rows."""
    f = [float(v) for v in a]
    if name == "pade":
        num, den = [0.0] * int(f[0]), [0.0] * int(f[1])
        rm.pade(f[2:], num, den, [0.0] * 64)
        return num + den
    if name == "pade_eval":
        return [rm.pade_eval(f[0:2], f[2:4], f[4])]
    series = {
        "series_reciprocal": rm.series_reciprocal,
        "series_exp": rm.series_exp,
        "series_log": rm.series_log,
    }
    if name in series:
        out = [0.0] * len(f)
        series[name](f, out)
        return out
    rel = [0, 0]
    if name == "pslq":
        rm.pslq(f, 1000, 1000, rel)
        return rel
    if name == "find_poly":
        rm.find_poly(f[0], 1000, 1000, rel)
        return rel
    if name == "identify_linear":
        rm.identify_linear(f[0], [f[1]], 1000, 1000, rel)
        return rel
    cols, b = int(a[0]), [int(v) for v in a[1:]]
    if name == "lll_reduce":
        return [rm.lll_reduce(b, cols), *b]
    if name == "hermite_normal_form":
        return [rm.hermite_normal_form(b, cols), *b]
    if name == "smith_normal_form":
        d = [0, 0]
        return [rm.smith_normal_form(b, cols, d), *d]
    if name == "integer_kernel":
        k = [0] * (cols * cols + 2)
        return [rm.integer_kernel(b, cols, k), *k]
    if name == "solve_integer":
        x = [0] * (cols + 2)
        rm.solve_integer(b[:4], cols, b[4:], x)
        return x
    msg = f"unknown fresh function {name}"
    raise AssertionError(msg)


def evaluate(name: str, a: list[str]) -> list:
    """Call the Python binding of a fresh row; outputs follow the order of column O."""
    for part in (_cf, _quadratic):
        got = part(name, a)
        if got is not None:
            return got
    return _more(name, a)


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
        got = evaluate(name, args)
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
