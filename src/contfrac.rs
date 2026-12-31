//! Simple continued fractions: the terms of the exact value of a binary float, the
//! convergents of a list of terms, and the value of a list of terms.
//!
//! Status: implemented in the seed (design point E5 of `PLAN.md`).
//!
//! A finite simple continued fraction is `a0 + 1 / (a1 + 1 / (a2 + ...))` with integer terms,
//! `a_k >= 1` for `k >= 1`. Every finite binary float is a rational number, so its expansion is
//! finite; [`cf_terms`] gives it exactly (integer arithmetic on the exact value `m / 2^s`), and
//! the last term is at least 2 unless the expansion has one term.

use crate::error::{Error, check_finite, invalid, mul_add_i64, no_value};
use crate::float::Float;

/// `2^62` as `f64` (exact).
const TWO_62: f64 = 4.611_686_018_427_388e18;

/// The exact value of a finite `f64` as `(p, s)` with `v = p / 2^s`, `p` odd or `s = 0`.
///
/// `None` when the numerator does not fit `i128` or `s > 126`. Crate-internal: the rows of
/// the rational module use it for exact arithmetic on the input.
pub(crate) fn binary_fraction(v: f64) -> Option<(i128, u32)> {
    let bits = v.to_bits();
    let biased = i32::from(u16::try_from((bits >> 52) & 0x7ff).ok()?);
    let frac = bits & ((1_u64 << 52) - 1);
    let (mut m, mut e) = if biased == 0 {
        (frac, 1074_i32)
    } else {
        (frac ^ (1_u64 << 52), biased - 1075)
    };
    if m == 0 {
        return Some((0, 0));
    }
    let tz = m.trailing_zeros();
    m >>= tz;
    e += i32::try_from(tz).ok()?;
    let signed = if v <= 0.0 {
        -i128::from(m)
    } else {
        i128::from(m)
    };
    if e >= 0 {
        let shift = u32::try_from(e).ok()?;
        if shift > 126 {
            return None;
        }
        Some((signed.checked_mul(1_i128 << shift)?, 0))
    } else {
        let s = u32::try_from(-e).ok()?;
        if s > 126 { None } else { Some((signed, s)) }
    }
}

/// Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see
/// the best simple fractions hidden in a number. It reads the exact value that the computer stores,
/// not the decimal that you typed.
///
/// The terms of the simple continued fraction of the exact value of `x`.
///
/// Writes the terms `a0, a1, ...` into `terms` (from the start) and returns `(n, complete)`:
/// `n` terms were written, and `complete` is `true` when the expansion ends with the term
/// `n - 1` (then `x = [a0; a1, ..., a_(n-1)]` exactly). When the expansion is longer than
/// `terms`, all of `terms` is written and `complete` is `false`. `a0 = floor(x)` (so it is
/// negative for a negative `x`); every later term is at least 1, and the last term of a
/// complete expansion with more than one term is at least 2.
///
/// Method: `x = p / q` exactly with `q = 2^s` (the exact binary fraction of `x` as `f64`), then the
/// Euclid algorithm in `i128`: `a = floor(p / q)`, `(p, q) = (q, p - a q)`, until `q = 0`.
///
/// # Usage
///
/// Use to expand the exact binary value of `x`. Use [`cf_value`] for the inverse direction.
/// Inputs: `x` finite, 0 or `2^-62 <= |x| < 2^62`; `terms` not empty.
/// An `f32` input is expanded as its own exact value, not as the decimal that you typed.
/// A negative `x` gives a negative `a0 = floor(x)`; the later terms are positive.
/// Common mistakes: reading slots after the first `n`; ignoring `complete == false`.
///
/// # Errors
///
/// Checked in this order: `x` not finite (`InvalidInput` `"x"`); `terms` empty
/// (`InvalidInput` `"terms"`); `x` not 0 and outside `2^-62 <= |x| < 2^62` (`NoValue`); a term
/// to be written outside `i64` (`NoValue`; the terms before it are written).
///
/// # Examples
///
/// ```
/// use ricemath_expmath::cf_terms;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let mut t = [0_i64; 4];
///     let (n, complete) = cf_terms(core::f64::consts::PI, &mut t)?;
///     assert_eq!((n, complete), (4, false));
///     assert_eq!(t, [3, 7, 15, 1]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Give the terms to [`convergents`] for the fractions, or to [`cf_value`] to go back to a number.
/// [`best_rational`](crate::rational::best_rational) uses the same idea when you want one good
/// fraction only. Method: [Euclidean algorithm](https://en.wikipedia.org/wiki/Euclidean_algorithm).
///
/// # See also
///
/// - [`cf_value`]: the value of a list of terms (inverse).
/// - [`convergents`]: the fractions `p_k / q_k` of the terms.
/// - [`best_rational`](crate::rational::best_rational): nearest fraction, bounded denominator.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/contfrac.md#cf_terms`
pub fn cf_terms<T: Float>(x: T, terms: &mut [i64]) -> Result<(usize, bool), Error> {
    check_finite("x", x)?;
    if terms.is_empty() {
        return Err(invalid("terms", "must hold at least one term"));
    }
    let v = x.to_f64();
    let a = v.abs();
    if a > 0.0 && !(1.0 / TWO_62..TWO_62).contains(&a) {
        return Err(no_value("x is outside the range 2^-62 <= |x| < 2^62"));
    }
    let (mut p, s) = binary_fraction(v).ok_or(no_value("x has no exact i128 fraction"))?;
    let mut q: i128 = 1_i128 << s;
    let mut n = 0;
    for slot in terms.iter_mut() {
        let t = p.div_euclid(q);
        *slot = i64::try_from(t).map_err(|_| no_value("a term is outside i64"))?;
        n += 1;
        let r = p - t * q;
        p = q;
        q = r;
        if q == 0 {
            return Ok((n, true));
        }
    }
    Ok((n, false))
}

