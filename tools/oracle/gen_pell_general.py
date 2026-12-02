"""Generate exact generalized Pell fixtures, independently checking every solution."""

import argparse
import importlib
import math
import platform
import sys
from importlib.metadata import version
from itertools import chain
from operator import itemgetter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
LIMIT = (1 << 64) - 1


def convergents(n: int) -> list[tuple[int, int]]:
    """Route O: square-root periods followed by one or two periods of convergents."""
    root, period, terms = fm.sqrt_cf_exact(n, 10**9)
    terms *= 2 if period % 2 else 1
    terms = [root, *terms[:-1]]
    fractions = (fm.cf_fraction(terms[:end]) for end in range(1, len(terms) + 1))
    return [(value.numerator, value.denominator) for value in fractions]


def brute(n: int, c: int, bound: int) -> list[tuple[int, int]]:
    """Route X: enumerate y, using exact offset elimination for very large bounds."""
    if bound <= 100000:
        pairs = [(math.isqrt(n * y * y + c), y) for y in range(1, bound + 1)]
    else:
        # For a solution x = root*y + t, t >= 0: t < 0 would give |c| >= 2*root.
        # Also 2*root*y*t <= (n-root^2)*y^2+c bounds every possible t below.
        # Solve the resulting quadratic in y exactly, eliminating impossible y
        # without consulting a continued fraction or the O candidates.
        root = math.isqrt(n)
        delta = n - root * root
        last = (delta * bound + abs(c)) // (2 * root)
        pairs = []
        for t in range(last + 1):
            disc = n * t * t - delta * c
            if disc < 0 or math.isqrt(disc) ** 2 != disc:
                continue
            for numerator in {root * t - math.isqrt(disc), root * t + math.isqrt(disc)}:
                y, remainder = divmod(numerator, delta)
                if remainder == 0 and 1 <= y <= bound:
                    pairs.append((root * y + t, y))
    return sorted({(x, y) for x, y in pairs
                   if x >= 1 and x * x - n * y * y == c and math.gcd(x, y) == 1},
                  key=itemgetter(1))


def evaluate(fn: str, args: tuple[int, ...]) -> tuple[str, list[int]]:
    """Check validation order, exact O against X, and representability."""
    n, c, slots = args
    if n < 2 or math.isqrt(n) ** 2 == n:
        return "invalid:n", []
    if fn == "pell_general":
        if c == 0 or c * c >= n:
            return "invalid:c", []
    elif args[2] == 0:
        return "invalid:y", []
    candidates = convergents(n)
    x1, y1 = candidates[-1]
    if max(x1, y1) > LIMIT:
        return "no_value", []
    if fn == "pell_general":
        pairs = [(x, y) for x, y in candidates if x * x - n * y * y == c]
        assert pairs == brute(n, c, y1), (n, c, pairs)
        return "-", [len(pairs), *chain.from_iterable(pairs[:slots])]
    _, x, y = args
    # Multiply in the quadratic ring; X checks the norm independently.
    nx, ny = x * x1 + n * y * y1, x * y1 + y * x1
    assert nx * nx - n * ny * ny == x * x - n * y * y
    return ("no_value", []) if max(nx, ny) > LIMIT else ("-", [nx, ny])


def main() -> None:
    """Write exact rows in the existing nine-column format."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    general = [(n, c, 8) for n in (2, 3, 5, 7, 13, 17, 19, 22, 29, 41)
               for c in (-1, 1)]
    general += [(n, c, 8) for n in (5, 7, 13, 19) for c in (-2, 2)]
    general += [(13, c, slots) for c in (-3, 3) for slots in (0, 1, 2, 8)]
    general += [(n, c, 8) for n, c in (
        ((1 << 62) + 1, -1), ((1 << 62) + 1, 1), (LIMIT, 1),
        (661, 1), (991, -1), (6582, 1), (6582, -1), (0, 0), (1, 1), (4, 1), (2, 0),
        (((1 << 32) - 1) ** 2, 0), (2, 2), (2, -2), (13, -(1 << 63)), (13, (1 << 63) - 1))]
    successors = [(n, x, y) for n in (2, 3, 5, 7, 13) for x, y in brute(n, 1, 100)]
    successors += [(n, x, y) for n, x, y in (
        (2, 1, 1), (13, 7, 2), (13, 137, 38), (2, 0, 1),
        (2, LIMIT, 1), (2, 1, LIMIT), (LIMIT, LIMIT, LIMIT),
        ((1 << 62) + 1, 1, 1), (661, 1, 1), (6582, 1, 1), (661, 1, 0),
        (0, 0, 0), (1, 1, 1), (4, 1, 0), (2, 1, 0))]
    lines = [("# generator: tools/oracle/gen_pell_general.py 1.0; "
              f"python {platform.python_version()}; date {date}"),
             f"# mpmath {version('mpmath')}; numpy {version('numpy')}; scipy {version('scipy')}",
             "# precision: exact Python integers; numerical packages unused by these routes",
             "# O convergents; X exhaustive y <= y1 (offset elimination for large y1)",
             "# successors: exact multiplication and independent norm identity",
             "# all integer rows exact; scale=0, k=0; x absent after generator cross-check",
             "function\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    for fn, cases in (("pell_general", general), ("pell_general_next", successors)):
        for case, args in enumerate(cases):
            error, values = evaluate(fn, args)
            for index, value in enumerate(values if error == "-" else [0]):
                lines.append("\t".join((fn, f"c{case}", ",".join(map(str, args)),
                                        str(index), error, str(value), "0", "0", "-")))
    target = Path(__file__).resolve().parents[2] / "tests/data/pell_general.tsv"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
