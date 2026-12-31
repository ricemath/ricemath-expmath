//! Best rational approximations of a binary float: the nearest fraction with a bounded
//! denominator, and the fraction with the smallest denominator within a tolerance.
//!
//! The spec file holds the formula, input rules, citations and validation routes.
//!
//! ```text
//! pub fn best_rational<T: Float>(x: T, max_den: u32) -> Result<(i64, u32), Error>
//! pub fn rational_within<T: Float>(x: T, tol: T) -> Result<(i64, u32), Error>
//! ```
//!
//! Both give `(p, q)` with `q >= 1` and `gcd(p, q) = 1` (0 is `(0, 1)`), and work on the exact
//! value of `x`: `x = m / 2^s` from `crate::contfrac::binary_fraction(x.to_f64())` (seed,
//! crate-internal). With the ranges below every product of the method fits `i128`.
//!
//! Inputs, checked first in this order (the errors of `crate::error`):
//! - `best_rational`: `x` finite (`invalid("x", ..)`); `1 <= max_den <= 2^31`
//!   (`invalid("max_den", ..)`); then `x == 0` or `2^-30 <= |x| < 2^30`, else
//!   `no_value(..)`.
//! - `rational_within`: `x` finite (`"x"`); `tol` finite and `2^-30 <= tol <= 2^30`
//!   (`"tol"`); then the range of `x` as above (`NoValue`).
//!
//! Method (design point E6 of `PLAN.md`; exact integer arithmetic, so any correct order gives
//! the fixture values):
//!
//! 1. `best_rational`: if `2^s <= max_den` the result is `(m, 2^s)`. Else run the Euclid
//!    algorithm on `(m, 2^s)` (as `cf_terms` does) and form the convergents `p_k / q_k`
//!    (`p_(-1) / q_(-1) = 1 / 0`, `p_(-2) / q_(-2) = 0 / 1`) while `q_k <= max_den`. Let
//!    `p1 / q1` be the last convergent with `q1 <= max_den` and `p0 / q0` the one before it;
//!    `t = (max_den - q0) / q1` (integer division); the semiconvergent is
//!    `(p0 + t p1) / (q0 + t q1)`. The result is the one of the two nearer to `x`: compare
//!    `|m q - p 2^s| * q'` with `|m q' - p' 2^s| * q` in `i128`. A tie goes to the smaller `q`,
//!    then to the smaller `p`.
//! 2. `rational_within`: `lo = x - tol` and `hi = x + tol` as exact fractions over the common
//!    denominator `2^S` (`S` the larger of the two exponents `s`). The fraction with the
//!    smallest denominator in the closed interval `[lo, hi]`: with `f = floor(lo)`, it is `f`
//!    when `lo == f`, else `f + 1` when `f + 1 <= hi`, else `f + 1 / r` where `r` is the
//!    fraction with the smallest denominator in `[1 / (hi - f), 1 / (lo - f)]` (write it as a
//!    loop on `(numerator, denominator)` pairs in `i128` that builds the continued fraction of
//!    the result, then its value by the convergent recurrence). Only for denominator 1 can the
//!    interval hold more than one candidate: then the integer nearest to `x`, a tie to the
//!    smaller.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv` (f32: `x` and `tol` are f32
//! values). `best_rational`: `args` = `x, max_den`; `rational_within`: `args` = `x, tol`. The
//! result vector of both is `[p, q]` as integers (exact rows).

use crate::contfrac::binary_fraction;
use crate::error::{Error, check_finite, invalid, no_value};
use crate::float::Float;

type Fraction = (i64, u32);
type FareyPair = (Fraction, Fraction);

/// Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence
/// contains all reduced fractions with a bottom number at most n.
///
/// Left and right neighbors of reduced `p / q` among fractions with denominator at most `n`.
///
/// # Usage
///
/// Use to find the adjacent fractions in a Farey sequence of order `n`. The input must be
/// reduced and `n` must be at least `q`.
///
/// # Errors
/// Checks `q`, `p`, then `n` in that order. Invalid arguments return `InvalidInput`.
///
/// # Examples
/// ```
/// use ricemath_expmath::rational::farey_neighbors;
/// assert_eq!(farey_neighbors(2, 5, 10), Ok(((3, 8), (3, 7))));
/// ```
///
/// # How it fits
///
/// [`simplest_between`] finds the simplest fraction in a range. [`best_rational`] finds the closest
/// fraction to a float. Method: [Farey sequence](https://en.wikipedia.org/wiki/Farey_sequence).
///
/// # See also
///
/// - [`simplest_between`]: the simplest fraction strictly inside an interval.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/rational.md#farey_neighbors`
pub fn farey_neighbors(p: i64, q: u32, n: u32) -> Result<FareyPair, Error> {
    if q == 0 {
        return Err(invalid("q", "must be positive"));
    }
    if p.unsigned_abs() > (1_u64 << 31) || gcd(i128::from(p), i128::from(q)) != 1 {
        return Err(invalid(
            "p",
            "must be reduced and have magnitude at most 2^31",
        ));
    }
    if n < q || n > (1 << 31) {
        return Err(invalid("n", "must be in q..=2^31"));
    }
    let (a, b) = bezout_left(p, q);
    let t = (i128::from(n) - b) / i128::from(q);
    let left = output(a + t * i128::from(p), b + t * i128::from(q))?;
    let (c, d) = bezout_right(p, q);
    let t = (i128::from(n) - d) / i128::from(q);
    let right = output(c + t * i128::from(p), d + t * i128::from(q))?;
    Ok((left, right))
}

/// Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it
/// to choose a simple value inside an open interval.
///
/// Simplest reduced fraction strictly between two fractions; minimizes denominator.
/// For an interval containing integers, chooses integer nearest zero.
///
/// # Usage
///
/// Use to find the fraction with the smallest denominator strictly between ordered endpoints.
/// If an integer is inside the interval, the integer nearest zero is returned.
///
/// # Errors
/// Checks denominators, numerator ranges, then interval order as documented by argument names.
///
/// # Examples
/// ```
/// use ricemath_expmath::rational::simplest_between;
/// assert_eq!(simplest_between(1, 3, 1, 2), Ok((2, 5)));
/// ```
///
/// # How it fits
///
/// [`rational_within`] does the same for a range around a float. [`farey_neighbors`] gives the
/// fractions next to a given fraction. Method: [Continued
/// fraction](https://en.wikipedia.org/wiki/Continued_fraction).
///
/// # See also
///
/// - [`farey_neighbors`]: adjacent fractions around a reduced fraction.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/rational.md#simplest_between`
pub fn simplest_between(p1: i64, q1: u32, p2: i64, q2: u32) -> Result<(i64, u32), Error> {
    if q1 == 0 {
        return Err(invalid("q1", "must be positive"));
    }
    if q2 == 0 {
        return Err(invalid("q2", "must be positive"));
    }
    if p1.unsigned_abs() > (1_u64 << 31) {
        return Err(invalid("p1", "magnitude must be at most 2^31"));
    }
    if p2.unsigned_abs() > (1_u64 << 31)
        || i128::from(p1) * i128::from(q2) >= i128::from(p2) * i128::from(q1)
    {
        return Err(invalid(
            "p2",
            "must define a larger endpoint and magnitude at most 2^31",
        ));
    }
    let q1 = i128::from(q1);
    let q2 = i128::from(q2);
    let p1 = i128::from(p1);
    let p2 = i128::from(p2);
    simplest_between_cf(p1, q1, p2, q2)
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    while b != 0 {
        (a, b) = (b, a.rem_euclid(b));
    }
    a
}

fn bezout_left(p: i64, q: u32) -> (i128, i128) {
    let (mut old_r, mut r) = (i128::from(p), i128::from(q));
    let (mut old_s, mut s) = (1_i128, 0_i128);
    let (mut old_t, mut t) = (0_i128, 1_i128);
    while r != 0 {
        let k = old_r.div_euclid(r);
        (old_r, r) = (r, old_r - k * r);
        (old_s, s) = (s, old_s - k * s);
        (old_t, t) = (t, old_t - k * t);
    }
    let sign = if old_r < 0 { -1 } else { 1 };
    let b = (old_s * sign).rem_euclid(i128::from(q));
    let b = if b == 0 { i128::from(q) } else { b };
    let a = (i128::from(p) * b - 1) / i128::from(q);
    (a, b)
}

fn bezout_right(p: i64, q: u32) -> (i128, i128) {
    // Obtain q*c - p*d = 1 by applying left-neighbor construction to -p/q.
    let (a, b) = bezout_left(-p, q);
    (-a, b)
}

/// The upper magnitude bound, `2^30`, exactly representable in both float types.
const LIMIT: f64 = 1_073_741_824.0;

