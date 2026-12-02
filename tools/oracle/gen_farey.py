"""Generate exact rows for tests/data/farey.tsv.

Route O: exact Fractions by the integer method of spec/farey.yaml.
Route X: brute force over every denominator up to the bound (n, or q1 + q2 for simplest_between).
The generator stops on the first disagreement between O and X.

Run the configured oracle Python with -I and --date YYYY-MM-DD.
"""

import argparse
import pathlib
from fractions import Fraction
from math import gcd

OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "farey.tsv"
LIMIT = 2**31

NEIGHBOR_CASES = [
    (p, q, n)
    for q in range(1, 7)
    for p in range(-6, 7)
    if gcd(p, q) == 1
    for n in sorted({q, q + 1, 12})
]
NEIGHBOR_CASES += [(3, 1, 1), (-3, 1, 9), (0, 1, 20), (1, 1, 1), (5, 7, 7)]

BETWEEN_CASES = [
    (1, 3, 1, 2), (-1, 3, 1, 4), (3, 2, 2, 1), (1, 3, 2, 3), (2, 7, 1, 2),
    (-1, 2, -2, 7), (0, 1, 1, 3), (-1, 1, 1, 1), (1, 4, 1, 3), (5, 3, 7, 3),
    (-7, 3, -5, 3), (1, 2, 1, 1), (0, 1, 1, 1000), (99, 100, 1, 1), (-1, 1, 0, 1),
    (2, 5, 3, 7), (1, 6, 1, 5), (3, 8, 5, 8),
]

ERROR_CASES = [
    ("farey_neighbors", (2, 0, 5), "q"),
    ("farey_neighbors", (3, 4, 9), "p"),
    ("farey_neighbors", (2, 5, 4), "n"),
    ("farey_neighbors", (1, 2, LIMIT + 1), "n"),
    ("simplest_between", (1, 0, 1, 2), "q1"),
    ("simplest_between", (1, 2, 1, 0), "q2"),
    ("simplest_between", (LIMIT + 1, 1, 2, 1), "p1"),
    ("simplest_between", (1, 2, 1, 2), "p2"),
    ("simplest_between", (3, 2, 1, 1), "p2"),
]


def neighbors_exact(p: int, q: int, n: int) -> tuple[tuple[int, int], tuple[int, int]]:
    """Route O: extended Euclid, then the step t along the family of neighbors."""
    # b0 in 1..=q and a0 with p*b0 - q*a0 = 1
    b0, a0 = _solve(p, q)
    t = (n - b0) // q
    left = (a0 + t * p, b0 + t * q)
    # d in 1..=q and c with q*c - p*d = 1
    d0, c0 = _solve_right(p, q)
    s = (n - d0) // q
    right = (c0 + s * p, d0 + s * q)
    return _reduced(left), _reduced(right)


def _solve(p: int, q: int) -> tuple[int, int]:
    """Return (b0, a0) with b0 in 1..=q and p*b0 - q*a0 = 1."""
    if q == 1:
        return 1, p - 1
    x, _y = _ext_gcd(p % q, q)
    # p*x ≡ 1 (mod q)
    b0 = x % q or q
    a0 = (p * b0 - 1) // q
    return b0, a0


def _solve_right(p: int, q: int) -> tuple[int, int]:
    """Return (d0, c0) with d0 in 1..=q and q*c0 - p*d0 = 1."""
    d0 = (-_ext_gcd(p % q, q)[0]) % q or q if q > 1 else 1
    c0 = (1 + p * d0) // q
    return d0, c0


def _ext_gcd(a: int, b: int) -> tuple[int, int]:
    """Return (x, y) with a*x + b*y = gcd(a, b) = 1."""
    x0, x1, y0, y1 = 1, 0, 0, 1
    while b:
        k = a // b
        a, b = b, a - k * b
        x0, x1 = x1, x0 - k * x1
        y0, y1 = y1, y0 - k * y1
    return x0, y0


