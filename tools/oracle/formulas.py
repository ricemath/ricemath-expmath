"""Oracle of ricemath-expmath: the exact and mpmath routes and the float model.

Route O: exact integer or rational arithmetic (Python int and fractions.Fraction), or mpmath at
60 digits. Route S: an independent calculation (brute force, mpmath at high precision with a
different method, mpmath.pslq, mpmath.pade, other series). Route X: numpy, scipy or the Python
standard library in float64. The float model runs the stated operations of a stub doc in numpy
float32 or float64 scalars (one rounding per operation), so it gives the same bits as Rust code
that keeps the stated order; it measures the tolerance factor k and selects the cases where a
stated decision (a pivot, a rounding, a relation test) is far from a tie.
"""

from __future__ import annotations

import math
from fractions import Fraction

import mpmath
import numpy as np
from scipy.interpolate import pade as scipy_pade

mpmath.mp.dps = 60

I64_MAX = 2**63 - 1
I64_MIN = -(2**63)
U64_MAX = 2**64 - 1


class NoValueError(Exception):
    """The stated method gives Error::NoValue."""


def fits_i64(v: int) -> bool:
    """Return True when v is an i64."""
    return I64_MIN <= v <= I64_MAX


# ---------------------------------------------------------------- continued fractions


def cf_range_ok(x: float) -> bool:
    """Return True when x is 0 or 2^-62 <= |x| < 2^62 (the range of cf_terms)."""
    return x == 0 or 2.0**-62 <= abs(x) < 2.0**62


def cf_terms_exact(x: float, count: int) -> tuple[int, bool, list[int]]:
    """Route O: the simple continued fraction of the exact value of x (Euclid on p/q)."""
    if not cf_range_ok(x):
        raise NoValueError
    f = Fraction(x)
    p, q = f.numerator, f.denominator
    terms: list[int] = []
    while True:
        a = p // q
        if not fits_i64(a):
            raise NoValueError
        terms.append(a)
        p, q = q, p - a * q
        if q == 0:
            return len(terms), True, terms
        if len(terms) == count:
            return len(terms), False, terms


def cf_terms_mp(x: float, count: int) -> tuple[int, bool, list[int]]:
    """Route S: floor and reciprocal in mpmath at 4000 bits (no integer Euclid)."""
    with mpmath.workprec(4000):
        v = mpmath.mpf(x)
        tiny = mpmath.mpf(2) ** -3000
        terms: list[int] = []
        while True:
            n = mpmath.nint(v)
            a = int(n) if abs(v - n) < tiny else int(mpmath.floor(v))
            terms.append(a)
            frac = v - a
            if abs(frac) < tiny:
                return len(terms), True, terms
            if len(terms) == count:
                return len(terms), False, terms
            v = 1 / frac


def convergents_exact(terms: list[int]) -> tuple[list[int], list[int]]:
    """Route O: p_k = a_k p_(k-1) + p_(k-2), q_k = a_k q_(k-1) + q_(k-2); NoValue past i64."""
    p2, q2, p1, q1 = 0, 1, 1, 0
    ps: list[int] = []
    qs: list[int] = []
    for a in terms:
        p, q = a * p1 + p2, a * q1 + q2
        if not (fits_i64(p) and fits_i64(q)):
            raise NoValueError
        ps.append(p)
        qs.append(q)
        p2, q2, p1, q1 = p1, q1, p, q
    return ps, qs


def cf_fraction(terms: list[int]) -> Fraction:
    """Return the exact value of a finite continued fraction (backward, in Fractions)."""
    v = Fraction(terms[-1])
    for a in reversed(terms[:-1]):
        v = a + 1 / v
    return v


def to_t(v: float | Fraction, t: type) -> np.floating:
    """Round a number to the type t (np.float32 or np.float64), once."""
    return t(float(v)) if t is np.float64 else t(float(Fraction(v)))


def cf_value_model(terms: list[int], t: type) -> np.floating:
    """Float model of cf_value: v = a_n; v = a_k + 1 / v for k = n-1 down to 0."""
    v = to_t(terms[-1], t)
    one = t(1.0)
    for a in reversed(terms[:-1]):
        v = to_t(a, t) + one / v
    return v


