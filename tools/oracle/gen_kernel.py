"""Exact kernel/solver fixtures; independent Fraction rank and determinantal checks."""

import argparse
import itertools
import math
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

LIM = 1 << 20


def checked(v: int) -> int:
    """Check every intermediate integer against i64."""
    if not -(1 << 63) <= v < 1 << 63:
        raise OverflowError
    return v


def form(a: list[list[int]]) -> list[list[int]]:
    """Own Euclidean row Hermite form of the augmented transpose."""
    rows, cols = len(a), len(a[0])
    m = [[a[j][i] for j in range(rows)] + [int(i == j) for j in range(cols)] for i in range(cols)]
    p = 0
    for c in range(rows + cols):
        while p < cols:
            candidates = [(abs(m[i][c]), i) for i in range(p, cols) if m[i][c]]
            if not candidates:
                break
            s = min(candidates)[1]
            m[p], m[s] = m[s], m[p]
            v = m[p][c]
            for i in range(p + 1, cols):
                q = abs(m[i][c]) // abs(v) * (1 if m[i][c] * v >= 0 else -1)
                m[i] = [checked(x - checked(q * y)) for x, y in zip(m[i], m[p], strict=True)]
            if any(m[i][c] for i in range(p + 1, cols)):
                continue
            if v < 0:
                m[p] = [checked(-x) for x in m[p]]
            for i in range(p):
                q = m[i][c] // abs(v)
                m[i] = [checked(x - checked(q * y)) for x, y in zip(m[i], m[p], strict=True)]
            p += 1
            break
    return m


def rank(a: list[list[int]]) -> int:
    """Independent rational Gaussian rank."""
    m = [[Fraction(v) for v in row] for row in a]
    p = 0
    for c in range(len(m[0])):
        s = next((i for i in range(p, len(m)) if m[i][c]), None)
        if s is None:
            continue
        m[p], m[s] = m[s], m[p]
        pivot = m[p][c]
        m[p] = [v / pivot for v in m[p]]
        for i in range(p + 1, len(m)):
            factor = m[i][c]
            m[i] = [x - factor * y for x, y in zip(m[i], m[p], strict=True)]
        p += 1
    return p


def determinant(a: list[list[int]]) -> int:
    """Independent cofactor determinant, including the empty minor."""
    if not a:
        return 1
    return sum((-1) ** j * v * determinant([r[:j] + r[j + 1:] for r in a[1:]])
               for j, v in enumerate(a[0]))


def divisor(a: list[list[int]], k: int) -> int:
    """Gcd of all minors of size k."""
    g = 0
    for rs in itertools.combinations(range(len(a)), k):
        for cs in itertools.combinations(range(len(a[0])), k):
            g = math.gcd(g, determinant([[a[i][j] for j in cs] for i in rs]))
    return g


