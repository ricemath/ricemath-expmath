"""Fixture generator of tests/data/normal_forms.tsv (Hermite and Smith normal forms).

Route O: exact Python integers by the method of the Rust doc (Euclid steps, sign fix, floor
reduction; Smith by pivots on the smallest entry), with the i64 bound checked at every step.
Route X: separate methods. Smith d_k = D_k / D_(k-1) with D_k the gcd of the k x k minors;
Hermite by a second loop in column order with the extended gcd. The run stops on a difference.
"""

import argparse
import itertools
import math
import sys
from pathlib import Path

Mat = list[list[int]]

I64 = 1 << 63
MAXN = 8
LIM = 1 << 20


class I64ErrorError_(Exception):
    """An intermediate value left the i64 range."""


class Lcg:
    """A fixed linear congruential generator, so the fixture is reproducible."""

    def __init__(self, seed: int) -> None:
        """Start at seed."""
        self.s = seed

    def randint(self, lo: int, hi: int) -> int:
        """An integer in lo..=hi."""
        self.s = (self.s * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return lo + (self.s >> 20) % (hi - lo + 1)

    def choice(self, xs: list[int]) -> int:
        """One of xs."""
        return xs[self.randint(0, len(xs) - 1)]


def chk(v: int) -> int:
    """Return v when it is in the i64 range."""
    if not -I64 <= v < I64:
        raise I64Error
    return v


def tdiv(a: int, b: int) -> int:
    """Quotient truncated toward zero."""
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def row_sub(m: Mat, d: int, s: int, q: int) -> None:
    """Row d minus q times row s, checked."""
    m[d] = [chk(x - chk(q * y)) for x, y in zip(m[d], m[s], strict=True)]


def col_sub(m: Mat, d: int, s: int, q: int) -> None:
    """Column d minus q times column s, checked."""
    for r in m:
        r[d] = chk(r[d] - chk(q * r[s]))


def hnf_o(m: Mat, cols: int) -> int:
    """Route O Hermite form in place; the rank."""
    rows = len(m)
    row = 0
    for col in range(cols):
        if row >= rows:
            break
        while True:
            cand = [(abs(m[r][col]), r) for r in range(row, rows) if m[r][col]]
            if not cand:
                break
            p = min(cand)[1]
            m[row], m[p] = m[p], m[row]
            pv = m[row][col]
            for r in range(row + 1, rows):
                row_sub(m, r, row, tdiv(m[r][col], pv))
            if all(m[r][col] == 0 for r in range(row + 1, rows)):
                if pv < 0:
                    m[row] = [-x for x in m[row]]
                for r in range(row):
                    row_sub(m, r, row, m[r][col] // abs(pv))
                row += 1
                break
    return row


def smith_o(m: Mat, cols: int) -> tuple[int, list[int]]:
    """Route O Smith diagonal; the rank and the diagonal."""
    rows = len(m)
    k = min(rows, cols)
    rank = 0
    for t in range(k):
        while True:
            cand = [
                (abs(m[r][c]), r, c)
                for r in range(t, rows)
                for c in range(t, cols)
                if m[r][c]
            ]
            if not cand:
                break
            _, r, c = min(cand)
            m[t], m[r] = m[r], m[t]
            for row in m:
                row[t], row[c] = row[c], row[t]
            pv = m[t][t]
            for r in range(t + 1, rows):
                row_sub(m, r, t, tdiv(m[r][t], pv))
            for c in range(t + 1, cols):
                col_sub(m, c, t, tdiv(m[t][c], pv))
            if any(m[r][t] for r in range(t + 1, rows)) or any(m[t][c] for c in range(t + 1, cols)):
                continue
            bad = [r for r in range(t + 1, rows) if any(m[r][c] % pv for c in range(t + 1, cols))]
            if bad:
                row_sub(m, t, bad[0], -1)
                continue
            rank += 1
            break
    return rank, [abs(m[t][t]) for t in range(k)]


def det(m: Mat) -> int:
    """Determinant by fraction-free elimination."""
    n = len(m)
    m = [r[:] for r in m]
    prev, sign = 1, 1
    for i in range(n - 1):
        if m[i][i] == 0:
            sw = next((r for r in range(i + 1, n) if m[r][i]), None)
            if sw is None:
                return 0
            m[i], m[sw] = m[sw], m[i]
            sign = -sign
        for r in range(i + 1, n):
            for c in range(i + 1, n):
                m[r][c] = (m[r][c] * m[i][i] - m[r][i] * m[i][c]) // prev
        prev = m[i][i]
    return sign * m[n - 1][n - 1]


def smith_x(m: Mat, cols: int) -> tuple[int, list[int]]:
    """Route X Smith by determinantal divisors."""
    rows = len(m)
    big_d = [1]
    for k in range(1, min(rows, cols) + 1):
        g = 0
        for rs in itertools.combinations(range(rows), k):
            for cs in itertools.combinations(range(cols), k):
                g = math.gcd(g, det([[m[r][c] for c in cs] for r in rs]))
        big_d.append(g)
    rank = max(k for k, g in enumerate(big_d) if g)
    d = [big_d[k] // big_d[k - 1] if k <= rank else 0 for k in range(1, len(big_d))]
    return rank, d


def xgcd(a: int, b: int) -> tuple[int, int, int]:
    """Extended gcd (g, x, y) with x a + y b = g."""
    x0, y0, x1, y1 = 1, 0, 0, 1
    while b:
        q = a // b
        a, b = b, a - q * b
        x0, x1 = x1, x0 - q * x1
        y0, y1 = y1, y0 - q * y1
    return a, x0, y0


def hnf_x(m: Mat, cols: int) -> int:
    """Route X Hermite form in place by the extended gcd; the rank."""
    rows = len(m)
    row = 0
    for col in range(cols):
        if row >= rows:
            break
        for i in range(row + 1, rows):
            a, b = m[row][col], m[i][col]
            if b == 0:
                continue
            g, x, y = xgcd(a, b)
            top = [x * u + y * v for u, v in zip(m[row], m[i], strict=True)]
            low = [(-b // g) * u + (a // g) * v for u, v in zip(m[row], m[i], strict=True)]
            m[row], m[i] = top, low
        if m[row][col] == 0:
            continue
        if m[row][col] < 0:
            m[row] = [-x for x in m[row]]
        for r in range(row):
            q = m[r][col] // m[row][col]
            m[r] = [u - q * v for u, v in zip(m[r], m[row], strict=True)]
        row += 1
    return row


def shape(m: Mat) -> Mat:
    """A copy of the matrix."""
    return [r[:] for r in m]


def rnd(rng: "Lcg", rows: int, cols: int, lim: int, rank: int | None = None) -> Mat:
    """A matrix of the given rank (full when None)."""
    if rank is None:
        return [[rng.randint(-lim, lim) for _ in range(cols)] for _ in range(rows)]
    left = [[rng.randint(-lim, lim) for _ in range(rank)] for _ in range(rows)]
    right = [[rng.randint(-lim, lim) for _ in range(cols)] for _ in range(rank)]
    cols_r = list(zip(*right, strict=True))
    return [[sum(a * b for a, b in zip(r, c, strict=True)) for c in cols_r] for r in left]


def cases(rng: "Lcg") -> list[tuple[str, Mat]]:
    """The named input matrices."""
    out = []
    shapes = [(2, 2), (3, 3), (2, 4), (4, 2), (1, 5), (5, 1), (3, 5), (5, 3), (4, 4)]
    out += [(f"rand{r}x{c}", rnd(rng, r, c, 9)) for r, c in shapes for _ in range(2)]
    defic = [(3, 3, 2), (4, 4, 1), (5, 4, 2), (3, 5, 2)]
    out += [(f"defic{r}x{c}", rnd(rng, r, c, 6, k)) for r, c, k in defic]
    out += [("zero3x3", [[0] * 3 for _ in range(3)]), ("zero1x4", [[0] * 4])]
    out += [("one1x1", [[-7]]), ("one0", [[0]])]
    out.append(("big8x8", rnd(rng, 8, 8, 5)))
    diag = [[(i + 1) * (i == j) * rng.choice([1, -1]) for j in range(8)] for i in range(8)]
    out.append(("sparse8x8", diag))
    out.append(("wide1x8", rnd(rng, 1, 8, LIM)))
    out.append(("max2x2", [[LIM, -LIM], [LIM, LIM - 1]]))
    out.append(("max2x8", rnd(rng, 2, 8, LIM)))
    out.append(("max8x1", [[rng.choice([LIM, -LIM, LIM - 3])] for _ in range(8)]))
    out.append(("div3x3", [[2, 0, 0], [0, 6, 0], [0, 0, 4]]))
    out.append(("mix2x2", [[2, 4], [4, -6]]))
    out += [(f"ovf8x8_{i}", rnd(rng, 8, 8, LIM)) for i in range(4)]
    return out


def fmt(vals: list[int]) -> str:
    """Comma separated integers."""
    return ",".join(str(v) for v in vals)


def errors() -> list[tuple[str, int, list[int], str]]:
    """The input error rows."""
    return [
        ("cols0", 0, [1, 2], "invalid:cols"),
        ("cols9", 9, [1] * 9, "invalid:cols"),
        ("len7", 3, [1] * 7, "invalid:a"),
        ("rows9", 1, [1] * 9, "invalid:a"),
        ("empty", 2, [], "invalid:a"),
        ("entry_hi", 2, [1, 2, 3, LIM + 1], "invalid:a"),
        ("entry_lo", 2, [-LIM - 1, 0, 0, 1], "invalid:a"),
    ]


def main() -> None:
    """Write the fixture file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/data/normal_forms.tsv")
    opt = ap.parse_args()
    rng = Lcg(20261201)
    lines = []
    n_ovf = 0
    for name, m in cases(rng):
        cols = len(m[0])
        args = fmt([cols] + [v for r in m for v in r])
        for fn in ("hermite_normal_form", "smith_normal_form"):
            work = shape(m)
            try:
                if fn == "hermite_normal_form":
                    rank = hnf_o(work, cols)
                    res = [v for r in work for v in r]
                    xr = shape(m)
                    xrank = hnf_x(xr, cols)
                    xres = [v for r in xr for v in r]
                else:
                    rank, d = smith_o(work, cols)
                    res = d
                    xrank, xres = smith_x(m, cols)
            except I64Error:
                n_ovf += 1
                lines.append(f"{fn}\t{name}\t{args}\tno_value\t-")
                continue
            if (rank, res) != (xrank, xres):
                sys.exit(f"routes O and X differ: {fn} {name} {m}")
            lines.append(f"{fn}\t{name}\t{args}\t-\t{fmt([rank, *res])}")
    if n_ovf == 0:
        sys.exit("no overflow row")
    fns = ("hermite_normal_form", "smith_normal_form")
    lines += [f"{fn}\t{n}\t{fmt([c, *e])}\t{er}\t-" for n, c, e, er in errors() for fn in fns]
    lines.append(f"smith_normal_form\tdiag_short\t{fmt([3, *range(1, 10)])}\tinvalid:diag\t-")
    head = [
        f"# generator: tools/oracle/gen_normal_forms.py 1.0; python {sys.version.split()[0]}; date {opt.date}",
        "# routes: O exact integers by the stated method (i64 bound checked); X determinantal divisors, extended gcd",
        "# args: cols, entries row-major; result: rank then H (row-major) or d_1 .. d_min(rows, cols)",
        "function\tcase\targs\terror\tresult",
    ]
    with Path(opt.out).open("w", encoding="utf-8") as f:
        f.write("\n".join([*head, *lines]) + "\n")
    print(f"wrote {len(lines)} rows, {n_ovf} overflow rows")


if __name__ == "__main__":
    main()
