"""Print the lines of capi/examples/example.c through the Python package."""

import math
import sys

import ricemath_expmath as rm

# The package wraps no constant function: these values are the double rounding
# of pi, its low part, and the float rounding (nine digits are printed).
PI = math.pi
PI_LOW = 1.2246467991473532e-16
PI_F32 = float.fromhex("0x1.921fb6p+1")


def main() -> None:
    """Write each line in the format of the C example."""
    out = sys.stdout.write
    out(f"pi: {PI:.17g}\n")
    out(f"pi dd: {PI:.17g} {PI_LOW:.17g}\n")
    shown = [0] * 8
    n, complete = rm.cf_terms(PI, shown)
    out(f"cf: {n} {int(complete)} " + " ".join(str(t) for t in shown[:n]) + "\n")
    p, q = rm.best_rational(PI, 113)
    out(f"rational: {p}/{q}\n")
    x, y = rm.pell(61)
    out(f"pell: {x} {y}\n")
    coeffs = [0] * 3
    rm.find_poly(1.4142135623730951, 100, 1000, coeffs)
    out("poly: " + " ".join(str(c) for c in coeffs) + "\n")
    out(f"pi f32: {PI_F32:.9g}\n")
    try:
        rm.pell(4)
    except rm.ExpmathError as error:
        out(
            f"error: {error.status} {error.kind} {error.kind_name} "
            f"{error.position} {error.name}: {error.reason}\n"
        )


if __name__ == "__main__":
    main()
