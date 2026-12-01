//! Quadratic irrationals: the periodic continued fraction of `sqrt(n)` and the fundamental
//! solution of the Pell equation `x^2 - n y^2 = 1`.
//!
//! Inputs: `sqrt_cf` accepts every `n` (no error; `n = 0` gives `(0, 0)`). `pell`: `n` a
//! perfect square (0, 1, 4, ...) gives `invalid("n", ..)`.
//!
//! Method (design point E7 of `PLAN.md`; exact integer arithmetic):
//!
//! 1. `sqrt_cf`: `a0 = n.isqrt()`; when `a0 * a0 == n` return `(a0, 0)` and write nothing.
//!    Else, in `u128`: `m = 0`, `d = 1`, `a = a0`; repeat `m = d a - m`, `d = (n - m m) / d`,
//!    `a = (a0 + m) / d`; write `a` to `terms[k]` when `k < terms.len()`; `k += 1`; stop after
//!    the term `a == 2 a0`. Returns `(a0, period)` with `period = k`; the first
//!    `min(period, terms.len())` slots hold `a_1, a_2, ...` of `sqrt(n) = [a0; a1, a2, ...]`.
//!    Every value fits `u64` for every `u64` input (`m < sqrt(n)`, `d <= 2 sqrt(n)`).
//! 2. `pell`: with the period `a_1 .. a_r` of `sqrt(n)` (run the recurrence again, no slice
//!    needed), the solution is the convergent `p / q` of `[a0; a1, ..., a_(r-1)]` when `r` is
//!    even and of `[a0; a1, ..., a_r, a1, ..., a_(r-1)]` (the period twice, without the
//!    last term) when `r` is odd. Compute the convergents in `u128` with checked arithmetic;
//!    a result above `u64::MAX` (or a `u128` overflow on the way) gives `no_value(..)`.
//!    Returns `(x, y) = (p, q)`.
//!
//! Fixture rows (both files hold the same rows: the functions have no float type):
//! `sqrt_cf`: `args` = `n, slots`; result vector `[a0, period, a_1, ..., a_min(period, slots)]`.
//! `pell`: `args` = `n`; result vector `[x, y]`. All rows are exact integer rows.

use crate::error::{Error, invalid, no_value};

/// The periodic continued fraction `sqrt(n) = [a0; a1, a2, ...]`.
///
/// Accepts every `u64` and returns `(a0, period)`, where `a0 = floor(sqrt(n))`.
/// Writes the first `min(period, terms.len())` terms of one period into `terms`.
/// The period length is returned even for an empty or short slice. Squares, including
/// zero, have period zero and leave the slice unchanged. Unused slots are unchanged.
///
/// # Usage
///
/// Use for the exact periodic expansion of `sqrt(n)`. For the finite expansion of a float use
/// [`cf_terms`](crate::contfrac::cf_terms).
/// Inputs: any `u64` `n`; `terms` of any length, also empty. Integer only: no float type.
/// Common mistakes: reading `period` slots from a shorter slice; expecting `a0` in `terms`.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::sqrt_cf;
///
/// let mut terms = [0; 4];
/// assert_eq!(sqrt_cf(7, &mut terms), (2, 4)); // sqrt(7) = [2; 1, 1, 1, 4, ...]
/// assert_eq!(terms, [1, 1, 1, 4]);
/// ```
///
/// # See also
///
/// - [`pell`]: the Pell solution from this period.
/// - [`cf_terms`](crate::contfrac::cf_terms): terms of the exact value of a float.
pub fn sqrt_cf(n: u64, terms: &mut [u64]) -> (u64, usize) {
    let a0 = n.isqrt();
    if a0 * a0 == n {
        return (a0, 0);
    }
    let (n, root) = (u128::from(n), u128::from(a0));
    let (mut m, mut d, mut a) = (0_u128, 1_u128, root);
    let mut period = 0;
    loop {
        m = d * a - m;
        d = (n - m * m) / d;
        a = (root + m) / d;
        // Every term is at most 2*a0, so the conversion always succeeds.
        if let (Some(slot), Ok(term)) = (terms.get_mut(period), u64::try_from(a)) {
            *slot = term;
        }
        period += 1;
        if a == 2 * root {
            return (a0, period);
        }
    }
}

/// The fundamental positive integer solution `(x, y)` of `x^2 - n*y^2 = 1`.
///
/// Uses the convergent preceding the final term of one period of `sqrt(n)` for an
/// even period, or two periods for an odd period. Arithmetic is exact and checked.
///
/// # Usage
///
/// Use for the smallest positive solution of `x^2 - n y^2 = 1`; [`sqrt_cf`] gives the period only.
/// Input: `n` a `u64` that is not a perfect square. Integer only: no float type.
/// Common mistakes: passing a square such as 0, 1 or 4; expecting a small `n` to give a small
/// solution; checking `x * x` in `u64`, which can overflow (use `u128`).
///
/// # Errors
///
/// A perfect square `n` (including zero) gives [`Error::InvalidInput`] with name `"n"`.
/// A solution outside `u64`, or an intermediate overflow in `u128`, gives
/// [`Error::NoValue`].
///
/// # Examples
///
/// ```
/// use ricemath_expmath::pell;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let (x, y) = pell(61)?;
///     assert_eq!((x, y), (1_766_319_049, 226_153_980));
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`sqrt_cf`]: the periodic continued fraction of `sqrt(n)`.
pub fn pell(n: u64) -> Result<(u64, u64), Error> {
    let a0 = n.isqrt();
    if a0 * a0 == n {
        return Err(invalid("n", "must not be a perfect square"));
    }
    let (_, period) = sqrt_cf(n, &mut []);
    let count = if period % 2 == 0 { period } else { 2 * period };
    let (n, root) = (u128::from(n), u128::from(a0));
    let (mut m, mut d, mut a) = (0_u128, 1_u128, root);
    let (mut p2, mut q2, mut p1, mut q1) = (0_u128, 1_u128, 1_u128, 0_u128);
    for k in 0..count {
        let p = a.checked_mul(p1).and_then(|v| v.checked_add(p2));
        let q = a.checked_mul(q1).and_then(|v| v.checked_add(q2));
        let (Some(p), Some(q)) = (p, q) else {
            return Err(no_value("a convergent is outside u128"));
        };
        if p > u128::from(u64::MAX) || q > u128::from(u64::MAX) {
            return Err(no_value("the fundamental solution is outside u64"));
        }
        (p2, q2, p1, q1) = (p1, q1, p, q);
        if k + 1 < count {
            m = d * a - m;
            d = (n - m * m) / d;
            a = (root + m) / d;
        }
    }
    let x = u64::try_from(p1).map_err(|_| no_value("x is outside u64"))?;
    let y = u64::try_from(q1).map_err(|_| no_value("y is outside u64"))?;
    Ok((x, y))
}