/// Turns a list of continued-fraction terms into the simple fractions that they give. Use it when
/// you want the numerators and denominators as exact whole numbers.
///
/// The convergents `p_k / q_k` of the continued fraction `[a0; a1, ..., a_n]`.
///
/// `p_k = a_k p_(k-1) + p_(k-2)`, `q_k = a_k q_(k-1) + q_(k-2)` with `p_(-1) = 1`,
/// `q_(-1) = 0`, `p_(-2) = 0`, `q_(-2) = 1`. Writes `p_k` into `p[k]` and `q_k` into `q[k]`.
/// Each convergent is in lowest terms and `q_k >= 1`.
///
/// # Usage
///
/// Use for every convergent `p_k / q_k` of a list of terms. Use [`cf_value`] for the final value
/// only, or [`best_rational`](crate::rational::best_rational) for a denominator bound.
/// Inputs: `terms` not empty, each term after the first at least 1.
/// `p` and `q` must each have exactly `terms.len()` entries. Integer only: no float type.
/// Common mistakes: a longer output buffer; passing the unused slots of [`cf_terms`].
///
/// # Errors
///
/// Checked in this order: `terms` empty, or a term after the first below 1 (`InvalidInput`
/// `"terms"`); `p.len() != terms.len()` (`InvalidInput` `"p"`); `q.len() != terms.len()`
/// (`InvalidInput` `"q"`); a `p_k` or `q_k` outside `i64` (`NoValue`; the convergents before
/// it are written).
///
/// # Examples
///
/// ```
/// use ricemath_expmath::convergents;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
///     convergents(&[3, 7, 15, 1], &mut p, &mut q)?;
///     assert_eq!((p, q), ([3, 22, 333, 355], [1, 7, 106, 113]));
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Take the terms from [`cf_terms`]. Use [`cf_value`] when you want only the final value as a
/// float. Use [`best_rational`](crate::rational::best_rational) when you have a limit for the
/// denominator. Method: [Continued fraction](https://en.wikipedia.org/wiki/Continued_fraction).
///
/// # See also
///
/// - [`cf_terms`]: the terms of a float.
/// - [`cf_value`]: only the final value, as a float.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/contfrac.md#convergents`
pub fn convergents(terms: &[i64], p: &mut [i64], q: &mut [i64]) -> Result<(), Error> {
    check_terms(terms)?;
    if p.len() != terms.len() {
        return Err(invalid("p", "must have one entry for each term"));
    }
    if q.len() != terms.len() {
        return Err(invalid("q", "must have one entry for each term"));
    }
    let (mut p2, mut q2, mut p1, mut q1) = (0_i64, 1_i64, 1_i64, 0_i64);
    for ((&a, pk), qk) in terms.iter().zip(p.iter_mut()).zip(q.iter_mut()) {
        let pn = mul_add_i64(a, p1, p2)?;
        let qn = mul_add_i64(a, q1, q2)?;
        *pk = pn;
        *qk = qn;
        (p2, q2, p1, q1) = (p1, q1, pn, qn);
    }
    Ok(())
}