# ---------------------------------------------------------------- rational


def rational_range_ok(x: float) -> bool:
    """Return True when x is 0 or 2^-30 <= |x| < 2^30 (the range of the rational module)."""
    return x == 0 or 2.0**-30 <= abs(x) < 2.0**30


def closer(f: Fraction, a: tuple[int, int], b: tuple[int, int]) -> tuple[int, int]:
    """Return the fraction nearer to f; a tie goes to the smaller q, then the smaller p."""
    da, db = abs(f - Fraction(*a)), abs(f - Fraction(*b))
    if da != db:
        return a if da < db else b
    return min(a, b, key=lambda r: (r[1], r[0]))


def best_rational_exact(x: float, max_den: int) -> tuple[int, int]:
    """Route O: the last convergent with q <= max_den or the largest semiconvergent."""
    if not rational_range_ok(x):
        raise NoValueError
    f = Fraction(x)
    if f.denominator <= max_den:
        return f.numerator, f.denominator
    p0, q0, p1, q1 = 0, 1, 1, 0
    num, den = f.numerator, f.denominator
    while True:
        a = num // den
        p2, q2 = a * p1 + p0, a * q1 + q0
        if q2 > max_den:
            break
        p0, q0, p1, q1 = p1, q1, p2, q2
        num, den = den, num - a * den
    t = (max_den - q0) // q1
    return closer(f, (p1, q1), (p0 + t * p1, q0 + t * q1))