def oracle(a: list[list[int]], b: list[int], *, solve: bool) -> list[int] | None:
    """Route O, checked against independent route X; None means insoluble."""
    rows, cols = len(a), len(a[0])
    h = form(a)
    rho = sum(any(row[:rows]) for row in h)
    assert rho == rank(a)
    k = [row[rows:] for row in h[rho:]]
    assert len(k) == cols - rho
    assert all(sum(v * w for v, w in zip(row, vec, strict=True)) == 0 for row in a for vec in k)
    assert not k or divisor(k, len(k)) == 1
    if not solve:
        return [len(k), *(v for row in k for v in row), *([0] * (cols * rho + 2))]
    z = [0] * rho
    possible = True
    for i in range(rho):
        c = next(j for j in range(rows) if h[i][j])
        v = b[c]
        for prev in range(i):
            v = checked(v - checked(z[prev] * h[prev][c]))
        if v % h[i][c]:
            possible = False
            break
        z[i] = checked(v // h[i][c])
    values = []
    if possible:
        for j in range(rows + cols):
            v = 0
            for i in range(rho):
                v = checked(v + checked(z[i] * h[i][j]))
            values.append(v)
        possible = values[:rows] == b
    augmented = [[*row, v] for row, v in zip(a, b, strict=True)]
    exists = rank(augmented) == rho and divisor(a, rho) == divisor(augmented, rho)
    assert possible == exists, (a, b)
    if not possible:
        return None
    x = values[rows:]
    assert all(sum(v * w for v, w in zip(row, x, strict=True)) == rhs
               for row, rhs in zip(a, b, strict=True))
    return [*x, 0, 0]


def fmt(v: list[int]) -> str:
    """Encode integer vector."""
    return ",".join(map(str, v)) or "-"


def error_rows() -> list[str]:
    """Generate the validation-order cases."""
    lines = []
    errors = [("cols0", [0, 0, 0], "cols"), ("huge_cols", [(1 << 63) - 1, 0, 0], "a"),
              ("empty", [2, 0, 0], "a"), ("shape", [2, 1, 0, 1], "a"),
              ("size", [4, 5, 0] + [0] * 20, "a"),
              ("entry", [1, 1, 0, LIM + 1], "a"), ("min", [1, 1, 0, -(1 << 63)], "a"),
              ("negative_entry", [1, 1, 0, -LIM - 1], "a")]
    for fn in ("integer_kernel", "solve_integer"):
        for name, args, error in errors:
            lines.append(f"{fn}\t{name}\t{fmt(args)}\tinvalid:{error}\t-")
    for fn, name, args, error in [("integer_kernel", "short", [2, 1, 3, 1, 2], "kernel"),
                                  ("solve_integer", "b_short", [1, 1, 0, 1], "b"),
                                  ("solve_integer", "b_big", [1, 1, 0, 1, LIM + 1], "b"),
                                  ("solve_integer", "b_long", [1, 1, 0, 1, 0, 0], "b"),
                                  ("solve_integer", "b_negative", [1, 1, 0, 1, -LIM - 1], "b"),
                                  ("solve_integer", "b_min", [1, 1, 0, 1, -(1 << 63)], "b"),
                                  ("solve_integer", "x_short", [1, 1, 0, 1, 1], "x")]:
        lines.append(f"{fn}\t{name}\t{fmt(args)}\tinvalid:{error}\t-")
    return lines


def randint(rng: Iterator[int], lo: int, hi: int) -> int:
    """Return the next bounded fixture input from a deterministic integer stream."""
    return lo + (next(rng) >> 20) % (hi - lo + 1)


def main() -> None:
    """Generate deterministic cases and input-error rows."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    opt = parser.parse_args()
    rng = itertools.accumulate(itertools.repeat(0),
        lambda s, _: (s * 6364136223846793005 + 1442695040888963407) % (1 << 64),
        initial=20261201)
    next(rng)
    cases = [("zero", [[0, 0], [0, 0]]), ("zero_scalar", [[0]]), ("scalar", [[-7]]),
             ("divisible", [[2, 4], [0, 6]]), ("dependent", [[2, 4, 6], [-1, -2, -3]]),
             ("wide", [[randint(rng, -9, 9) for _ in range(7)]]),
             ("tall", [[i - 3] for i in range(7)]), ("limit", [[LIM, -LIM], [0, LIM]]),
             ("skip_pivot", [[0, 0, 0], [0, 2, 3]]),
             ("inverse_growth", [[1, -LIM, 0, 0], [0, 1, -LIM, 0],
                                 [0, 0, 1, -LIM], [0, 0, 0, 1]])]
    for rows, cols in [(1, 1), (2, 2), (2, 4), (4, 2), (3, 3), (4, 4)]:
        cases.extend((f"random{rows}x{cols}_{i}",
                      [[randint(rng, -8, 8) for _ in range(cols)] for _ in range(rows)])
                     for i in range(2))
    cases.extend((f"overflow{i}", [[randint(rng, -LIM, LIM) for _ in range(4)] for _ in range(4)])
                 for i in range(3))
    lines, overflows = [], 0
    for name, a in cases:
        cols = len(a[0])
        x = [randint(rng, -2, 2) for _ in range(cols)]
        b = [sum(v * w for v, w in zip(row, x, strict=True)) for row in a]
        if any(abs(v) > LIM for v in b):
            b = [0] * len(a)
        b = [0, 0, 0, LIM] if name == "inverse_growth" else b
        for solve in (False, True):
            for suffix, rhs in [("", b), ("_probe", [1] * len(a))] if solve else [("", b)]:
                args = [cols, len(a), cols + 2 if solve else cols * cols + 2,
                        *(v for row in a for v in row), *(rhs if solve else [])]
                try:
                    result = oracle(a, rhs, solve=solve)
                    error = "-" if result is not None else "no_value"
                except OverflowError:
                    result, error = None, "no_value"
                    overflows += 1
                fn = "solve_integer" if solve else "integer_kernel"
                lines.append(f"{fn}\t{name}{suffix}\t{fmt(args)}\t{error}\t{fmt(result or [])}")
    assert overflows
    lines.extend(error_rows())
    header = [f"# generator: gen_kernel.py 1.0; python {sys.version.split()[0]}; date {opt.date}",
              "# precision: exact integers; mpmath/numpy/scipy: not used; tolerance: exact",
              "# routes O: augmented HNF; X: Fraction rank, residuals, gcd of minors",
              "# args: cols, rows, output length, A row-major, b (solver only)",
              "# result: d then full kernel output, or full x",
              "function\tcase\targs\terror\tresult"]
    Path("tests/data/kernel.tsv").write_text("\n".join(header + lines) + "\n", encoding="utf-8")
    print(f"wrote {len(lines)} rows; {overflows} overflows")


if __name__ == "__main__":
    main()
