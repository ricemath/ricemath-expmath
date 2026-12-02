"""Exact kernel/solver fixtures; independent Fraction rank and determinantal checks."""

import argparse
import importlib
import itertools
import math
import sys
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
nf = importlib.import_module("gen_normal_forms")

LIM = nf.LIM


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
                m[i] = [nf.chk(x - nf.chk(q * y)) for x, y in zip(m[i], m[p], strict=True)]
            if any(m[i][c] for i in range(p + 1, cols)):
                continue
            if v < 0:
                m[p] = [nf.chk(-x) for x in m[p]]
            for i in range(p):
                q = m[i][c] // abs(v)
                m[i] = [nf.chk(x - nf.chk(q * y)) for x, y in zip(m[i], m[p], strict=True)]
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


def oracle(a: list[list[int]], b: list[int], *, solve: bool) -> list[int] | None:
    """Route O, checked against independent route X; None means insoluble."""
    rows, cols = len(a), len(a[0])
    h = form(a)
    rho = sum(any(row[:rows]) for row in h)
    assert rho == rank(a)
    k = [row[rows:] for row in h[rho:]]
    assert len(k) == cols - rho
    assert all(sum(v * w for v, w in zip(row, vec, strict=True)) == 0 for row in a for vec in k)
    # Reuse the independent minor-based Smith invariants for saturation.
    assert not k or math.prod(nf.smith_x(k, cols)[1]) == 1
    if not solve:
        return [len(k), *itertools.chain.from_iterable(k), *([0] * (cols * rho + 2))]
    z = [0] * rho
    possible = True
    for i in range(rho):
        c = next(j for j in range(rows) if h[i][j])
        v = b[c]
        for prev in range(i):
            v = nf.chk(v - nf.chk(z[prev] * h[prev][c]))
        if v % h[i][c]:
            possible = False
            break
        z[i] = nf.chk(v // h[i][c])
    values = []
    if possible:
        for j in range(rows + cols):
            v = 0
            for i in range(rho):
                v = nf.chk(v + nf.chk(z[i] * h[i][j]))
            values.append(v)
        possible = values[:rows] == b
    augmented = [[*row, v] for row, v in zip(a, b, strict=True)]
    exists = rank(augmented) == rho and math.prod(nf.smith_x(a, cols)[1][:rho]) == math.prod(
        nf.smith_x(augmented, cols + 1)[1][:rho])
    assert possible == exists, (a, b)
    if not possible:
        return None
    x = values[rows:]
    assert all(sum(v * w for v, w in zip(row, x, strict=True)) == rhs
               for row, rhs in zip(a, b, strict=True))
    return [*x, 0, 0]


def main() -> None:
    """Generate deterministic cases and input-error rows."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    opt = parser.parse_args()
    rng = nf.Lcg(20261201)
    cases = [("zero", [[0, 0], [0, 0]]), ("zero_scalar", [[0]]), ("scalar", [[-7]]),
             ("divisible", [[2, 4], [0, 6]]), ("dependent", [[2, 4, 6], [-1, -2, -3]]),
             ("wide", [[rng.randint(-9, 9) for _ in range(7)]]),
             ("tall", [[i - 3] for i in range(7)]), ("limit", [[LIM, -LIM], [0, LIM]]),
             ("skip_pivot", [[0, 0, 0], [0, 2, 3]]),
             ("inverse_growth", [[1, -LIM, 0, 0], [0, 1, -LIM, 0],
                                 [0, 0, 1, -LIM], [0, 0, 0, 1]])]
    for rows, cols in ((1, 1), (2, 2), (2, 4), (4, 2), (3, 3), (4, 4)):
        cases.extend((f"random{rows}x{cols}_{i}",
                      [[rng.randint(-8, 8) for _ in range(cols)] for _ in range(rows)])
                     for i in range(2))
    cases.extend((f"overflow{i}", [[rng.randint(-LIM, LIM) for _ in range(4)] for _ in range(4)])
                 for i in range(3))
    lines, overflows = [], 0
    for name, a in cases:
        cols = len(a[0])
        b = [sum(row) for row in a]
        if any(abs(v) > LIM for v in b):
            b = [0] * len(a)
        b = [0, 0, 0, LIM] if name == "inverse_growth" else b
        for solve in (False, True):
            for suffix, rhs in [("", b), ("_probe", [1] * len(a))] if solve else [("", b)]:
                args = [cols, len(a), cols + 2 if solve else cols * cols + 2,
                        *itertools.chain.from_iterable(a), *(rhs if solve else [])]
                try:
                    result = oracle(a, rhs, solve=solve)
                    error = "-" if result is not None else "no_value"
                except nf.I64Error:
                    result, error = None, "no_value"
                    overflows += 1
                fn = "solve_integer" if solve else "integer_kernel"
                lines.append("\t".join((fn, name + suffix, ",".join(map(str, args)),
                                        error, ",".join(map(str, result or [])) or "-")))
    assert overflows
    errors = [("cols0", [0, 0, 0], "cols"), ("huge_cols", [(1 << 63) - 1, 0, 0], "a"),
              ("empty", [2, 0, 0], "a"), ("shape", [2, 1, 0, 1], "a"),
              ("size", [4, 5, 0] + [0] * 20, "a"),
              ("entry", [1, 1, 0, LIM + 1], "a"), ("min", [1, 1, 0, -(1 << 63)], "a"),
              ("negative_entry", [1, 1, 0, -LIM - 1], "a")]
    for fn in ("integer_kernel", "solve_integer"):
        for name, args, error in errors:
            lines.append(f"{fn}\t{name}\t{",".join(map(str, args))}\tinvalid:{error}\t-")
    for fn, name, args, error in (("integer_kernel", "short", [2, 1, 3, 1, 2], "kernel"),
                                  ("solve_integer", "b_short", [1, 1, 0, 1], "b"),
                                  ("solve_integer", "b_big", [1, 1, 0, 1, LIM + 1], "b"),
                                  ("solve_integer", "b_long", [1, 1, 0, 1, 0, 0], "b"),
                                  ("solve_integer", "b_negative", [1, 1, 0, 1, -LIM - 1], "b"),
                                  ("solve_integer", "b_min", [1, 1, 0, 1, -(1 << 63)], "b"),
                                  ("solve_integer", "x_short", [1, 1, 0, 1, 1], "x")):
        lines.append(f"{fn}\t{name}\t{",".join(map(str, args))}\tinvalid:{error}\t-")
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
