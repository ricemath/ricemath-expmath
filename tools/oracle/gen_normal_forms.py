"""Fixture generator of tests/data/normal_forms.tsv (Hermite and Smith normal forms).

Route O: exact Python integers by the method of the Rust doc (Euclid steps, sign fix, floor
reduction; Smith by pivots on the smallest entry), with the i64 bound checked at every step.
Route X: separate methods. Smith d_k = D_k / D_(k-1) with D_k the gcd of the k x k minors;
Hermite by a second loop in column order with the extended gcd. The run stops on a difference.
"""

import argparse
import itertools
import math
import random
import sys

I64 = 1 << 63
MAXN = 8
LIM = 1 << 20


class Overflow(Exception):
    """An intermediate value left the i64 range."""


def chk(v):
    if not -I64 <= v < I64:
        raise Overflow
    return v


def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def row_sub(m, d, s, q):
    m[d] = [chk(x - chk(q * y)) for x, y in zip(m[d], m[s], strict=True)]


def col_sub(m, d, s, q):
    for r in m:
        r[d] = chk(r[d] - chk(q * r[s]))


def hnf_o(m, cols):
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


def smith_o(m, cols):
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


def det(m):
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


def smith_x(m, cols):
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


def xgcd(a, b):
    x0, y0, x1, y1 = 1, 0, 0, 1
    while b:
        q = a // b
        a, b = b, a - q * b
        x0, x1 = x1, x0 - q * x1
        y0, y1 = y1, y0 - q * y1
    return a, x0, y0


def hnf_x(m, cols):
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


def shape(m):
    return [r[:] for r in m]


def rnd(rng, rows, cols, lim, rank=None):
    if rank is None:
        return [[rng.randint(-lim, lim) for _ in range(cols)] for _ in range(rows)]
    left = [[rng.randint(-lim, lim) for _ in range(rank)] for _ in range(rows)]
    right = [[rng.randint(-lim, lim) for _ in range(cols)] for _ in range(rank)]
    return [[sum(a * b for a, b in zip(r, c, strict=True)) for c in zip(*right, strict=True)] for r in left]


def cases(rng):
    out = []
    for rows, cols in [(2, 2), (3, 3), (2, 4), (4, 2), (1, 5), (5, 1), (3, 5), (5, 3), (4, 4)]:
        for _ in range(2):
            out.append((f"rand{rows}x{cols}", rnd(rng, rows, cols, 9)))
    out += [(f"defic{r}x{c}", rnd(rng, r, c, 6, k)) for r, c, k in [(3, 3, 2), (4, 4, 1), (5, 4, 2), (3, 5, 2)]]
    out += [("zero3x3", [[0] * 3 for _ in range(3)]), ("zero1x4", [[0] * 4]), ("one1x1", [[-7]]), ("one0", [[0]])]
    out.append(("big8x8", rnd(rng, 8, 8, 5)))
    out.append(("sparse8x8", [[(i + 1) * (i == j) * rng.choice([1, -1]) for j in range(8)] for i in range(8)]))
    out.append(("wide1x8", rnd(rng, 1, 8, LIM)))
    out.append(("max2x2", [[LIM, -LIM], [LIM, LIM - 1]]))
    out.append(("max2x8", rnd(rng, 2, 8, LIM)))
    out.append(("max8x1", [[rng.choice([LIM, -LIM, LIM - 3]) for _ in range(1)] for _ in range(8)]))
    out.append(("div3x3", [[2, 0, 0], [0, 6, 0], [0, 0, 4]]))
    out.append(("mix2x2", [[2, 4], [4, -6]]))
    for i in range(4):
        out.append((f"ovf8x8_{i}", rnd(rng, 8, 8, LIM)))
    return out


def fmt(vals):
    return ",".join(str(v) for v in vals)


def errors():
    e = [("cols0", 0, [1, 2], "invalid:cols"), ("cols9", 9, [1] * 9, "invalid:cols")]
    e += [("len7", 3, [1] * 7, "invalid:a"), ("rows9", 1, [1] * 9, "invalid:a")]
    e += [("empty", 2, [], "invalid:a"), ("entry_hi", 2, [1, 2, 3, LIM + 1], "invalid:a")]
    e += [("entry_lo", 2, [-LIM - 1, 0, 0, 1], "invalid:a")]
    return e


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/data/normal_forms.tsv")
    opt = ap.parse_args()
    rng = random.Random(20261201)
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
            except Overflow:
                n_ovf += 1
                lines.append(f"{fn}\t{name}\t{args}\tno_value\t-")
                continue
            if (rank, res) != (xrank, xres):
                sys.exit(f"routes O and X differ: {fn} {name} {m}")
            lines.append(f"{fn}\t{name}\t{args}\t-\t{fmt([rank, *res])}")
    if n_ovf == 0:
        sys.exit("no overflow row")
    for name, cols, ent, err in errors():
        for fn in ("hermite_normal_form", "smith_normal_form"):
            lines.append(f"{fn}\t{name}\t{fmt([cols, *ent])}\t{err}\t-")
    lines.append(f"smith_normal_form\tdiag_short\t{fmt([3, *range(1, 10)])}\tinvalid:diag\t-")
    head = [
        f"# generator: tools/oracle/gen_normal_forms.py 1.0; python {sys.version.split()[0]}; date {opt.date}",
        "# routes: O exact integers by the stated method (i64 bound checked), X determinantal divisors and extended gcd",
        "# args: cols, entries row-major; result: rank then H (row-major) or the diagonal d_1 .. d_min(rows, cols)",
        "function\tcase\targs\terror\tresult",
    ]
    with open(opt.out, "w", encoding="utf-8") as f:
        f.write("\n".join([*head, *lines]) + "\n")
    print(f"wrote {len(lines)} rows, {n_ovf} overflow rows")


if __name__ == "__main__":
    main()