/// Finds the fraction that is closest to a number when the bottom of the fraction may not be too
/// big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest
/// bottom number that you accept.
///
/// The reduced fraction `p / q` nearest to the exact binary value of `x`, with
/// `1 <= q <= max_den`. Ties choose the smaller denominator, then numerator.
///
/// # Usage
///
/// Use for the nearest fraction with a bounded denominator; [`rational_within`] takes a tolerance.
/// Inputs: `x` finite, 0 or `2^-30 <= |x| < 2^30`; `1 <= max_den <= 2^31`.
/// The exact binary value is used: an `f32` input differs from the `f64` of the same decimal.
/// Common mistakes: passing a tolerance as `max_den`; a tiny nonzero `x` below `2^-30`.
///
/// # Errors
///
/// Checks, in order: nonfinite `x` (`InvalidInput`, `"x"`); `max_den` outside
/// `1..=2^31` (`InvalidInput`, `"max_den"`); nonzero `x` outside
/// `2^-30 <= |x| < 2^30` (`NoValue`).
///
/// # Examples
///
/// ```
/// use ricemath_expmath::best_rational;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     assert_eq!(best_rational(core::f64::consts::PI, 113)?, (355, 113));
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Use [`rational_within`] when you know an error limit instead of a denominator limit.
/// [`cf_terms`](crate::contfrac::cf_terms) and [`convergents`](crate::contfrac::convergents) show
/// the steps in the middle. [`farey_neighbors`] lists the fractions next to a result. Method:
/// [Diophantine approximation](https://en.wikipedia.org/wiki/Diophantine_approximation).
///
/// # See also
///
/// - [`rational_within`]: smallest denominator within a tolerance.
/// - [`convergents`](crate::contfrac::convergents): the convergents of a list of terms.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/rational.md#best_rational`
pub fn best_rational<T: Float>(x: T, max_den: u32) -> Result<(i64, u32), Error> {
    check_finite("x", x)?;
    if !(1..=1 << 31).contains(&max_den) {
        return Err(invalid("max_den", "must be in 1..=2^31"));
    }
    let (m, s) = exact_x(x)?;
    let d = 1_i128 << s;
    let bound = i128::from(max_den);
    if d <= bound {
        return output(m, d);
    }
    let (mut n, mut r) = (m, d);
    let (mut p0, mut q0, mut p1, mut q1) = (0, 1, 1, 0);
    loop {
        let a = n.div_euclid(r);
        let (p2, q2) = (a * p1 + p0, a * q1 + q0);
        if q2 > bound {
            break;
        }
        (p0, q0, p1, q1) = (p1, q1, p2, q2);
        (n, r) = (r, n.rem_euclid(r));
    }
    let t = (bound - q0) / q1;
    let (p, q) = (p0 + t * p1, q0 + t * q1);
    let left = (m * q - p * d).abs() * q1;
    let right = (m * q1 - p1 * d).abs() * q;
    if left < right || (left == right && (q, p) < (q1, p1)) {
        output(p, q)
    } else {
        output(p1, q1)
    }
}

/// Finds the fraction with the smallest bottom number that is still close enough to a number. Use
/// it when you know how much error you accept, and you want the simplest fraction.
///
/// The reduced fraction with the smallest denominator in the exact closed
/// interval `[x - tol, x + tol]`. For denominator one, choose the integer
/// nearest `x`, breaking a tie toward the smaller integer.
///
/// # Usage
///
/// Use for the simplest fraction within `tol` of `x`; [`best_rational`] bounds the denominator.
/// Inputs: `x` finite, 0 or `2^-30 <= |x| < 2^30`; `tol` in `[2^-30, 2^30]`.
/// `tol` is an absolute distance in the units of `x`, not a relative error or a digit count.
/// With `f32`, `x` and `tol` are taken as their exact `f32` values.
/// Common mistake: `tol = 0.0`, which is invalid.
///
/// # Errors
///
/// Checks, in order: nonfinite `x` (`InvalidInput`, `"x"`); nonfinite `tol` or
/// `tol` outside `[2^-30, 2^30]` (`InvalidInput`, `"tol"`); nonzero `x` outside
/// `2^-30 <= |x| < 2^30` (`NoValue`).
///
/// # Examples
///
/// ```
/// use ricemath_expmath::rational_within;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     assert_eq!(rational_within(core::f64::consts::PI, 0.002)?, (22, 7));
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Use [`best_rational`] when you limit the denominator instead. [`simplest_between`] does the same
/// job for a range between two fractions. Method: [Continued
/// fraction](https://en.wikipedia.org/wiki/Continued_fraction).
///
/// # See also
///
/// - [`best_rational`]: nearest fraction with a bounded denominator.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/rational.md#rational_within`
pub fn rational_within<T: Float>(x: T, tol: T) -> Result<(i64, u32), Error> {
    check_finite("x", x)?;
    check_finite("tol", tol)?;
    if !(1.0 / LIMIT..=LIMIT).contains(&tol.to_f64()) {
        return Err(invalid("tol", "must be in [2^-30, 2^30]"));
    }
    let (m, s) = exact_x(x)?;
    let (t, ts) =
        binary_fraction(tol.to_f64()).ok_or_else(|| no_value("tol has no exact i128 fraction"))?;
    let common = s.max(ts);
    let d = 1_i128 << common;
    let center = m * (1_i128 << (common - s));
    let radius = t * (1_i128 << (common - ts));
    let (lo, hi) = (center - radius, center + radius);
    let ceil_lo = -(-lo).div_euclid(d);
    let floor_hi = hi.div_euclid(d);
    if ceil_lo <= floor_hi {
        let f = center.div_euclid(d);
        let nearest = f + i128::from(2 * center.rem_euclid(d) > d);
        return output(nearest.clamp(ceil_lo, floor_hi), 1);
    }
    simplest(lo, d, hi, d)
}

