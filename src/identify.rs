//! Constant recognition with PSLQ: the minimal integer polynomial of an algebraic number, and
//! a value as a rational combination of given constants.
//!
//! `find_poly` writes `c_0, ..., c_d` (`d = coeffs.len() - 1`, the degree) with
//! `c_0 + c_1 x + ... + c_d x^d = 0` to the precision of `T`; its last nonzero coefficient is
//! positive. `identify_linear` writes `c_0, ..., c_k` (`k = basis.len()`) with
//! `c_0 x + c_1 basis[0] + ... + c_k basis[k-1] = 0`, `c_0 > 0`, so that
//! `x = -(c_1 basis[0] + ... + c_k basis[k-1]) / c_0`. A result is a candidate from the
//! precision of the type, not a proof.
//!
//! Inputs, checked first in this order:
//! - `find_poly`: `x` finite (`invalid("x", ..)`); `2 <= coeffs.len() <= 8` (`"coeffs"`);
//!   `max_coeff >= 1` (`"max_coeff"`).
//! - `identify_linear`: `x` finite (`"x"`); `1 <= basis.len() <= 7` and each value finite
//!   (`"basis"`); `coeffs.len() == basis.len() + 1` (`"coeffs"`); `max_coeff >= 1`
//!   (`"max_coeff"`).
//!
//! Method (design point E11 of `PLAN.md`; fixed arrays `[T; 8]`, no allocation):
//!
//! 1. `find_poly`: `v[0] = 1`, `p = 1`; for `k = 1..=d`: `p = p * x`, `v[k] = p`. Then
//!    `crate::pslq::pslq(&v[..=d], max_coeff, max_iter, coeffs)?` (its errors pass through:
//!    a power that overflows gives its `InvalidInput` `"x"`). Negate all coefficients when the
//!    last nonzero one is negative.
//! 2. `identify_linear`: `v = [x, basis[0], ..., basis[k-1]]`, then
//!    `crate::pslq::pslq(&v[..=k], max_coeff, max_iter, coeffs)?`. When `coeffs[0] == 0` the
//!    relation does not involve `x`: `no_value(..)`. (PSLQ makes the first nonzero entry
//!    positive, so `c_0 > 0` otherwise.)
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv` (each file has its own cases).
//! `find_poly`: `args` = `max_coeff, max_iter, d, x` (the test passes `coeffs` of length
//! `d + 1`); `identify_linear`: `args` = `max_coeff, max_iter, coeffs_len, x, basis...`. The
//! result vector is `coeffs` (exact integer rows).

use crate::error::{Error, check_finite, invalid, no_value};
use crate::float::Float;

fn slot<T>(items: &mut [T], i: usize) -> Result<&mut T, Error> {
    items
        .get_mut(i)
        .ok_or_else(|| no_value("internal index outside workspace"))
}

fn prefix<T>(items: &[T], n: usize) -> Result<&[T], Error> {
    items
        .get(..n)
        .ok_or_else(|| no_value("internal index outside workspace"))
}

fn tail<T>(items: &mut [T], n: usize) -> Result<&mut [T], Error> {
    items
        .get_mut(1..n)
        .ok_or_else(|| no_value("internal index outside workspace"))
}

/// Powers `1, x, ..., x^(n-1)` by repeated products `p = p * x`.
fn powers<T: Float>(x: T, n: usize) -> Result<[T; 8], Error> {
    let mut v = [T::ZERO; 8];
    *slot(&mut v, 0)? = T::ONE;
    let mut p = T::ONE;
    for term in tail(&mut v, n)? {
        p = p * x;
        *term = p;
    }
    Ok(v)
}

fn linear_vector<T: Float>(x: T, basis: &[T]) -> Result<[T; 8], Error> {
    let mut v = [T::ZERO; 8];
    *slot(&mut v, 0)? = x;
    let n = basis.len() + 1;
    for (term, &value) in tail(&mut v, n)?.iter_mut().zip(basis) {
        *term = value;
    }
    Ok(v)
}

/// The polynomial sign rule: the last nonzero coefficient is positive.
fn positive_last(coeffs: &mut [i64]) -> Result<(), Error> {
    let last_negative = coeffs
        .iter()
        .rev()
        .copied()
        .find(|c| *c != 0)
        .is_some_and(|c| c < 0);
    if !last_negative {
        return Ok(());
    }
    for coeff in &mut *coeffs {
        *coeff = coeff
            .checked_neg()
            .ok_or_else(|| no_value("a coefficient is outside i64"))?;
    }
    Ok(())
}

/// Looks for a polynomial with whole-number factors that has your number as a root. Use it when you
/// suspect that a number is an algebraic number, such as the square root of 2. A result is a
/// candidate, not a proof.
///
/// Writes the integer polynomial of degree `coeffs.len() - 1` with root `x`.
///
/// The entries are `c_0, ..., c_d` with `c_0 + c_1 x + ... + c_d x^d = 0` to the precision
/// of `T`. Powers of `x` are the repeated products `p = p * x`. The last nonzero coefficient
/// is positive. A result is a candidate from the precision of the type, not a proof.
///
/// Inputs, checked first in this order: `x` is finite; `coeffs` has 2 to 8 entries;
/// `max_coeff >= 1`.
///
/// # Usage
///
/// Use to guess the integer polynomial of an algebraic `x`. Use [`identify_linear`] for constants.
/// Inputs: `x` finite; `coeffs` of 2 to 8 entries (degree + 1, increasing powers);
/// `max_coeff >= 1`; `max_iter` iterations.
/// The [`pslq`](crate::pslq::pslq) tolerance is `2^-39` (`f64`), `2^-17` (`f32`): prefer `f64`.
/// Common mistakes: passing the degree instead of degree + 1 entries; reading a result as proof.
///
/// # Errors
///
/// `InvalidInput` `"x"` when `x` is not finite, or when a power of `x` overflows (that
/// error comes from [`pslq`](crate::pslq::pslq)). `InvalidInput` `"coeffs"` when the slice
/// length is outside 2 to 8, and `"max_coeff"` when `max_coeff < 1`. `NoValue` when PSLQ
/// finds no relation within `max_coeff` and `max_iter`.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::find_poly;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let mut coeffs = [0; 3];
///     find_poly(core::f64::consts::SQRT_2, 100, 1000, &mut coeffs)?;
///     assert_eq!(coeffs, [-2, 0, 1]); // x^2 - 2 = 0
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`identify_linear`] is the sibling for a mix of known constants. [`pslq`](crate::pslq::pslq) is
/// the search that runs underneath. Method: [Minimal
/// polynomial](https://en.wikipedia.org/wiki/Minimal_polynomial_(field_theory)).
///
/// # See also
///
/// - [`identify_linear`]: `x` as a rational combination of constants.
/// - [`pslq`](crate::pslq::pslq): the integer relation search underneath.
///
/// # References
///
/// - Ferguson, Bailey and Arno (1999), Analysis of PSLQ, an integer relation finding algorithm; algorithm; no locator yet. No one has read this work for this library yet.
/// - Method steps: `docs/methods/identify.md#find_poly`
pub fn find_poly<T: Float>(
    x: T,
    max_coeff: i64,
    max_iter: u32,
    coeffs: &mut [i64],
) -> Result<(), Error> {
    check_finite("x", x)?;
    let n = coeffs.len();
    if !(2..=8).contains(&n) {
        return Err(invalid("coeffs", "must have 2 to 8 entries"));
    }
    if max_coeff < 1 {
        return Err(invalid("max_coeff", "must be at least 1"));
    }
    let v = powers(x, n)?;
    crate::pslq::pslq(prefix(&v, n)?, max_coeff, max_iter, coeffs)?;
    positive_last(coeffs)
}

/// Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you
/// think that your number is a fraction-sized mix of constants. A result is a candidate, not a
/// proof.
///
/// Writes `c_0, ..., c_k` with `c_0 x + c_1 b_1 + ... + c_k b_k = 0` and `c_0 > 0`.
///
/// `k = basis.len()` and `b_i` is `basis[i - 1]`, so
/// `x = -(c_1 b_1 + ... + c_k b_k) / c_0`. A result is a candidate from the precision of
/// the type, not a proof.
///
/// Inputs, checked first in this order: `x` is finite; `basis` has 1 to 7 finite entries;
/// `coeffs` has `basis.len() + 1` entries; `max_coeff >= 1`.
///
/// # Usage
///
/// Use to write `x` as a rational combination of constants. Use [`find_poly`] for algebraic `x`.
/// Inputs: `x` finite; 1 to 7 finite `basis` values; `coeffs` of `basis.len() + 1` entries;
/// `max_coeff >= 1`; `max_iter` iterations. Put `1.0` in `basis` for a rational constant term.
/// The [`pslq`](crate::pslq::pslq) tolerance is `2^-39` (`f64`), `2^-17` (`f32`): prefer `f64`.
/// Common mistake: sign. The relation is `c_0 x + sum(c_i b_i) = 0`.
///
/// # Errors
///
/// `InvalidInput` `"x"` when `x` is not finite; `"basis"` when the basis length is outside
/// 1 to 7 or a basis value is not finite; `"coeffs"` when `coeffs` has the wrong length;
/// `"max_coeff"` when `max_coeff < 1`. `NoValue` when [`pslq`](crate::pslq::pslq) finds no
/// relation, or a relation whose first coefficient is 0 (it does not involve `x`). Any
/// other error of `pslq` passes through unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::identify_linear;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let pi = core::f64::consts::PI;
///     let mut coeffs = [0; 3];
///     identify_linear(0.5 + 2.0 * pi, &[1.0, pi], 100, 1000, &mut coeffs)?;
///     assert_eq!(coeffs, [2, -1, -4]); // 2x - 1 - 4 pi = 0
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Take the known numbers from [`constant`](crate::constants::constant). [`find_poly`] is the
/// sibling for powers of one number. [`pslq`](crate::pslq::pslq) finds a relation among any list.
/// Method: [Integer relation algorithm](https://en.wikipedia.org/wiki/Integer_relation_algorithm).
///
/// # See also
///
/// - [`find_poly`]: the polynomial with root `x`.
/// - [`pslq`](crate::pslq::pslq): a relation among any values, with no special first entry.
///
/// # References
///
/// - Ferguson, Bailey and Arno (1999), Analysis of PSLQ, an integer relation finding algorithm; algorithm; no locator yet. No one has read this work for this library yet.
/// - Method steps: `docs/methods/identify.md#identify_linear`
pub fn identify_linear<T: Float>(
    x: T,
    basis: &[T],
    max_coeff: i64,
    max_iter: u32,
    coeffs: &mut [i64],
) -> Result<(), Error> {
    check_finite("x", x)?;
    if !(1..=7).contains(&basis.len()) {
        return Err(invalid("basis", "must have 1 to 7 entries"));
    }
    for &value in basis {
        check_finite("basis", value)?;
    }
    if coeffs.len() != basis.len() + 1 {
        return Err(invalid("coeffs", "must have one entry per term"));
    }
    if max_coeff < 1 {
        return Err(invalid("max_coeff", "must be at least 1"));
    }
    let v = linear_vector(x, basis)?;
    crate::pslq::pslq(prefix(&v, coeffs.len())?, max_coeff, max_iter, coeffs)?;
    if coeffs.first().is_some_and(|c| *c == 0) {
        return Err(no_value("the relation does not involve x"));
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/identify.rs"]
mod forms;
pub use forms::*;
