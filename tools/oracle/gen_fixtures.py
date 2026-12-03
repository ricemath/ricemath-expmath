"""Writes the fixtures of ricemath-expmath and their MANIFEST.

Run from the repository root with a Python that has mpmath, numpy and scipy:
    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/cases.tsv (f64), cases_f32.tsv (f32) and MANIFEST, and prints the table of
constants for the stub doc of src/constants.rs. It stops when route O and route S differ, when
the float model of a stated method misses route O in a case that must hold, or when a stated
decision of LLL is near a tie.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import platform
import random
import sys
from fractions import Fraction

import mpmath
import numpy as np
import scipy
from mpmath import mpf

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")

ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
COLUMNS = ["function", "case", "args", "index", "error", "o", "scale", "k", "x"]
NAN = float("nan")
INF = float("inf")


def fmt(v: float | np.floating) -> str:
    """Return the text of a number: an int as digits, a float by repr (round trip)."""
    if isinstance(v, int):
        return str(v)
    return repr(float(v))


class Gen:
    """The rows of one fixture file (one type)."""

    def __init__(self, t: type) -> None:
        """Start an empty file for the type t (np.float64 or np.float32)."""
        self.t = t
        self.eps = float(np.finfo(t).eps)
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.dropped: list[str] = []

    def r(self, v: float) -> float:
        """Round an input value to the type (as an exact float)."""
        return float(self.t(v))

    def ints(self, fn: str, case: str, args: list, values: list[int]) -> None:
        """Add one exact integer row per value."""
        a = ",".join(fmt(v) for v in args) or "-"
        for i, v in enumerate(values):
            self.rows.append([fn, case, a, str(i), "-", str(int(v)), "0", "0", "-"])
        self.worst.setdefault(fn, 0.0)

    def floats(self, fn: str, case: str, args: list, spec: list[tuple]) -> None:
        """Add float rows; spec items are (oracle, model, scale, x or None)."""
        a = ",".join(fmt(v) for v in args) or "-"
        for i, (o, model, scale, x) in enumerate(spec):
            of = float(o)
            if scale == 0:
                k, err = 0.0, abs(float(model) - of)
                if err != 0:
                    msg = f"{fn} {case}: exact row, model differs"
                    raise RuntimeError(msg)
            else:
                err = float(abs(mpf(float(model)) - o)) / (self.eps * scale)
                k = 16.0
                while k < 4 * err:
                    k *= 2
            self.worst[fn] = max(self.worst.get(fn, 0.0), err if scale else 0.0)
            xs = "-" if x is None else fmt(x)
            row = [fn, case, a, str(i), "-", fmt(of), fmt(scale), fmt(k), xs]
            self.rows.append(row)

    def error(self, fn: str, case: str, args: list, err: str) -> None:
        """Add one error row (error InvalidInput:<name> or NoValue)."""
        a = ",".join(fmt(v) for v in args) or "-"
        self.rows.append([fn, case, a, "0", err, "-", "-", "-", "-"])


def mp_exact(v: Fraction) -> mpf:
    """Return a Fraction at 60 digits."""
    return mpf(v.numerator) / v.denominator


# ---------------------------------------------------------------- contfrac


def gen_contfrac(g: Gen) -> None:
    """Rows of cf_terms, convergents and cf_value."""
    xs = [
        ("pi", math.pi, 40),
        ("pi_cut5", math.pi, 5),
        ("e", math.e, 40),
        ("sqrt2", math.sqrt(2), 40),
        ("phi", (1 + math.sqrt(5)) / 2, 60),
        ("tenth", 0.1, 40),
        ("third", 1 / 3, 40),
        ("neg", -2.75, 10),
        ("neg_small", -0.3, 40),
        ("zero", 0.0, 3),
        ("integer", 7.0, 3),
        ("big_int", 2.0**61, 3),
        ("large", 123456.789, 40),
        ("tiny", 1e-18, 40),
        ("lowest", 2.0**-62, 4),
        ("one_ulp", 1 + 2.0**-52, 4),
        ("half_ulp", 0.5 + 2.0**-53, 6),
    ]
    for name, x0, count in xs:
        x = g.r(x0)
        n, done, terms = fm.cf_terms_exact(x, count)
        if fm.cf_terms_mp(x, count) != (n, done, terms):
            msg = f"cf_terms {name}: routes O and S differ"
            raise RuntimeError(msg)
        g.ints("cf_terms", name, [x, count], [n, int(done), *terms])
    for name, args, err in [
        ("nan", [NAN, 5], "InvalidInput:x"),
        ("inf", [INF, 5], "InvalidInput:x"),
        ("no_room", [1.5, 0], "InvalidInput:terms"),
        ("below_range", [1e-30, 5], "NoValue"),
        ("above_range", [2.0**62, 5], "NoValue"),
        ("huge_neg", [-1e30, 5], "NoValue"),
    ]:
        g.error("cf_terms", name, args, err)

    pi_t = [3, 7, 15, 1, 292, 1, 1, 1, 2, 1, 3]
    e_t = [2, 1, 2, 1, 1, 4, 1, 1, 6, 1, 1, 8, 1, 1, 10]
    lists = [
        ("pi", pi_t),
        ("e", e_t),
        ("sqrt2", [1] + [2] * 29),
        ("phi", [1] * 40),
        ("single", [5]),
        ("neg", [-3, 4, 2]),
        ("zero_head", [0, 1, 2, 3]),
        ("big_term", [1, 1000000, 3]),
    ]
    for name, terms in lists:
        ps, qs = fm.convergents_exact(terms)
        for k in range(len(terms)):
            f = fm.cf_fraction(terms[: k + 1])
            if (f.numerator, f.denominator) != (ps[k], qs[k]):
                msg = f"convergents {name}: routes O and S differ"
                raise RuntimeError(msg)
        n = len(terms)
        g.ints("convergents", name, [n, n, *terms], ps + qs)
        o = mp_exact(fm.cf_fraction(terms))
        model = fm.cf_value_model(terms, g.t)
        xv = float(np.float64(float(ps[-1])) / np.float64(float(qs[-1])))
        g.floats("cf_value", name, terms, [(o, model, abs(float(o)), xv)])
    for name, args, err in [
        ("fib_overflow", [100, 100] + [1] * 100, "NoValue"),
        ("big_overflow", [3, 3, 1, 2**40, 2**40], "NoValue"),
        ("empty", [0, 0], "InvalidInput:terms"),
        ("zero_term", [2, 2, 1, 0], "InvalidInput:terms"),
        ("neg_term", [3, 3, 1, 2, -1], "InvalidInput:terms"),
        ("short_p", [1, 2, 1, 2], "InvalidInput:p"),
        ("short_q", [2, 1, 1, 2], "InvalidInput:q"),
    ]:
        g.error("convergents", name, args, err)
    for name, args in [("empty", []), ("zero_term", [1, 0]), ("neg_term", [1, 2, -1])]:
        g.error("cf_value", name, args, "InvalidInput:terms")


# ---------------------------------------------------------------- rational


def gen_rational(g: Gen) -> None:
    """Rows of best_rational and rational_within."""
    pi, e, s2 = math.pi, math.e, math.sqrt(2)
    cases = [
        ("pi_7", pi, 7),
        ("pi_113", pi, 113),
        ("pi_1000", pi, 1000),
        ("pi_100000", pi, 100000),
        ("pi_max", pi, 2**31),
        ("neg_pi_1000", -pi, 1000),
        ("e_1000", e, 1000),
        ("sqrt2_1e6", s2, 10**6),
        ("tie_half", 0.5, 1),
        ("tie_neg", -1.5, 1),
        ("quarter_3", 0.25, 3),
        ("tenth_10", 0.1, 10),
        ("zero", 0.0, 5),
        ("small", 1e-9, 1000),
        ("big", 1e9 + 0.5, 3),
        ("exact", 0.375, 8),
    ]
    for name, x0, n in cases:
        x = g.r(x0)
        o = fm.best_rational_exact(x, n)
        if n <= 20000 and fm.best_rational_brute(x, n) != o:
            msg = f"best_rational {name}: routes O and S differ"
            raise RuntimeError(msg)
        lim = Fraction(x).limit_denominator(n)
        if (lim.numerator, lim.denominator) != o and abs(Fraction(x) - lim) != abs(
            Fraction(x) - Fraction(*o)
        ):
            msg = f"best_rational {name}: route X differs"
            raise RuntimeError(msg)
        g.ints("best_rational", name, [x, n], list(o))
    for name, args, err in [
        ("nan", [NAN, 10], "InvalidInput:x"),
        ("den_zero", [1.5, 0], "InvalidInput:max_den"),
        ("den_big", [1.5, 2**31 + 1], "InvalidInput:max_den"),
        ("above_range", [2.0**30, 10], "NoValue"),
        ("below_range", [1e-10, 10], "NoValue"),
    ]:
        g.error("best_rational", name, args, err)

    within = [
        ("pi_1e-3", pi, 1e-3),
        ("pi_1e-6", pi, 1e-6),
        ("pi_1e-9", pi, 1e-9),
        ("e_1e-7", e, 1e-7),
        ("sqrt2_1e-4", s2, 1e-4),
        ("third", 0.3, 0.05),
        ("tie_int", 2.5, 0.5),
        ("tie_neg", -2.5, 0.5),
        ("zero", 0.0, 0.25),
        ("seven", 7.0, 2.0**-30),
        ("small", 1e-9, 2.0**-30),
        ("wide", 1000.25, 1000.0),
    ]
    for name, x0, tol0 in within:
        x, tol = g.r(x0), g.r(tol0)
        o = fm.rational_within_exact(x, tol)
        if o[1] <= 100000 and fm.rational_within_brute(x, tol) != o:
            msg = f"rational_within {name}: routes O and S differ"
            raise RuntimeError(msg)
        g.ints("rational_within", name, [x, tol], list(o))
    for name, args, err in [
        ("nan", [NAN, 0.1], "InvalidInput:x"),
        ("tol_nan", [1.5, NAN], "InvalidInput:tol"),
        ("tol_zero", [1.5, 0.0], "InvalidInput:tol"),
        ("tol_neg", [1.5, -0.1], "InvalidInput:tol"),
        ("tol_small", [1.5, 2.0**-31], "InvalidInput:tol"),
        ("tol_big", [1.5, 2.0**31], "InvalidInput:tol"),
        ("above_range", [2.0**30, 0.5], "NoValue"),
    ]:
        g.error("rational_within", name, args, err)


# ---------------------------------------------------------------- quadratic


def gen_quadratic(g: Gen) -> None:
    """Rows of sqrt_cf and pell."""
    for n, count in [
        (2, 4),
        (3, 4),
        (7, 4),
        (13, 8),
        (19, 8),
        (23, 4),
        (61, 20),
        (94, 5),
        (109, 20),
        (151, 40),
        (991, 80),
        (1000, 40),
        (4, 3),
        (0, 2),
        (1, 2),
        (2**62 + 1, 3),
        (2**64 - 1, 3),
        (10**18 + 2 * 10**9, 0),
    ]:
        a0, period, terms = fm.sqrt_cf_exact(n, count)
        if n < 10**6 and fm.sqrt_cf_mp(n) != (a0, period, fm.sqrt_cf_exact(n, 10**9)[2]):
            msg = f"sqrt_cf {n}: routes O and S differ"
            raise RuntimeError(msg)
        g.ints("sqrt_cf", f"n{n}", [n, count], [a0, period, *terms])
    for n in [2, 3, 5, 7, 13, 29, 61, 109, 151, 1000, 2**62 + 1, 2**64 - 1]:
        x, y = fm.pell_exact(n)
        if x * x - n * y * y != 1:
            msg = f"pell {n}: not a solution"
            raise RuntimeError(msg)
        if y <= 10**5 and fm.pell_brute(n, y) != (x, y):
            msg = f"pell {n}: routes O and S differ"
            raise RuntimeError(msg)
        g.ints("pell", f"n{n}", [n], [x, y])
    for n in [0, 1, 4, 9, 2**62]:
        g.error("pell", f"square{n}", [n], "InvalidInput:n")
    for n in [991, 661]:
        try:
            fm.pell_exact(n)
        except fm.NoValueError:
            g.error("pell", f"overflow{n}", [n], "NoValue")
        else:
            msg = f"pell {n}: expected an overflow"
            raise RuntimeError(msg)


# ---------------------------------------------------------------- Pade


def series(name: str, count: int) -> list[mpf]:
    """Return Taylor coefficients at 60 digits."""
    if name == "exp":
        return [1 / mpmath.factorial(k) for k in range(count)]
    if name == "log1p":
        return [mpf(0)] + [mpf((-1) ** (k + 1)) / k for k in range(1, count)]
    if name == "atan":
        return [mpf(0) if k % 2 == 0 else mpf((-1) ** (k // 2)) / k for k in range(count)]
    if name == "geom":
        return [mpf(1)] * count
    if name == "sqrt1p":
        return [mpmath.binomial(mpf(1) / 2, k) for k in range(count)]
    if name == "cos":
        return [
            mpf(0) if k % 2 else mpf((-1) ** (k // 2)) / mpmath.factorial(k) for k in range(count)
        ]
    msg = name
    raise ValueError(msg)


def vec_spec(o: list, model: list, x: list | None) -> list[tuple]:
    """Return float row specs of a vector: scale = the largest |o| of the vector."""
    scale = max(abs(float(v)) for v in o) or 1.0
    return [
        (o[i], model[i], scale, None if x is None else float(x[i])) for i in range(len(o))
    ]


def gen_pade(g: Gen) -> None:
    """Rows of pade and pade_eval."""
    cases = [
        ("exp_2_2", "exp", 2, 2),
        ("exp_3_3", "exp", 3, 3),
        ("exp_4_4", "exp", 4, 4),
        ("exp_6_6", "exp", 6, 6),
        ("exp_4_0", "exp", 4, 0),
        ("exp_1_3", "exp", 1, 3),
        ("log1p_2_2", "log1p", 2, 2),
        ("log1p_3_2", "log1p", 3, 2),
        ("atan_3_2", "atan", 3, 2),
        ("geom_0_1", "geom", 0, 1),
        ("sqrt1p_2_2", "sqrt1p", 2, 2),
        ("cos_2_2", "cos", 2, 2),
    ]
    for name, fn, lo, mo in cases:
        c = [g.r(float(v)) for v in series(fn, lo + mo + 1)]
        num_o, den_o = fm.pade_mp(c, lo, mo)
        num_s, den_s = fm.pade_mp_s(c, lo, mo)
        for a, b in zip(num_o + den_o, num_s + den_s, strict=True):
            if abs(a - b) > mpf(10) ** -40 * (1 + abs(a)):
                msg = f"pade {name}: routes O and S differ"
                raise RuntimeError(msg)
        num_m, den_m = fm.pade_model(c, lo, mo, g.t)
        num_x, den_x = fm.pade_scipy(c, lo, mo)
        args = [lo, mo, mo * (mo + 1), *c]
        g.floats("pade", name, args, vec_spec(num_o, num_m, num_x) + vec_spec(den_o, den_m, den_x))
    cos_c = [g.r(float(v)) for v in series("cos", 3)]
    g.error("pade", "cos_1_1", [1, 1, 2, *cos_c], "NoValue")
    g.error("pade", "short_c", [2, 2, 6, 1.0, 1.0, 0.5, 0.25], "InvalidInput:c")
    g.error("pade", "nan_c", [1, 1, 2, 1.0, NAN, 0.5], "InvalidInput:c")
    g.error("pade", "short_work", [1, 1, 1, 1.0, 1.0, 0.5], "InvalidInput:work")

    num_e, den_e = fm.pade_mp([float(v) for v in series("exp", 7)], 3, 3)
    num_l, den_l = fm.pade_mp([float(v) for v in series("log1p", 5)], 2, 2)
    evals = [
        ("exp33_half", num_e, den_e, 0.5),
        ("exp33_one", num_e, den_e, 1.0),
        ("exp33_neg", num_e, den_e, -1.0),
        ("exp33_two", num_e, den_e, 2.0),
        ("exp33_tiny", num_e, den_e, 1e-8),
        ("log22_half", num_l, den_l, 0.5),
        ("log22_three", num_l, den_l, 3.0),
        ("geom_near1", [1.0], [1.0, -1.0], 0.999),
    ]
    for name, num0, den0, x0 in evals:
        num = [g.r(float(v)) for v in num0]
        den = [g.r(float(v)) for v in den0]
        x = g.r(x0)
        xm = mpf(x)
        o = fm.horner([mpf(v) for v in num], xm) / fm.horner([mpf(v) for v in den], xm)
        model = fm.pade_eval_model(num, den, x, g.t)
        xx = float(np.polyval(num[::-1], x) / np.polyval(den[::-1], x))
        args = [len(num) - 1, len(den) - 1, *num, *den, x]
        g.floats("pade_eval", name, args, [(o, model, abs(float(o)), xx)])
    g.error("pade_eval", "pole", [0, 1, 1.0, 1.0, -1.0, 1.0], "NoValue")
    g.error("pade_eval", "nan_x", [0, 1, 1.0, 1.0, -1.0, NAN], "InvalidInput:x")
    g.error("pade_eval", "inf_num", [1, 0, 1.0, INF, 1.0, 0.5], "InvalidInput:num")
    g.error("pade_eval", "nan_den", [0, 1, 1.0, 1.0, NAN, 0.5], "InvalidInput:den")


# ---------------------------------------------------------------- PSLQ and identify


def mpc(name: str) -> mpf:
    """Return a named number at 60 digits."""
    table = {
        "pi": mpmath.pi,
        "e": mpmath.e,
        "ln2": mpmath.log(2),
        "ln3": mpmath.log(3),
        "ln5": mpmath.log(5),
        "ln6": mpmath.log(6),
        "ln7": mpmath.log(7),
        "ln30": mpmath.log(30),
        "ln210": mpmath.log(210),
        "sqrt2": mpmath.sqrt(2),
        "sqrt8": mpmath.sqrt(8),
        "phi": mpmath.phi,
    }
    return +table[name]


def check_relation(xm: list, rel: list[int]) -> None:
    """Route O: the stated relation holds at 60 digits."""
    s = mpmath.fsum(r * v for r, v in zip(rel, xm, strict=True))
    if abs(s) > mpf(10) ** -50 * max(abs(v) for v in xm):
        msg = f"relation {rel} does not hold"
        raise RuntimeError(msg)


def pslq_cases() -> list[tuple]:
    """(name, mp vector, relation or None, max_coeff, max_iter, types)."""
    a = mpmath.sqrt(2) + mpmath.sqrt(3)
    both, f64 = ("f64", "f32"), ("f64",)
    pi = mpc("pi")
    return [
        ("pi_lin", [pi, mpf(1), 2 * pi + 3], [2, 3, -1], 100, 200, both),
        ("logs3", [mpc("ln2"), mpc("ln3"), mpc("ln6")], [1, 1, -1], 100, 200, both),
        ("logs4", [mpc("ln2"), mpc("ln3"), mpc("ln5"), mpc("ln30")], [1, 1, 1, -1], 100, 300, both),
        (
            "logs5",
            [mpc("ln2"), mpc("ln3"), mpc("ln5"), mpc("ln7"), mpc("ln210")],
            [1, 1, 1, 1, -1],
            100,
            400,
            f64,
        ),
        ("phi_powers", [mpf(1), mpc("phi"), mpc("phi") ** 2], [1, 1, -1], 100, 200, both),
        ("sqrt8", [mpc("sqrt2"), mpf(1), mpc("sqrt8")], [2, 0, -1], 100, 200, both),
        ("alg4", [a**k for k in range(5)], [1, 0, -10, 0, 1], 1000, 500, f64),
        ("ints", [mpf(3), mpf(4)], [4, -3], 100, 100, both),
        ("zero_entry", [mpf(1.5), mpf(0), mpf(2)], [0, 1, 0], 10, 0, both),
        ("frac355", [mpf(1), mpf(355) / 113], [355, -113], 1000, 300, f64),
        ("none_sqrt2", [mpf(1), mpc("sqrt2")], None, 100, 1000, both),
        ("none_pi_e", [mpf(1), pi, mpc("e")], None, 50, 1000, both),
        ("no_iter", [pi, mpf(1), 2 * pi + 3], None, 100, 0, both),
    ]


def gen_pslq(g: Gen) -> None:
    """Rows of pslq."""
    tname = "f64" if g.t is np.float64 else "f32"
    for name, xm, rel, cmax, iters, types in pslq_cases():
        if tname not in types:
            continue
        x = [g.r(float(v)) for v in xm]
        if rel is not None:
            check_relation(xm, rel)
            if iters and fm.pslq_mp(xm, cmax) != rel:
                msg = f"pslq {name}: routes O and S differ"
                raise RuntimeError(msg)
        elif iters and fm.pslq_mp(xm, cmax) is not None:
            msg = f"pslq {name}: route S finds a relation"
            raise RuntimeError(msg)
        try:
            got = fm.pslq_model(x, cmax, iters, g.t)[0]
        except fm.NoValueError:
            got = None
        if got != rel:
            msg = f"pslq {name} {tname}: float model gives {got}, route O {rel}"
            raise RuntimeError(msg)
        args = [cmax, iters, *x]
        if rel is None:
            g.error("pslq", name, args, "NoValue")
        else:
            g.ints("pslq", name, args, rel)
    for name, args, err in [
        ("nan", [10, 10, 1.0, NAN], "InvalidInput:x"),
        ("one", [10, 10, 1.0], "InvalidInput:x"),
        ("nine", [10, 10, *[float(k) for k in range(1, 10)]], "InvalidInput:x"),
        ("short_rel", [10, 10, 1.0, 2.0], "InvalidInput:rel"),
        ("coeff_zero", [0, 10, 1.0, 2.0], "InvalidInput:max_coeff"),
    ]:
        g.error("pslq", name, args, err)


def identify_model(
    kind: str, x: float, basis: list[float], limits: tuple[int, int], t: type
) -> list[int]:
    """Float model of find_poly and identify_linear (stub doc of src/identify.rs).

    limits is (max_coeff, max_iter).
    """
    cmax, iters = limits
    if kind == "poly":
        deg = int(basis[0])
        xt = t(x)
        v, p = [t(1)], t(1)
        for _ in range(deg):
            p = p * xt
            v.append(p)
        rel, _ = fm.pslq_model([float(u) for u in v], cmax, iters, t)
        last = next(c for c in reversed(rel) if c != 0)
        return [-c for c in rel] if last < 0 else rel
    rel, _ = fm.pslq_model([x, *basis], cmax, iters, t)
    if rel[0] == 0:
        raise fm.NoValueError
    return rel


def gen_identify(g: Gen) -> None:
    """Rows of find_poly and identify_linear."""
    gen_find_poly(g)
    gen_identify_linear(g)


def gen_find_poly(g: Gen) -> None:
    """Rows of find_poly."""
    tname = "f64" if g.t is np.float64 else "f32"
    both, f64 = ("f64", "f32"), ("f64",)
    a = mpmath.sqrt(2) + mpmath.sqrt(3)
    c7 = 2 * mpmath.cos(2 * mpmath.pi / 7)
    polys = [
        ("sqrt2", mpc("sqrt2"), 2, [-2, 0, 1], 100, both),
        ("phi", mpc("phi"), 2, [-1, -1, 1], 100, both),
        ("cbrt2", mpmath.cbrt(2), 3, [-2, 0, 0, 1], 100, both),
        ("quarter3", mpf(3) / 4, 1, [-3, 4], 100, both),
        ("zero", mpf(0), 2, [0, 1, 0], 100, both),
        ("alg4", a, 4, [1, 0, -10, 0, 1], 1000, f64),
        ("cos7", c7, 3, [-1, -2, 1, 1], 100, f64),
        ("none_pi", mpmath.pi, 2, None, 100, both),
    ]
    for name, xm, deg, rel, cmax, types in polys:
        if tname not in types:
            continue
        x = g.r(float(xm))
        if rel is not None:
            check_relation([xm**k for k in range(deg + 1)], rel)
        try:
            got = identify_model("poly", x, [deg], (cmax, 1000), g.t)
        except fm.NoValueError:
            got = None
        if got != rel:
            msg = f"find_poly {name} {tname}: float model gives {got}, route O {rel}"
            raise RuntimeError(msg)
        args = [cmax, 1000, deg, x]
        if rel is None:
            g.error("find_poly", name, args, "NoValue")
        else:
            g.ints("find_poly", name, args, rel)
    for name, args, err in [
        ("nan", [10, 10, 2, NAN], "InvalidInput:x"),
        ("deg0", [10, 10, 0, 1.5], "InvalidInput:coeffs"),
        ("deg8", [10, 10, 8, 1.5], "InvalidInput:coeffs"),
        ("coeff_zero", [0, 10, 2, 1.5], "InvalidInput:max_coeff"),
        ("overflow", [10, 10, 2, 1e200], "InvalidInput:x"),
    ]:
        g.error("find_poly", name, args, err)


def gen_identify_linear(g: Gen) -> None:
    """Rows of identify_linear."""
    tname = "f64" if g.t is np.float64 else "f32"
    both, f64 = ("f64", "f32"), ("f64",)
    pi = mpmath.pi
    lins = [
        ("pi_lin", (3 + 2 * pi) / 7, [pi, mpf(1)], [7, -2, -3], 100, both),
        ("ln6", mpc("ln6"), [mpc("ln2"), mpc("ln3")], [1, -1, -1], 100, both),
        ("zeta2", mpmath.zeta(2), [pi**2], [6, -1], 100, both),
        ("e_pi", mpmath.e + pi, [mpmath.e, pi], [1, -1, -1], 100, both),
        ("log_sum", mpc("ln30"), [mpc("ln2"), mpc("ln3"), mpc("ln5")], [1, -1, -1, -1], 100, f64),
        ("not_in_x", mpf(1.234), [mpc("ln2"), 2 * mpc("ln2")], None, 100, both),
    ]
    for name, xm, bm, rel, cmax, types in lins:
        if tname not in types:
            continue
        x = g.r(float(xm))
        basis = [g.r(float(v)) for v in bm]
        if rel is not None:
            check_relation([xm, *bm], rel)
        try:
            got = identify_model("lin", x, basis, (cmax, 1000), g.t)
        except fm.NoValueError:
            got = None
        if got != rel:
            msg = f"identify_linear {name} {tname}: float model gives {got}, route O {rel}"
            raise RuntimeError(msg)
        args = [cmax, 1000, len(basis) + 1, x, *basis]
        if rel is None:
            g.error("identify_linear", name, args, "NoValue")
        else:
            g.ints("identify_linear", name, args, rel)
    for name, args, err in [
        ("nan", [10, 10, 2, NAN, 1.0], "InvalidInput:x"),
        ("empty", [10, 10, 1, 1.5], "InvalidInput:basis"),
        ("nan_basis", [10, 10, 2, 1.5, NAN], "InvalidInput:basis"),
        ("eight", [10, 10, 9, 1.5, *[float(k) for k in range(1, 9)]], "InvalidInput:basis"),
        ("short_coeffs", [10, 10, 2, 1.5, 1.0, 2.0], "InvalidInput:coeffs"),
    ]:
        g.error("identify_linear", name, args, err)


# ---------------------------------------------------------------- LLL


# A seeded, repeatable stream for test data; it is not used for any secret.
SEEDED_RNG = random.Random


def lll_cases() -> list[tuple[str, int, list[list[int]]]]:
    """(name, dim, basis rows)."""
    rnd = SEEDED_RNG(20261201)
    out = [
        ("small3", 3, [[1, 1, 1], [-1, 0, 2], [3, 5, 7]]),
        ("gauss2", 2, [[201, 37], [1648, 297]]),
        ("identity4", 4, [[int(i == j) for j in range(4)] for i in range(4)]),
        ("one_vector", 2, [[3, 4]]),
        ("wide2x5", 5, [[1, 2, 3, 4, 5], [2, 3, 5, 7, 11]]),
    ]
    scale = 10**5
    vals = [mpmath.mpf(1), mpmath.pi, mpmath.pi**2]
    out.append(
        (
            "relation_pi",
            4,
            [
                [int(i == j) for j in range(3)] + [int(mpmath.nint(scale * vals[i]))]
                for i in range(3)
            ],
        )
    )
    for n in (4, 6, 8):
        rows = [[rnd.randint(-100, 100) for _ in range(n)] for _ in range(n)]
        out.append((f"random{n}", n, rows))
    rows = [[rnd.randint(-(2**20), 2**20) for _ in range(5)] for _ in range(5)]
    out.append(("random5_big", 5, rows))
    return out


def gen_lll(g: Gen) -> None:
    """Rows of lll_reduce (integer API: the same rows in both files)."""
    for name, dim, rows in lll_cases():
        b_o, sw_o, _ = fm.lll_run(rows, exact=True)
        b_m, sw_m, margin = fm.lll_run(rows, exact=False)
        if (b_o, sw_o) != (b_m, sw_m) or margin < 1e-9:
            msg = f"lll {name}: the f64 model differs or a decision is near a tie ({margin})"
            raise RuntimeError(msg)
        fm.lll_check(rows, b_o)
        flat = [v for r in rows for v in r]
        g.ints("lll_reduce", name, [dim, *flat], [sw_o] + [v for r in b_o for v in r])
    for name, args, err in [
        ("dependent", [2, 1, 2, 2, 4], "NoValue"),
        ("zero_vector", [2, 0, 0, 1, 2], "NoValue"),
        ("dim0", [0, 1, 2], "InvalidInput:dim"),
        ("dim9", [9, *range(9)], "InvalidInput:dim"),
        ("ragged", [2, 1, 2, 3], "InvalidInput:basis"),
        ("empty", [2], "InvalidInput:basis"),
        ("nine_vectors", [1, *range(1, 10)], "InvalidInput:basis"),
        ("entry_big", [2, 2**20 + 1, 0, 0, 1], "InvalidInput:basis"),
    ]:
        g.error("lll_reduce", name, args, err)


# ---------------------------------------------------------------- constants


def gen_constants(g: Gen, table: list[str]) -> None:
    """Rows of constant and constant_dd (and the literal table for the stub doc)."""
    for i, name in enumerate(fm.CONSTANTS):
        o, s = fm.constant_o(name), fm.constant_s(name)
        if abs(o - s) > mpf(10) ** -50 * abs(o):
            msg = f"constant {name}: routes O and S differ"
            raise RuntimeError(msg)
        val = float(o) if g.t is np.float64 else fm.to_f32_exact(o)
        if g.t is np.float32 and val != float(np.float32(mpmath.nstr(o, 50))):
            msg = f"constant {name}: f32 rounding check"
            raise RuntimeError(msg)
        g.floats("constant", name, [i], [(mpf(val), val, 0, None)])
        hi, lo = fm.dd_split(o)
        g.floats("constant_dd", name, [i], [(mpf(hi), hi, 0, None), (mpf(lo), lo, 0, None)])
        if g.t is np.float64:
            f32v = fm.to_f32_exact(o)
            table.append(f"{i:>2} {name:<12} {mpmath.nstr(o, 40)} hi={hi!r} lo={lo!r} f32={f32v!r}")


# ---------------------------------------------------------------- files

SCALES = (
    "# scale: 0 for an exact row (integers, constants); pade: the largest |o| of the numerator "
    "or the denominator vector of the row; cf_value and pade_eval: |o|"
)


def header(g: Gen, date: str) -> list[str]:
    """Return the comment lines of a fixture file."""
    tname = "f64" if g.t is np.float64 else "f32"
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(g.worst.items()) if v)
    eps = "2^-52" if g.t is np.float64 else "2^-23"
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
            f"{platform.python_version()}, mpmath {mpmath.__version__}, numpy {np.__version__}, "
            f"scipy {scipy.__version__}; date {date}"
        ),
        (
            f"# type: {tname}; eps = {eps}; float inputs are rounded to the type before route O; "
            "route O exact (integers, fractions) or mpmath at 60 digits"
        ),
        (
            "# integer row (o is an integer): the result must equal o; float row: "
            "|y - o| <= k * eps * scale; scale 0: y must equal o"
        ),
        SCALES,
        (
            "# k: the smallest power of two >= 4 * (largest error of the float model of the "
            "stated operations, in units of eps * scale), at least 16"
        ),
        f"# largest error of the float model (eps * scale): {worst}",
        "# x: route X (numpy or scipy float64), checked as |y - x| <= k * eps * scale + |x - o|",
    ]


def main() -> None:
    """Write all fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    FIX.mkdir(parents=True, exist_ok=True)
    manifest = ["# sha256 rows path (written by tools/oracle/gen_fixtures.py)"]
    table: list[str] = []
    for t, fname in ((np.float64, "cases.tsv"), (np.float32, "cases_f32.tsv")):
        g = Gen(t)
        gen_contfrac(g)
        gen_rational(g)
        gen_quadratic(g)
        gen_pade(g)
        gen_pslq(g)
        gen_identify(g)
        gen_lll(g)
        gen_constants(g, table)
        lines = header(g, date) + ["\t".join(COLUMNS)] + ["\t".join(r) for r in g.rows]
        path = FIX / fname
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest} {len(g.rows)} tests/fixtures/{fname}")
        counts: dict[str, list[int]] = {}
        for r in g.rows:
            c = counts.setdefault(r[0], [0, 0])
            c[0] += 1
            c[1] += r[4] != "-"
        print(fname, len(g.rows), "rows")
        for k, (n, e) in sorted(counts.items()):
            print(f"  {k}: {n} rows, {e} error rows, worst {g.worst.get(k, 0):.2f}")
    for rel in ("tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"):
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        manifest.append(f"{digest} 0 {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    print("constants (for the stub doc of src/constants.rs):")
    print("\n".join(table))


if __name__ == "__main__":
    main()
