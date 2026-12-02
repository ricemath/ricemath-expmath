"""Generate exact quadratic extension rows; cross-check without calling Rust."""

import argparse
import importlib
import math
import platform
import sys
from importlib.metadata import version
from itertools import islice
from pathlib import Path

# Oracle packages are installed in the separate oracle Python environment.
mp = importlib.import_module("mpmath")
sys.path.insert(0, str(Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")

LIMIT = (1 << 64) - 1


def evaluate(fn: str, args: tuple[int, ...]) -> tuple[str, list[int]]:
    """Validate in public order; compare exact O with independent route X."""
    if fn == "quadratic_cf":
        p, q, d, slots = args
        root = math.isqrt(d)
        error = next((name for name, invalid in (
            ("d", root * root == d or d > 1 << 40),
            ("q", q == 0 or abs(q) > 1 << 20),
            ("p", abs(p) > 1 << 20),
            ("q", q != 0 and (d - p * p) % q != 0),
        ) if invalid), None)
        if error is not None:
            return f"invalid:{error}", []
        value = (mp.mpf(p) + mp.sqrt(d)) / q
        seen, terms = {}, []
        while (p, q) not in seen:
            seen[p, q] = len(terms)
            a = (p + root + (q < 0)) // q
            terms.append(a)
            p = a * q - p
            q = (d - p * p) // q
        pre = seen[p, q]
        period = len(terms) - pre
        for i in range(len(terms) + period):
            a = int(mp.floor(value))
            expected = terms[i] if i < len(terms) else terms[pre + (i - pre) % period]
            assert a == expected, (args, i, a, expected)
            value = 1 / (value - a)
        return "-", [pre, period, *terms[:slots]]
    n = args[0]
    error = "n" if math.isqrt(n) ** 2 == n else (
        "k" if fn == "pell_nth" and args[1] == 0 else None)
    if error is not None:
        return f"invalid:{error}", []
    sign = -1 if fn == "pell_negative" else 1
    k = 1 if sign < 0 else args[1]
    # Positive fundamental solutions and their brute-force check reuse seed oracles.
    if sign > 0:
        try:
            x1, y1 = fm.pell_exact(n)
        except fm.NoValueError:
            assert fm.pell_brute(n, 100000) is None
            return "no_value", []
        brute = fm.pell_brute(n, 100000)
        assert brute == (x1, y1) if brute is not None else y1 > 100000
        x, y = 1, 0
        # Every positive Pell unit exceeds two, so power 64 is outside u64.
        for _ in range(min(k, 64)):
            x, y = x1 * x + n * y1 * y, x1 * y + y1 * x
        pair = [x, y]
    else:
        root, period, terms = fm.sqrt_cf_exact(n, 10**9)
        # cf_fraction has no i64 bound, unlike convergents_exact.
        convergent = fm.cf_fraction([root, *terms[:-1]])
        pair = [convergent.numerator, convergent.denominator] if period % 2 else None
    # Enumerate solutions independently for negative Pell and positive powers.
    solutions = ([math.isqrt(n * y * y + sign), y] for y in range(1, 100001)
                 if math.isqrt(n * y * y + sign) ** 2 == n * y * y + sign)
    brute = next(islice(solutions, k - 1, k), None)
    assert brute == pair if brute is not None else pair is None or pair[1] > 100000
    if pair is None or max(pair) > LIMIT:
        return "no_value", []
    x, y = pair
    assert x * x - n * y * y == sign
    return "-", pair


def main() -> None:
    """Write the nine-column fixture format, with exact integer results only."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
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
              f"numpy {version('numpy')}, scipy {version('scipy')}; date {date}"),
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
    with mp.workprec(3000):
        main()
