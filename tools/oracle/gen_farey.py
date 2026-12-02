"""Generate exact Farey neighbor rows and verify them by bounded-denominator search."""
from fractions import Fraction
from math import gcd

CASES = ((2, 5, 5), (2, 5, 10), (-2, 5, 8), (0, 1, 20), (1, 1, 1))


def neighbors(p: int, q: int, n: int) -> tuple[Fraction, Fraction]:
    values = sorted({Fraction(a, b) for b in range(1, n + 1) for a in range(-n, n + 1)})
    center = Fraction(p, q)
    index = values.index(center)
    return values[index - 1], values[index + 1]


def main() -> None:
    lines = ["function\tcase\targs\tleft\tright"]
    for p, q, n in CASES:
        left, right = neighbors(p, q, n)
        assert gcd(p, q) == 1 and left < Fraction(p, q) < right
        lines.append(f"farey_neighbors\t{p}_{q}_{n}\t{p},{q},{n}\t{left}\t{right}")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
