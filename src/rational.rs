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

/// The upper magnitude bound, `2^30`, exactly representable in both float types.
const LIMIT: f64 = 1_073_741_824.0;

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
/// # See also
///
/// - [`rational_within`]: smallest denominator within a tolerance.
/// - [`convergents`](crate::contfrac::convergents): the convergents of a list of terms.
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
/// # See also
///
/// - [`best_rational`]: nearest fraction with a bounded denominator.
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