def _reduced(pair: tuple[int, int]) -> tuple[int, int]:
    value = Fraction(pair[0], pair[1])
    return value.numerator, value.denominator


def neighbors_brute(p: int, q: int, n: int) -> tuple[tuple[int, int], tuple[int, int]]:
    """Route X: nearest fractions with denominator <= n on each side of p/q."""
    center = Fraction(p, q)
    below = None
    above = None
    for d in range(1, n + 1):
        for k in range(-d * (abs(p) + 2), d * (abs(p) + 2) + 1):
            value = Fraction(k, d)
            if value < center and (below is None or value > below):
                below = value
            if value > center and (above is None or value < above):
                above = value
    assert below is not None
    assert above is not None
    return (below.numerator, below.denominator), (above.numerator, above.denominator)


def between_exact(p1: int, q1: int, p2: int, q2: int) -> tuple[int, int]:
    """Route O: simplest fraction strictly inside (lo, hi) by floor and reciprocal descent."""
    lo, hi = Fraction(p1, q1), Fraction(p2, q2)
    value = _simplest(lo, hi)
    return value.numerator, value.denominator


def _simplest(lo: Fraction, hi: Fraction | None) -> Fraction:
    """Simplest fraction in (lo, hi); hi None means +infinity; requires lo < hi."""
    if lo < 0 and (hi is None or hi > 0):
        return Fraction(0)
    if hi is None:
        return Fraction(lo.numerator // lo.denominator + 1)
    if hi <= 0:
        return -_simplest(-hi, -lo)
    floor_lo = lo.numerator // lo.denominator
    if floor_lo + 1 < hi:
        return Fraction(floor_lo + 1)
    x = 1 / (hi - floor_lo)
    y = None if lo == floor_lo else 1 / (lo - floor_lo)
    return floor_lo + 1 / _simplest(x, y)


def between_brute(p1: int, q1: int, p2: int, q2: int) -> tuple[int, int]:
    """Route X: smallest denominator, then the smallest |p|, in the open interval."""
    lo, hi = Fraction(p1, q1), Fraction(p2, q2)
    for d in range(1, q1 + q2 + 1):
        found = [k for k in range(-2 * (abs(p1) + abs(p2)) - 2, 2 * (abs(p1) + abs(p2)) + 3)
                 if lo < Fraction(k, d) < hi]
        if found:
            k = min(found, key=lambda v: (abs(v), v))
            reduced = Fraction(k, d)
            return reduced.numerator, reduced.denominator
    message = "no fraction found in the bound"
    raise AssertionError(message)


def main() -> None:
    """Generate and validate exact fixture rows."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    lines = [
        f"# farey rows; generator tools/oracle/gen_farey.py; date {args.date}; exact integer rows",
        "function\tcase\targs\tresult",
    ]
    for p, q, n in NEIGHBOR_CASES:
        exact = neighbors_exact(p, q, n)
        brute = neighbors_brute(p, q, n)
        if exact != brute:
            message = f"stop: neighbors differ at {(p, q, n)}: {exact} vs {brute}"
            raise SystemExit(message)
        left, right = exact
        lines.append(
            f"farey_neighbors\t{p}_{q}_{n}\t{p},{q},{n}\t{left[0]}/{left[1]} {right[0]}/{right[1]}"
        )
    for p1, q1, p2, q2 in BETWEEN_CASES:
        exact = between_exact(p1, q1, p2, q2)
        brute = between_brute(p1, q1, p2, q2)
        if exact != brute:
            message = f"stop: between differ at {(p1, q1, p2, q2)}: {exact} vs {brute}"
            raise SystemExit(message)
        lines.append(
            f"simplest_between\t{p1}_{q1}_{p2}_{q2}\t{p1},{q1},{p2},{q2}\t{exact[0]}/{exact[1]}"
        )
    for name, args_, error in ERROR_CASES:
        text = ",".join(str(v) for v in args_)
        lines.append(f"{name}\terror_{error}\t{text}\terror:{error}")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(lines) - 2} rows to {OUT}")


if __name__ == "__main__":
    main()