/// Checks the magnitude range and decomposes the exact binary input.
fn exact_x<T: Float>(x: T) -> Result<(i128, u32), Error> {
    let v = x.to_f64();
    let a = v.abs();
    if a > 0.0 && !(1.0 / LIMIT..LIMIT).contains(&a) {
        return Err(no_value("x is outside the range 2^-30 <= |x| < 2^30"));
    }
    binary_fraction(v).ok_or_else(|| no_value("x has no exact i128 fraction"))
}

/// Descends by floor and reciprocal, accumulating the convergent recurrence.
fn simplest(mut lo: i128, mut ld: i128, mut hi: i128, mut hd: i128) -> Result<(i64, u32), Error> {
    let (mut p0, mut q0, mut p1, mut q1) = (0, 1, 1, 0);
    loop {
        let f = lo.div_euclid(ld);
        let remainder = lo.rem_euclid(ld);
        let terminal = if remainder == 0 {
            Some(f)
        } else if f < hi.div_euclid(hd) {
            Some(f + 1)
        } else {
            None
        };
        if let Some(a) = terminal {
            return output(a * p1 + p0, a * q1 + q0);
        }
        (p0, q0, p1, q1) = (p1, q1, f * p1 + p0, f * q1 + q0);
        (lo, ld, hi, hd) = (hd, hi - f * hd, ld, remainder);
    }
}

/// Converts an exact result to the public integer types.
fn output(p: i128, q: i128) -> Result<(i64, u32), Error> {
    Ok((
        i64::try_from(p).map_err(|_| no_value("numerator is outside i64"))?,
        u32::try_from(q).map_err(|_| no_value("denominator is outside u32"))?,
    ))
}

fn simplest_between_cf(lo: i128, ld: i128, hi: i128, hd: i128) -> Result<(i64, u32), Error> {
    if hi <= 0 {
        let value = simplest_between_cf(-hi, hd, -lo, ld)?;
        return output(-i128::from(value.0), i128::from(value.1));
    }
    let first_integer = lo.div_euclid(ld) + 1;
    let last_integer = hi.div_euclid(hd) - i128::from(hi.rem_euclid(hd) == 0);
    if first_integer <= last_integer {
        let integer = if first_integer <= 0 && last_integer >= 0 {
            0
        } else if last_integer < 0 {
            last_integer
        } else {
            first_integer
        };
        return output(integer, 1);
    }
    simplest_positive_open(lo, ld, hi, hd)
}

fn simplest_positive_open(lo: i128, ld: i128, hi: i128, hd: i128) -> Result<(i64, u32), Error> {
    if hd == 0 {
        return output(lo.div_euclid(ld) + 1, 1);
    }
    let lf = lo.div_euclid(ld);
    let hf = hi.div_euclid(hd);
    let first_integer = lf + 1;
    let last_integer = hf - i128::from(hi.rem_euclid(hd) == 0);
    if first_integer <= last_integer {
        return output(first_integer, 1);
    }
    let upper_remainder = hi - lf * hd;
    let lower_remainder = lo - lf * ld;
    let reciprocal_lower = (hd, upper_remainder);
    let reciprocal_upper = if lower_remainder == 0 {
        (1, 0)
    } else {
        (ld, lower_remainder)
    };
    let inner = simplest_positive_open(
        reciprocal_lower.0,
        reciprocal_lower.1,
        reciprocal_upper.0,
        reciprocal_upper.1,
    )?;
    output(
        lf * i128::from(inner.0) + i128::from(inner.1),
        i128::from(inner.0),
    )
}

#[rustfmt::skip]
#[path = "generated/rational.rs"]
mod forms;
pub use forms::*;