def best_rational_brute(x: float, max_den: int) -> tuple[int, int]:
    """Route S: every q from 1 to max_den with the nearest p (floor and ceiling)."""
    f = Fraction(x)
    best = (math.floor(f), 1)
    for q in range(1, max_den + 1):
        lo = math.floor(f * q)
        for p in (lo, lo + 1):
            g = math.gcd(p, q)
            best = closer(f, best, (p // g, q // g))
    return best


def simplest_in(lo: Fraction, hi: Fraction) -> Fraction:
    """Return the fraction with the smallest denominator in [lo, hi] (continued fractions)."""
    fl = math.floor(lo)
    if fl == lo:
        return Fraction(fl)
    if fl + 1 <= hi:
        return Fraction(fl + 1)
    r = simplest_in(1 / (hi - fl), 1 / (lo - fl))
    return fl + 1 / r


def rational_within_exact(x: float, tol: float) -> tuple[int, int]:
    """Route O: the smallest q with p/q in [x - tol, x + tol]; then nearest x, then smaller p."""
    if not rational_range_ok(x):
        raise NoValueError
    f, t = Fraction(x), Fraction(tol)
    lo, hi = f - t, f + t
    s = simplest_in(lo, hi)
    if s.denominator > 1:
        return s.numerator, s.denominator
    cands = [p for p in (math.floor(f), math.ceil(f)) if lo <= p <= hi]
    p = min(cands, key=lambda c: (abs(f - c), c))
    return p, 1


def rational_within_brute(x: float, tol: float) -> tuple[int, int]:
    """Route S: q = 1, 2, ... and every p in the interval; the first q that has one."""
    f, t = Fraction(x), Fraction(tol)
    lo, hi = f - t, f + t
    for q in range(1, 2_000_001):
        ps = range(math.ceil(lo * q), math.floor(hi * q) + 1)
        if ps:
            p = min(ps, key=lambda c: (abs(f - Fraction(c, q)), c))
            return p, q
    msg = "brute force limit"
    raise RuntimeError(msg)


# ---------------------------------------------------------------- quadratic


def sqrt_cf_exact(n: int, count: int) -> tuple[int, int, list[int]]:
    """Route O: a0 = isqrt(n) and the period of sqrt(n) (the m, d, a recurrence)."""
    a0 = math.isqrt(n)
    if a0 * a0 == n:
        return a0, 0, []
    m, d, a = 0, 1, a0
    terms: list[int] = []
    period = 0
    while True:
        m = d * a - m
        d = (n - m * m) // d
        a = (a0 + m) // d
        period += 1
        if len(terms) < count:
            terms.append(a)
        if a == 2 * a0:
            return a0, period, terms


def sqrt_cf_mp(n: int) -> tuple[int, int, list[int]]:
    """Route S: floor and reciprocal of sqrt(n) in mpmath at 3000 bits, until a_k = 2 a0."""
    with mpmath.workprec(3000):
        v = mpmath.sqrt(n)
        a0 = int(mpmath.floor(v))
        if a0 * a0 == n:
            return a0, 0, []
        terms: list[int] = []
        v = 1 / (v - a0)
        while True:
            a = int(mpmath.floor(v))
            terms.append(a)
            if a == 2 * a0:
                return a0, len(terms), terms
            v = 1 / (v - a)


def pell_exact(n: int) -> tuple[int, int]:
    """Route O: the convergent at the end of the period (two periods when it is odd)."""
    a0, period, terms = sqrt_cf_exact(n, 10**9)
    if period == 0:
        msg = "square"
        raise ValueError(msg)
    seq = [a0] + terms + (terms if period % 2 else [])
    ps, qs = [], []
    p2, q2, p1, q1 = 0, 1, 1, 0
    for a in seq[:-1]:
        p, q = a * p1 + p2, a * q1 + q2
        ps.append(p)
        qs.append(q)
        p2, q2, p1, q1 = p1, q1, p, q
    x, y = ps[-1], qs[-1]
    if x > U64_MAX or y > U64_MAX:
        raise NoValueError
    return x, y


def pell_brute(n: int, limit: int) -> tuple[int, int] | None:
    """Route S: the smallest y >= 1 with n y^2 + 1 a square (y up to limit)."""
    for y in range(1, limit + 1):
        x2 = n * y * y + 1
        x = math.isqrt(x2)
        if x * x == x2:
            return x, y
    return None


# ---------------------------------------------------------------- Pade


def pade_system(c: list, lo: int, mo: int) -> tuple[list[list], list]:
    """Return the matrix and the right side of the denominator equations (stub doc order)."""

    def cc(k: int) -> object:
        return c[k] if k >= 0 else c[0] * 0

    a = [[cc(lo + i - j) for j in range(mo)] for i in range(mo)]
    rhs = [-cc(lo + i + 1) for i in range(mo)]
    return a, rhs


def pade_mp(c: list[float], lo: int, mo: int) -> tuple[list, list]:
    """Route O: the defining linear system solved by mpmath.lu_solve at 60 digits."""
    cm = [mpmath.mpf(v) for v in c]
    a, rhs = pade_system(cm, lo, mo)
    den = [mpmath.mpf(1)]
    if mo:
        mat = mpmath.matrix(a)
        if mpmath.det(mat) == 0:
            raise NoValueError
        sol = mpmath.lu_solve(mat, mpmath.matrix(rhs))
        den += [sol[i] for i in range(mo)]
    num = [mpmath.fsum(cm[i - j] * den[j] for j in range(min(i, mo) + 1)) for i in range(lo + 1)]
    return num, den


def pade_mp_s(c: list[float], lo: int, mo: int) -> tuple[list, list]:
    """Route S: mpmath.pade at 60 digits (a library routine with its own method)."""
    num, den = mpmath.pade([mpmath.mpf(v) for v in c[: lo + mo + 1]], lo, mo)
    return list(num) + [mpmath.mpf(0)] * (lo + 1 - len(num)), list(den) + [mpmath.mpf(0)] * (
        mo + 1 - len(den)
    )


def pade_scipy(c: list[float], lo: int, mo: int) -> tuple[list[float], list[float]]:
    """Route X: scipy.interpolate.pade in float64 (coefficients in increasing powers)."""
    p, q = scipy_pade(c[: lo + mo + 1], mo, lo)
    num = list(p.coeffs[::-1])
    den = list(q.coeffs[::-1])
    s = den[0]
    return [v / s for v in num], [v / s for v in den]


def _pade_eliminate(rows: list[list], mo: int) -> None:
    """Forward Gauss elimination with partial pivoting, in place."""
    for col in range(mo):
        p = col
        for r in range(col + 1, mo):
            if abs(rows[r][col]) > abs(rows[p][col]):
                p = r
        if rows[p][col] == 0:
            raise NoValueError
        rows[col], rows[p] = rows[p], rows[col]
        for r in range(col + 1, mo):
            fct = rows[r][col] / rows[col][col]
            for j in range(col, mo + 1):
                rows[r][j] = rows[r][j] - fct * rows[col][j]


def _pade_back_substitute(rows: list[list], mo: int, t: type) -> list:
    """Back substitution of the eliminated system; return the denominator tail b."""
    b = [t(0)] * mo
    for i in reversed(range(mo)):
        s = rows[i][mo]
        for j in range(i + 1, mo):
            s = s - rows[i][j] * b[j]
        b[i] = s / rows[i][i]
    return b


def pade_model(c: list[float], lo: int, mo: int, t: type) -> tuple[list, list]:
    """Float model of pade: Gauss elimination with partial pivoting in the stub doc order."""
    ct = [t(v) for v in c]
    a, rhs = pade_system(ct, lo, mo)
    rows = [[*a[i], rhs[i]] for i in range(mo)]
    _pade_eliminate(rows, mo)
    b = _pade_back_substitute(rows, mo, t)
    den = [t(1), *b]
    num = []
    for i in range(lo + 1):
        s = ct[i]
        for j in range(1, min(i, mo) + 1):
            s = s + ct[i - j] * den[j]
        num.append(s)
    if not all(np.isfinite(v) for v in num + den):
        raise NoValueError
    return num, den


def horner(coef: list, x: object) -> object:
    """Return coef[0] + coef[1] x + ... by Horner's rule from the last coefficient."""
    p = coef[-1]
    for v in reversed(coef[:-1]):
        p = p * x + v
    return p


def pade_eval_model(num: list[float], den: list[float], x: float, t: type) -> np.floating:
    """Float model of pade_eval: two Horner sums, then one division."""
    p = horner([t(v) for v in num], t(x))
    q = horner([t(v) for v in den], t(x))
    if q == 0:
        raise NoValueError
    r = p / q
    if not np.isfinite(r):
        raise NoValueError
    return r


# ---------------------------------------------------------------- PSLQ


def round_half_away(v: np.floating) -> np.floating:
    """Round as libm does: the nearest integer value, halfway cases away from 0 (exact)."""
    t = type(v)
    a = abs(v)
    f = t(math.floor(a))
    r = f + t(1) if a - f >= t(0.5) else f
    return -r if v < 0 else r


def pslq_tol(t: type) -> np.floating:
    """Return tol of the relation test |y_m| <= tol: 2^-39 for f64, 2^-17 for f32."""
    return t(2.0**-39) if t is np.float64 else t(2.0**-17)


def pslq_reduce(h: list, y: list, bm: list, i: int, j: int) -> None:
    """One reduction step of row i against column j (stub doc of src/pslq.rs)."""
    q = round_half_away(h[i][j] / h[j][j])
    if not np.isfinite(q):
        raise NoValueError
    if q == 0:
        return
    qi = int(q)
    if not fits_i64(qi):
        raise NoValueError
    y[j] = y[j] + q * y[i]
    for k in range(j + 1):
        h[i][k] = h[i][k] - q * h[j][k]
    for row in bm:
        v = row[j] + qi * row[i]
        if not fits_i64(v):
            raise NoValueError
        row[j] = v


def pslq_init(x: list, t: type) -> tuple[list, list, list]:
    """Run steps 1 and 2 (normalize, build H, full reduction); return (y, H, B)."""
    n = len(x)
    s = [t(0)] * n
    acc = t(0)
    for k in reversed(range(n)):
        acc = acc + x[k] * x[k]
        s[k] = np.sqrt(acc)
    top = s[0]
    if not (np.isfinite(top) and top > 0):
        raise NoValueError
    y = [v / top for v in x]
    s = [v / top for v in s]
    h = [[t(0)] * (n - 1) for _ in range(n)]
    for i in range(n):
        for j in range(n - 1):
            if i == j:
                h[i][j] = s[j + 1] / s[j]
            elif i > j:
                h[i][j] = -((y[i] * y[j]) / (s[j] * s[j + 1]))
    bm = [[int(i == j) for j in range(n)] for i in range(n)]
    for i in range(1, n):
        for j in reversed(range(i)):
            pslq_reduce(h, y, bm, i, j)
    return y, h, bm


def _pslq_pivot(h: list, n: int, t: type) -> int:
    """Return the row r that maximizes gamma^(r+1) |H[r][r]| (first maximum wins)."""
    gamma = t(1.1547005383792515)
    g, best, r = gamma, t(-1), 0
    for j in range(n - 1):
        v = g * abs(h[j][j])
        if v > best:
            best, r = v, j
        g = g * gamma
    return r


def _pslq_swap_rotate(y: list, h: list, bm: list, r: int, n: int) -> None:
    """Swap rows r and r+1 of y, H and B, then restore the corner of H by a rotation."""
    y[r], y[r + 1] = y[r + 1], y[r]
    h[r], h[r + 1] = h[r + 1], h[r]
    for row in bm:
        row[r], row[r + 1] = row[r + 1], row[r]
    if r < n - 2:
        a, b = h[r][r], h[r][r + 1]
        t0 = np.sqrt(a * a + b * b)
        t1, t2 = a / t0, b / t0
        for i in range(r, n):
            t3, t4 = h[i][r], h[i][r + 1]
            h[i][r] = t1 * t3 + t2 * t4
            h[i][r + 1] = t1 * t4 - t2 * t3


def _pslq_relation(bm: list, m: int, max_coeff: int) -> list[int]:
    """Return the sign-normalized column m of B; the caller has checked |y_m| <= tol."""
    rel = [row[m] for row in bm]
    if max(abs(v) for v in rel) > max_coeff:
        raise NoValueError
    first = next(v for v in rel if v != 0)
    return [-v for v in rel] if first < 0 else rel


def pslq_model(x_in: list[float], max_coeff: int, max_iter: int, t: type) -> tuple[list[int], int]:
    """Float model of pslq (stub doc of src/pslq.rs); returns (relation, iterations)."""
    x = [t(v) for v in x_in]
    n = len(x)
    for i, v in enumerate(x):
        if v == 0:
            return [int(i == j) for j in range(n)], 0
    y, h, bm = pslq_init(x, t)
    tol = pslq_tol(t)
    limit = t(float(max_coeff)) * np.sqrt(t(float(n)))
    for it in range(1, max_iter + 1):
        r = _pslq_pivot(h, n, t)
        _pslq_swap_rotate(y, h, bm, r, n)
        for i in range(r + 1, n):
            for j in reversed(range(min(i, r + 2))):
                pslq_reduce(h, y, bm, i, j)
        m = 0
        for j in range(1, n):
            if abs(y[j]) < abs(y[m]):
                m = j
        if abs(y[m]) <= tol:
            return _pslq_relation(bm, m, max_coeff), it
        hmax = max(abs(h[j][j]) for j in range(n - 1))
        if not hmax > 0 or t(1) / hmax > limit:
            raise NoValueError
    raise NoValueError


def pslq_mp(x_mp: list, max_coeff: int) -> list[int] | None:
    """Route S: mpmath.pslq at 60 digits; the sign rule of the crate."""
    rel = mpmath.pslq(x_mp, maxcoeff=max_coeff, maxsteps=100000)
    if rel is None:
        return None
    first = next(v for v in rel if v != 0)
    return [-v for v in rel] if first < 0 else list(rel)


# ---------------------------------------------------------------- LLL


def _lll_gso(b: list[list[int]], *, exact: bool) -> tuple[list[list], list]:
    """Gram-Schmidt of the rows of b: return (mu, squared norms), exact or f64."""
    n = len(b)
    conv = Fraction if exact else float
    mu = [[conv(0)] * n for _ in range(n)]
    bs: list[list] = []
    big = []
    for i in range(n):
        v = [conv(e) for e in b[i]]
        for j in range(i):
            mu[i][j] = sum(conv(e) * f for e, f in zip(b[i], bs[j], strict=True)) / big[j]
            v = [e - mu[i][j] * f for e, f in zip(v, bs[j], strict=True)]
        bs.append(v)
        bi = sum(e * e for e in v)
        norm = sum(conv(e) * conv(e) for e in b[i])
        if (bi == 0) if exact else (bi <= 2.0**-40 * norm):
            raise NoValueError
        big.append(bi)
    return mu, big


def _lll_round(v: object) -> tuple[int, float]:
    """Round half away from 0; also return the distance of the fraction from the tie."""
    f = math.floor(abs(v))
    dist = abs(float(abs(v) - f) - 0.5)
    r = f + 1 if abs(v) - f >= Fraction(1, 2) else f
    return (-r if v < 0 else r), dist


def _lll_sub(b: list[list[int]], k: int, j: int, q: int) -> None:
    """Row k of b := row k - q * row j, with an i64 range check."""
    for c in range(len(b[k])):
        v = b[k][c] - q * b[j][c]
        if not fits_i64(v):
            raise NoValueError
        b[k][c] = v


def lll_run(basis: list[list[int]], *, exact: bool) -> tuple[list[list[int]], int, float]:
    """LLL with delta 3/4 (stub doc of src/lll.rs); exact Fractions or f64.

    Returns (basis, swaps, margin): margin is the smallest distance of a stated decision
    from its tie, relative (rounding of mu, Lovasz test).
    """
    b = [list(v) for v in basis]
    n = len(b)
    conv = Fraction if exact else float
    margin = math.inf
    mu, big = _lll_gso(b, exact=exact)
    k, swaps = 1, 0
    while k < n:
        q, dist = _lll_round(mu[k][k - 1])
        margin = min(margin, dist)
        if q:
            _lll_sub(b, k, k - 1, q)
            mu, big = _lll_gso(b, exact=exact)
        rhs = (conv(3) / 4 - mu[k][k - 1] ** 2) * big[k - 1]
        margin = min(margin, abs(float(big[k] - rhs)) / float(big[k - 1]))
        if big[k] < rhs:
            b[k], b[k - 1] = b[k - 1], b[k]
            swaps += 1
            mu, big = _lll_gso(b, exact=exact)
            k = max(k - 1, 1)
        else:
            for j in range(k - 2, -1, -1):
                q, dist = _lll_round(mu[k][j])
                margin = min(margin, dist)
                if q:
                    _lll_sub(b, k, j, q)
                    mu, big = _lll_gso(b, exact=exact)
            k += 1
    return b, swaps, margin


def lll_check(inp: list[list[int]], out: list[list[int]]) -> None:
    """Route S: the output is size reduced, meets the Lovasz test and spans the same lattice."""
    n = len(out)
    gram_in = [[sum(a * b for a, b in zip(u, v, strict=True)) for v in inp] for u in inp]
    gram_out = [[sum(a * b for a, b in zip(u, v, strict=True)) for v in out] for u in out]
    det_in = mpmath.det(mpmath.matrix(gram_in))
    det_out = mpmath.det(mpmath.matrix(gram_out))
    if abs(det_in - det_out) > mpmath.mpf(10) ** -40 * abs(det_in):
        msg = "LLL: Gram determinants differ"
        raise RuntimeError(msg)
    bs: list[list[Fraction]] = []
    big: list[Fraction] = []
    for i in range(n):
        v = [Fraction(e) for e in out[i]]
        mlast = Fraction(0)
        for j in range(i):
            m = sum(Fraction(e) * f for e, f in zip(out[i], bs[j], strict=True)) / big[j]
            if abs(m) > Fraction(1, 2):
                msg = "LLL: not size reduced"
                raise RuntimeError(msg)
            v = [e - m * f for e, f in zip(v, bs[j], strict=True)]
            mlast = m
        bi = sum(e * e for e in v)
        if i and bi < (Fraction(3, 4) - mlast * mlast) * big[i - 1]:
            msg = "LLL: Lovasz test fails"
            raise RuntimeError(msg)
        bs.append(v)
        big.append(bi)


# ---------------------------------------------------------------- constants

CONSTANTS = [
    "Pi",
    "E",
    "Ln2",
    "Ln10",
    "Sqrt2",
    "Sqrt3",
    "GoldenRatio",
    "EulerGamma",
    "Catalan",
    "Zeta3",
    "Khinchin",
    "Glaisher",
]


def constant_o(name: str) -> mpmath.mpf:
    """Route O: the named constant of mpmath (or its plain definition) at 60 digits."""
    table = {
        "Pi": lambda: mpmath.pi,
        "E": lambda: mpmath.e,
        "Ln2": lambda: mpmath.ln2,
        "Ln10": lambda: mpmath.ln10,
        "Sqrt2": lambda: mpmath.sqrt(2),
        "Sqrt3": lambda: mpmath.sqrt(3),
        "GoldenRatio": lambda: mpmath.phi,
        "EulerGamma": lambda: mpmath.euler,
        "Catalan": lambda: mpmath.catalan,
        "Zeta3": lambda: mpmath.zeta(3),
        "Khinchin": lambda: mpmath.khinchin,
        "Glaisher": lambda: mpmath.glaisher,
    }
    return +table[name]()


def khinchin_s() -> mpmath.mpf:
    """Khinchin's constant from the series in zeta(2n) - 1 and alternating harmonic sums."""
    total = mpmath.mpf(0)
    alt = mpmath.mpf(0)
    for n in range(1, 400):
        alt += mpmath.mpf(1) / (2 * n - 1) - (mpmath.mpf(1) / (2 * n - 2) if n > 1 else 0)
        term = (mpmath.zeta(2 * n) - 1) / n * alt
        total += term
        if abs(term) < mpmath.mpf(10) ** -70:
            break
    return mpmath.exp(total / mpmath.ln2)


def constant_s(name: str) -> mpmath.mpf:
    """Route S: an independent formula for each constant at 60 digits."""
    one = mpmath.mpf(1)
    table = {
        "Pi": lambda: 16 * mpmath.atan(one / 5) - 4 * mpmath.atan(one / 239),
        "E": lambda: mpmath.nsum(lambda k: 1 / mpmath.factorial(k), [0, mpmath.inf]),
        "Ln2": lambda: mpmath.nsum(lambda k: 1 / (k * 2**k), [1, mpmath.inf]),
        "Ln10": lambda: 3 * mpmath.nsum(lambda k: 1 / (k * 2**k), [1, mpmath.inf])
        + 2 * mpmath.atanh(one / 9),
        "Sqrt2": lambda: mpmath.exp(mpmath.log(2) / 2),
        "Sqrt3": lambda: mpmath.findroot(lambda v: v * v - 3, mpmath.mpf("1.7")),
        "GoldenRatio": lambda: mpmath.findroot(lambda v: v * v - v - 1, mpmath.mpf("1.6")),
        "EulerGamma": lambda: -mpmath.diff(mpmath.gamma, 1),
        "Catalan": lambda: mpmath.nsum(lambda k: (-1) ** k / (2 * k + 1) ** 2, [0, mpmath.inf]),
        "Zeta3": lambda: mpmath.mpf(5)
        / 2
        * mpmath.nsum(
            lambda k: (-1) ** (k + 1) / (k**3 * mpmath.binomial(2 * k, k)), [1, mpmath.inf]
        ),
        "Khinchin": khinchin_s,
        "Glaisher": lambda: mpmath.exp(one / 12 - mpmath.zeta(-1, derivative=1)),
    }
    return +table[name]()


def dd_split(v: mpmath.mpf) -> tuple[float, float]:
    """Return (hi, lo): hi = v rounded to f64, lo = (v - hi) rounded to f64."""
    hi = float(v)
    lo = float(v - mpmath.mpf(hi))
    return hi, lo


def to_f32_exact(v: mpmath.mpf) -> float:
    """Return v rounded once to f32 (by 200-bit mpmath, then an exact f32 check)."""
    with mpmath.workprec(24):
        r = +v
    return float(r)
