"""Generate exact quadratic extension rows; cross-check without calling Rust."""

import argparse
import math
import platform
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy

LIMIT = (1 << 64) - 1


def expansion(p: int, q: int, d: int) -> tuple[int, list[int]]:
    """Route O: exact complete quotients, storing states independently of Floyd."""
    seen, terms = {}, []
    root = math.isqrt(d)
    while (p, q) not in seen:
        seen[p, q] = len(terms)
        a = (p + root + (q < 0)) // q
        terms.append(a)
        p = a * q - p
        q = (d - p * p) // q
    return seen[p, q], terms


def fundamental(n: int, sign: int) -> list[int] | None:
    """Route O: convergents; route X: brute-force y <= 100000 and residual."""
    _, terms = expansion(0, 1, n)
    period = len(terms) - 1
    count = period if sign < 0 or period % 2 == 0 else 2 * period
    result = None
    if sign > 0 or period % 2:
        p2, p1, q2, q1 = 0, 1, 1, 0
        for i in range(count):
            a = terms[0] if i == 0 else terms[1 + (i - 1) % period]
            p2, p1, q2, q1 = p1, a * p1 + p2, q1, a * q1 + q2
        assert p1 * p1 - n * q1 * q1 == sign
        result = [p1, q1]
    brute = brute_pell(n, sign, 1)
    assert brute == result if brute is not None else result is None or result[1] > 100000
    return result


def brute_pell(n: int, sign: int, k: int) -> list[int] | None:
    """Route X: enumerate positive solutions independently, in increasing y."""
    for y in range(1, 100001):
        square = n * y * y + sign
        x = math.isqrt(square)
        if x * x == square:
            k -= 1
            if k == 0:
                return [x, y]
    return None


def quadratic(args: tuple[int, ...]) -> tuple[str, list[int]]:
    """Exact complete quotients checked against high-precision reciprocals."""
    p, q, d, slots = args
    if math.isqrt(d) ** 2 == d or d > 1 << 40:
        return "invalid:d", []
    if q == 0 or abs(q) > 1 << 20:
        return "invalid:q", []
    if abs(p) > 1 << 20:
        return "invalid:p", []
    if (d - p * p) % q:
        return "invalid:q", []
    pre, terms = expansion(p, q, d)
    period = len(terms) - pre
    value = (mp.mpf(p) + mp.sqrt(d)) / q
    for i in range(len(terms) + period):
        a = int(mp.floor(value))
        expected = terms[i] if i < len(terms) else terms[pre + (i - pre) % period]
        assert a == expected, (args, i, a, expected)
        value = 1 / (value - a)
    return "-", [pre, period, *terms[:slots]]


def evaluate(fn: str, args: tuple[int, ...]) -> tuple[str, list[int]]:
    """Validate in public order, compute O and stop immediately on X disagreement."""
    if fn == "quadratic_cf":
        return quadratic(args)
    n = args[0]
    if math.isqrt(n) ** 2 == n:
        return "invalid:n", []
    if fn == "pell_nth" and args[1] == 0:
        return "invalid:k", []
    pair = fundamental(n, -1 if fn == "pell_negative" else 1)
    if pair is None or max(pair) > LIMIT:
        return "no_value", []
    if fn == "pell_nth":
        brute = brute_pell(n, 1, args[1])
        x1, y1 = pair
        x, y = 1, 0
        for _ in range(args[1]):
            x, y = x1 * x + n * y1 * y, x1 * y + y1 * x
            if max(x, y) > LIMIT:
                assert brute is None
                return "no_value", []
        assert brute == [x, y] if brute is not None else y > 100000
        assert x * x - n * y * y == 1
        pair = [x, y]
    return "-", pair


def main() -> None:
    """Write the nine-column fixture format, with exact integer results only."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.prec = 3000
    cf = [(0, 1, n, 30) for n in (2, 3, 7, 13, 23, 61, 151)]
    cf += [(p, q, d, slots) for p, q, d in (
        (1, 1, 2), (1, 2, 5), (1, -2, 5), (0, -1, 2),
        (7, 1, 2), (-7, 1, 2), (7, -1, 2), (-7, -1, 2),
        (5, 3, 7), (-5, -3, 7), (1048576, 1, 2),
        (-1048576, -1, 2), (0, 1048576, 1 << 39),
        (0, -1048576, 1 << 39), (0, 1, (1 << 40) - 1),
    ) for slots in (0, 1, 40)]
    cf += [(p, q, d, 4) for p, q, d in (
        (0, 1, 0), (0, 0, 4), (0, 1, (1 << 40) + 1),
        (0, 0, 2), (0, 1048577, 2), (0, -1048577, 2),
        (1048577, 1, 2), (-1048577, 1, 2), (0, 3, 2),
        (-(1 << 63), -(1 << 63), 2), (-(1 << 63), 1, 2),
        (0, -1, (1 << 64) - 1),
    )]
    negative = [(n,) for n in (0, 1, 4, 2, 3, 5, 7, 10, 13, 17, 26, 29, 41, 61,
                               109, 181, 661, 991, 9949, (1 << 62) + 1, (1 << 64) - 1)]
    nth = [(n, k) for n, k in ((0, 0), (4, 1), (2, 0), (661, 0), (2, 1), (2, 2),
                              (2, 25), (2, 26), (3, 3), (5, 4), (7, 2), (13, 2),
                              (61, 2), (61, 3), (661, 1), (2, (1 << 32) - 1),
                              ((1 << 62) + 1, 2))]
    lines = [(f"# generator: tools/oracle/gen_quadratic_cf.py 1.0; "
              f"python {platform.python_version()}, mpmath {mp.__version__}, "
              f"numpy {np.__version__}, scipy {scipy.__version__}; date {date}"),
             "# precision: 3000 bits; O exact integers; X mpmath and brute-force Pell y <= 1e5",
             "# all integer rows exact; scale=0, k=0; x absent after generator cross-check",
             "function\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    for fn, cases in (("quadratic_cf", cf), ("pell_negative", negative), ("pell_nth", nth)):
        for case, args in enumerate(cases):
            error, values = evaluate(fn, args)
            for index, value in enumerate(values if error == "-" else [0]):
                encoded = ",".join(map(str, args))
                lines.append(f"{fn}\tc{case}\t{encoded}\t{index}\t{error}\t{value}\t0\t0\t-")
    path = Path(__file__).resolve().parents[2] / "tests/data/quadratic_cf.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