/// Gives the number that a list of continued-fraction terms stands for. Use it to go back from the
/// terms to a normal number.
///
/// The value of the continued fraction `[a0; a1, ..., a_n]` in the type `T`.
///
/// Method: reconstruct the exact fraction backward in checked `i128` arithmetic.
/// If its denominator is a power of two and its numerator has at most the type's
/// significand width after removing powers of two, return that exact dyadic value.
/// Otherwise (including integer overflow), use `v = a_n`, then `v = a_k + 1 / v`
/// for `k = n - 1` down to 0, each term converted once by [`Float::from_i64`].
/// The fixtures were measured with this fallback operation order.
///
/// # Usage
///
/// Use for the float value of a list of terms. Use [`convergents`] for exact integer fractions.
/// Inputs: `terms` not empty, each term after the first at least 1; `a0` may be negative.
/// The result is `f32` or `f64`; exactly representable dyadics are reconstructed exactly.
/// Other values use rounded terms, so `f32` keeps fewer digits.
/// Common mistake: passing the unused slots of [`cf_terms`] (zeros) instead of `&terms[..n]`.
///
/// # Errors
///
/// `InvalidInput` `"terms"` when `terms` is empty or a term after the first is below 1;
/// `NoValue` when the value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::cf_value;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let v: f64 = cf_value(&[3, 7, 16])?; // 355 / 113
///     assert!((v - 355.0 / 113.0).abs() <= 4.0 * f64::EPSILON * v);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Pass `&terms[..n]` from [`cf_terms`], not the unused zeros after them. Use [`convergents`] when
/// you need the exact numerator and denominator. Method: [Continued
/// fraction](https://en.wikipedia.org/wiki/Continued_fraction).
///
/// # See also
///
/// - [`cf_terms`]: the terms of a float (inverse).
/// - [`convergents`]: exact integer numerators and denominators.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/contfrac.md#cf_value`
pub fn cf_value<T: Float>(terms: &[i64]) -> Result<T, Error> {
    check_terms(terms)?;
    if let Some(value) = exact_dyadic_value::<T>(terms) {
        return Ok(value);
    }
    let Some((&last, rest)) = terms.split_last() else {
        return Err(invalid("terms", "must hold at least one term"));
    };
    let mut v = T::from_i64(last);
    for &a in rest.iter().rev() {
        v = T::from_i64(a) + T::ONE / v;
    }
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the value is not finite"))
    }
}

/// Return an exactly representable dyadic, or defer to floating evaluation.
/// Adjacent backward numerators and denominators are coprime, so no gcd is needed.
fn exact_dyadic_value<T: Float>(terms: &[i64]) -> Option<T> {
    let (mut p, mut q) = (1_i128, 0_i128);
    for &a in terms.iter().rev() {
        (p, q) = (i128::from(a).checked_mul(p)?.checked_add(q)?, p);
    }
    if q <= 0 || q & (q - 1) != 0 {
        return None;
    }
    if p == 0 {
        return Some(T::ZERO);
    }
    let numerator_twos = p.trailing_zeros();
    let odd = p >> numerator_twos;
    if 128 - odd.unsigned_abs().leading_zeros() > T::MANTISSA_DIGITS {
        return None;
    }
    let mut value = T::from_i64(i64::try_from(odd).ok()?);
    let denominator_twos = q.trailing_zeros();
    for _ in denominator_twos..numerator_twos {
        value = value * T::TWO;
    }
    for _ in numerator_twos..denominator_twos {
        value = value * T::HALF;
    }
    Some(value)
}

/// Checks a list of terms: not empty, every term after the first at least 1 (name `"terms"`).
fn check_terms(terms: &[i64]) -> Result<(), Error> {
    if terms.is_empty() {
        return Err(invalid("terms", "must hold at least one term"));
    }
    if terms.iter().skip(1).any(|&a| a < 1) {
        return Err(invalid(
            "terms",
            "each term after the first must be at least 1",
        ));
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/contfrac.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{TWO_62, binary_fraction, cf_terms};

    #[test]
    fn binary_fractions() {
        assert_eq!(binary_fraction(0.0), Some((0, 0)));
        assert_eq!(binary_fraction(-0.0), Some((0, 0)));
        assert_eq!(binary_fraction(0.375), Some((3, 3)));
        assert_eq!(binary_fraction(-6.0), Some((-6, 0)));
        assert_eq!(binary_fraction(TWO_62), Some((1_i128 << 62, 0)));
        assert_eq!(binary_fraction(1.0 / TWO_62), Some((1, 62)));
        assert_eq!(binary_fraction(f64::MIN_POSITIVE), None);
        assert_eq!(binary_fraction(f64::MAX), None);
    }

    #[test]
    fn subnormal_fractions_are_outside_the_exact_range() {
        // Given subnormals at both ends and a power of two, when decoded,
        // then neither sign can fit the helper's denominator limit of 126.
        for bits in [1, 1_u64 << 51, (1_u64 << 52) - 1] {
            for sign in [0, 1_u64 << 63] {
                assert_eq!(binary_fraction(f64::from_bits(bits | sign)), None);
            }
        }
    }

    /// The shift limit is 126: `2^126` and `2^-126` are inside, `2^127` and `2^-127` outside.
    #[test]
    fn shift_limit_is_126() {
        let pow2 = |k: i32| f64::from_bits(u64::try_from(1023 + k).unwrap_or(0) << 52);
        assert_eq!(binary_fraction(pow2(126)), Some((1_i128 << 126, 0)));
        assert_eq!(binary_fraction(pow2(127)), None);
        assert_eq!(binary_fraction(pow2(-126)), Some((1, 126)));
        assert_eq!(binary_fraction(pow2(-127)), None);
        assert_eq!(binary_fraction(-pow2(-126)), Some((-1, 126)));
    }

    #[test]
    fn edges_of_the_range() {
        let mut t = [0_i64; 3];
        assert_eq!(cf_terms(1.0 / TWO_62, &mut t), Ok((2, true)));
        assert_eq!(t[..2], [0, 1_i64 << 62]);
        assert!(cf_terms(TWO_62, &mut t).is_err());
        assert_eq!(cf_terms(-0.0_f32, &mut t), Ok((1, true)));
    }
}
