//! Pade approximants: the rational function `P_L(x) / Q_M(x)` whose Taylor series agrees with
//! a given series up to the power `L + M`, and its value at a point.
//!
//! Coefficients are in increasing powers: `num[i]` is the coefficient of `x^i`. `L =
//! num.len() - 1`, `M = den.len() - 1`; `den[0] = 1` on output.
//!
//! Inputs, checked first in this order:
//! - `pade`: `num` not empty (`invalid("num", ..)`); `den` not empty (`"den"`);
//!   `c.len() >= L + M + 1` and `c[0..=L+M]` finite (`"c"`; values after them are not read);
//!   `work.len() >= M * (M + 1)` (`"work"`).
//! - `pade_eval`: `num` not empty and finite (`"num"`); `den` not empty and finite (`"den"`);
//!   `x` finite (`"x"`).
//!
//! Method (design point E8 of `PLAN.md`; the fixtures were measured with this operation
//! order, so code that keeps it gives the same bits):
//!
//! 1. `pade`. With `c(k) = 0` for `k < 0`: the augmented `M x (M + 1)` matrix in `work`, row
//!    `i` (0-based, `i < M`) is `c(L + i - j)` for `j = 0..M`, then `-c(L + i + 1)`.
//!    Gauss elimination with partial pivoting: for `col = 0..M`: the pivot row `p` is the first
//!    row in `col..M` with the largest `|a[p][col]|` (a later row replaces it only when its
//!    value is strictly larger); `a[p][col] == 0` (test `!(abs > 0)`) gives `no_value(..)`
//!    (singular); swap the whole rows `col` and `p`; for each row `r` in `col+1..M`:
//!    `f = a[r][col] / a[col][col]`, then `a[r][j] = a[r][j] - f * a[col][j]` for
//!    `j = col..=M` (the last column is the right side). Back substitution for
//!    `i = M-1` down to 0: `s = a[i][M]`, then `s = s - a[i][j] * b[j]` for `j = i+1..M` in
//!    increasing `j`, `b[i] = s / a[i][i]`. `den = [1, b[0], ..., b[M-1]]`. Then for
//!    `i = 0..=L`: `s = c[i]`, then `s = s + c[i - j] * den[j]` for `j = 1..=min(i, M)` in
//!    increasing `j`; `num[i] = s`. A value of `num` or `den` that is not finite gives
//!    `no_value(..)`. `M = 0` gives `den = [1]` and `num[i] = c[i]`.
//! 2. `pade_eval`: Horner from the last coefficient, `p = num[L]`, then `p = p * x + num[i]`
//!    for `i = L-1` down to 0; `q` the same with `den`. `q == 0` (test `!(q.abs() > 0)`)
//!    gives `no_value(..)`; the result is `p / q`; a result that is not finite gives
//!    `no_value(..)`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `pade`: `args` =
//! `L, M, work_len, c_0, ..., c_(L+M)`; result vector `[num_0, ..., num_L, den_0, ...,
//! den_M]` (float rows; scale = the largest `|o|` of the numerator or of the denominator).
//! `pade_eval`: `args` = `L, M, num_0, ..., num_L, den_0, ..., den_M, x`; result `[value]`.

use crate::error::{check_finite, invalid, no_value};
use crate::{Error, Float};

/// Turns the first terms of a power series into a fraction of two short polynomials. Use it when a
/// long sum of powers is slow or poor, and you want a short formula that matches it.
///
/// Builds `P_L / Q_M` with `Q_M(0) = 1` and `Q_M c - P_L = O(x^(L+M+1))`.
///
/// Coefficients use increasing powers. Checks, in order: nonempty `num`, nonempty
/// `den`, at least `L + M + 1` finite coefficients in `c`, and at least
/// `M * (M + 1)` work entries. Extra coefficients and work entries are ignored.
///
/// # Usage
///
/// Use to build a rational approximant from Taylor coefficients; evaluate with [`pade_eval`].
/// Inputs: `num` of `L + 1` and `den` of `M + 1` entries (not empty); `c` with at least
/// `L + M + 1` finite values, increasing powers; `work` of at least `M * (M + 1)` entries.
/// `M = 0` gives the Taylor polynomial. On output `den[0]` is 1.
/// Common mistakes: giving derivatives instead of Taylor coefficients; a short `work` slice.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order: `num` empty
/// (`"num"`); `den` empty (`"den"`); `c` too short or a used value not finite (`"c"`);
/// `work` too short (`"work"`). [`Error::NoValue`] for a singular system
/// or nonfinite output coefficients.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::pade;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let c = [1.0_f64, 1.0, 0.5]; // exp(x) = 1 + x + x^2 / 2 + ...
///     let (mut num, mut den) = ([0.0; 2], [0.0; 2]);
///     pade(&c, &mut num, &mut den, &mut [0.0; 2])?;
///     assert_eq!(num, [1.0, 0.5]);
///     assert_eq!(den, [1.0, -0.5]);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Build the input series with [`series_reciprocal`], [`series_exp`] or [`series_log`] when you
/// need them. Then call [`pade_eval`] to get values of the fraction. Method: [Gaussian
/// elimination](https://en.wikipedia.org/wiki/Gaussian_elimination).
///
/// # See also
///
/// - [`pade_eval`]: the value of `num / den` at a point.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/pade.md#pade`
pub fn pade<T: Float>(c: &[T], num: &mut [T], den: &mut [T], work: &mut [T]) -> Result<(), Error> {
    if num.is_empty() {
        return Err(invalid("num", "must not be empty"));
    }
    if den.is_empty() {
        return Err(invalid("den", "must not be empty"));
    }
    let (l, m) = (num.len() - 1, den.len() - 1);
    let count = num
        .len()
        .checked_add(m)
        .ok_or_else(|| invalid("c", "required length overflows"))?;
    let c = c
        .get(..count)
        .ok_or_else(|| invalid("c", "too few coefficients"))?;
    for &value in c {
        check_finite("c", value)?;
    }
    let width = den.len();
    let size = m
        .checked_mul(width)
        .ok_or_else(|| invalid("work", "required length overflows"))?;
    let matrix = work
        .get_mut(..size)
        .ok_or_else(|| invalid("work", "too short"))?;
    for (i, row) in matrix.chunks_exact_mut(width).enumerate() {
        for (j, entry) in row.iter_mut().enumerate() {
            *entry = if j == m {
                -coefficient(c, l + i + 1)
            } else {
                (l + i)
                    .checked_sub(j)
                    .map_or(T::ZERO, |k| coefficient(c, k))
            };
        }
    }
    eliminate(matrix, m, width)?;
    for i in (0..m).rev() {
        let row = matrix
            .chunks_exact(width)
            .nth(i)
            .ok_or_else(|| no_value("missing matrix row"))?;
        let mut s = coefficient(row, m);
        for (j, &b) in den.iter().enumerate().skip(i + 2) {
            s = s - coefficient(row, j - 1) * b;
        }
        if let Some(b) = den.get_mut(i + 1) {
            *b = s / coefficient(row, i);
        }
    }
    if let Some(first) = den.first_mut() {
        *first = T::ONE;
    }
    for (i, entry) in num.iter_mut().enumerate() {
        let mut s = coefficient(c, i);
        for (j, &b) in den.iter().enumerate().take(i + 1).skip(1) {
            s = s + coefficient(c, i - j) * b;
        }
        *entry = s;
    }
    if num.iter().chain(den.iter()).any(|v| !v.is_finite()) {
        return Err(no_value("nonfinite output coefficient"));
    }
    Ok(())
}

/// Reads a coefficient; missing coefficients represent zero.
fn coefficient<T: Float>(c: &[T], k: usize) -> T {
    c.get(k).copied().unwrap_or(T::ZERO)
}

/// Triangularizes the augmented matrix, preserving the documented operation order.
fn eliminate<T: Float>(matrix: &mut [T], m: usize, width: usize) -> Result<(), Error> {
    for col in 0..m {
        let mut pivot = col;
        let mut largest = T::ZERO;
        for (r, row) in matrix.chunks_exact(width).enumerate().skip(col) {
            let value = coefficient(row, col).abs();
            if value > largest {
                largest = value;
                pivot = r;
            }
        }
        if largest.partial_cmp(&T::ZERO) != Some(core::cmp::Ordering::Greater) {
            return Err(no_value("singular system"));
        }
        if pivot != col {
            let (before, after) = matrix.split_at_mut(pivot * width);
            let a = before.chunks_exact_mut(width).nth(col);
            let b = after.chunks_exact_mut(width).next();
            if let (Some(a), Some(b)) = (a, b) {
                a.swap_with_slice(b);
            }
        }
        let (before, after) = matrix.split_at_mut((col + 1) * width);
        let row = before
            .chunks_exact(width)
            .last()
            .ok_or_else(|| no_value("missing pivot row"))?;
        for target in after.chunks_exact_mut(width) {
            let f = coefficient(target, col) / coefficient(row, col);
            for (a, &b) in target.iter_mut().zip(row).skip(col) {
                *a = *a - f * b;
            }
        }
    }
    Ok(())
}

/// Gives the value of a fraction of two polynomials at one point. Use it to check or use the result
/// of `pade`.
///
/// Evaluates `P(x) / Q(x)` by Horner's rule, with coefficients in increasing powers.
///
/// Checks nonempty finite `num`, nonempty finite `den`, then finite `x`.
///
/// # Usage
///
/// Use for the value of `P(x) / Q(x)`, for example the output of [`pade`].
/// Inputs: `num` and `den` not empty and finite, in increasing powers; `x` finite.
/// Works in `f32` or `f64`; all three inputs use the same type.
/// Common mistakes: coefficients in decreasing powers; evaluating at a pole of `Q`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty or nonfinite `num` (`"num"`)
/// or `den` (`"den"`), or a nonfinite `x` (`"x"`). [`Error::NoValue`] for
/// a zero evaluated denominator or a nonfinite quotient.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::pade_eval;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let y = pade_eval(&[1.0_f64, 0.5], &[1.0, -0.5], 0.5)?;
///     assert!((y - 5.0 / 3.0).abs() <= 4.0 * f64::EPSILON * y);
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// Take `num` and `den` from [`pade`]. To evaluate at many points in one call, use
/// [`pade_eval_batch`](crate::batch::pade_eval_batch). Method: [Horner's
/// method](https://en.wikipedia.org/wiki/Horner%27s_method).
///
/// # See also
///
/// - [`pade`]: builds `num` and `den` from a series.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/pade.md#pade_eval`
pub fn pade_eval<T: Float>(num: &[T], den: &[T], x: T) -> Result<T, Error> {
    for (name, coefficients) in [("num", num), ("den", den)] {
        if coefficients.is_empty() {
            return Err(invalid(name, "must not be empty"));
        }
        for &value in coefficients {
            check_finite(name, value)?;
        }
    }
    check_finite("x", x)?;
    let p = horner(num, x);
    let q = horner(den, x);
    if q.abs().partial_cmp(&T::ZERO) != Some(core::cmp::Ordering::Greater) {
        return Err(no_value("zero or undefined denominator"));
    }
    let value = p / q;
    if !value.is_finite() {
        return Err(no_value("nonfinite quotient"));
    }
    Ok(value)
}

/// Evaluates a nonempty coefficient slice without a leading multiplication by zero.
fn horner<T: Float>(coefficients: &[T], x: T) -> T {
    let mut values = coefficients.iter().rev().copied();
    let first = values.next().unwrap_or(T::ZERO);
    values.fold(first, |s, a| s * x + a)
}

/// Finds the first power-series factors of one divided by a series. Use it to divide series without
/// choosing a value of x.
///
/// Computes the first `out.len()` coefficients of `1 / f`, in increasing powers.
/// # Usage
/// Give Taylor coefficients and 1 through 32 output entries for [`pade`]; extra inputs are ignored.
/// The recurrence is `g_0 = 1/f_0`, `g_i = -sum(f_k g_(i-k))/f_0`,
/// summing in increasing `k` from 1 through `i`.
/// # Errors
/// [`Error::InvalidInput`] for an output length outside 1 through 32 (`"out"`),
/// then too few or nonfinite used inputs (`"f"`), then a zero constant (`"f"`).
/// [`Error::NoValue`] for nonfinite output. Output may be partial on this error.
/// # Examples
/// ```
/// use ricemath_expmath::pade::series_reciprocal;
/// let mut out = [0.0_f64; 3];
/// series_reciprocal(&[1.0, -1.0, 0.0], &mut out)?;
/// assert_eq!(out, [1.0; 3]);
/// # Ok::<(), ricemath_expmath::Error>(())
/// ```
/// # How it fits
/// Use it to prepare a series for [`pade`]. [`series_exp`] and [`series_log`] are the siblings.
/// [`series_reciprocal_batch`](crate::batch::series_reciprocal_batch) does many series in one call.
/// Method: [Recurrence relation](https://en.wikipedia.org/wiki/Recurrence_relation).
/// # See also
/// [`series_exp`], [`series_log`], [`pade`].
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/pade.md#series_reciprocal`
pub fn series_reciprocal<T: Float>(f: &[T], out: &mut [T]) -> Result<(), Error> {
    series(f, out, Series::Reciprocal)
}

/// Finds the first power-series factors of the exponential of a series. Use it to build a series
/// for exp(f(x)).
///
/// Computes the first `out.len()` coefficients of `exp(f)`, in increasing powers.
/// # Usage
/// Give Taylor coefficients and 1 through 32 output entries. Extra inputs are
/// ignored. Uses `g_0 = exp(f_0)`, then `g_i = sum((k f_k) g_(i-k))/i`,
/// summing in increasing `k` from 1 through `i`.
/// # Errors
/// [`Error::InvalidInput`] for an output length outside 1 through 32 (`"out"`),
/// then too few or nonfinite used inputs (`"f"`). [`Error::NoValue`] for
/// nonfinite output. Output may be partial on this error.
/// # Examples
/// ```
/// use ricemath_expmath::pade::series_exp;
/// let mut out = [0.0_f64; 3];
/// series_exp(&[0.0, 1.0, 0.0], &mut out)?;
/// assert_eq!(out, [1.0, 1.0, 0.5]);
/// # Ok::<(), ricemath_expmath::Error>(())
/// ```
/// # How it fits
/// Use it to prepare a series for [`pade`]. [`series_log`] undoes it, and [`series_reciprocal`] is
/// the sibling for 1/f. Method: [Recurrence
/// relation](https://en.wikipedia.org/wiki/Recurrence_relation).
/// # See also
/// [`series_log`], [`series_reciprocal`], [`pade`].
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/pade.md#series_exp`
pub fn series_exp<T: Float>(f: &[T], out: &mut [T]) -> Result<(), Error> {
    series(f, out, Series::Exp)
}

/// Finds the first power-series factors of the natural logarithm of a series. Use it to build a
/// series for ln(f(x)).
///
/// Computes the first `out.len()` coefficients of `log(f)`, in increasing powers.
/// # Usage
/// Give 1 through 32 output entries and Taylor inputs with positive constant; extras are ignored.
/// Uses `g_0 = ln(f_0)`, then
/// `g_i = (f_i - sum((k g_k) f_(i-k))/i)/f_0`, summing in increasing
/// `k` from 1 through `i-1`. Integer factors are converted through `u16`.
/// # Errors
/// [`Error::InvalidInput`] for an output length outside 1 through 32 (`"out"`),
/// then too few or nonfinite used inputs (`"f"`), then a nonpositive constant
/// (`"f"`). [`Error::NoValue`] for nonfinite output. Output may be partial.
/// # Examples
/// ```
/// use ricemath_expmath::pade::series_log;
/// let mut out = [0.0_f64; 3];
/// series_log(&[1.0, 1.0, 0.0], &mut out)?;
/// assert_eq!(out, [0.0, 1.0, -0.5]);
/// # Ok::<(), ricemath_expmath::Error>(())
/// ```
/// # How it fits
/// Use it to prepare a series for [`pade`]. [`series_exp`] undoes it, and [`series_reciprocal`] is
/// the sibling for 1/f. Method: [Recurrence
/// relation](https://en.wikipedia.org/wiki/Recurrence_relation).
/// # See also
/// [`series_exp`], [`series_reciprocal`], [`pade`].
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/pade.md#series_log`
pub fn series_log<T: Float>(f: &[T], out: &mut [T]) -> Result<(), Error> {
    series(f, out, Series::Log)
}

#[derive(Clone, Copy)]
enum Series {
    Reciprocal,
    Exp,
    Log,
}

fn series<T: Float>(f: &[T], out: &mut [T], method: Series) -> Result<(), Error> {
    if !(1..=32).contains(&out.len()) {
        return Err(invalid("out", "length must be in 1..=32"));
    }
    let f = f
        .get(..out.len())
        .ok_or_else(|| invalid("f", "too few coefficients"))?;
    for &value in f {
        check_finite("f", value)?;
    }
    let f0 = coefficient(f, 0);
    if matches!(method, Series::Reciprocal) && f0.abs() <= T::ZERO
        || matches!(method, Series::Log) && f0 <= T::ZERO
    {
        return Err(invalid("f", "constant outside the series domain"));
    }
    for (i, index) in (0_u16..32).zip(0..out.len()) {
        let value = if i == 0 {
            match method {
                Series::Reciprocal => T::ONE / f0,
                Series::Exp => f0.exp(),
                Series::Log => f0.ln(),
            }
        } else {
            let mut sum = T::ZERO;
            let end = i - u16::from(matches!(method, Series::Log));
            for k in 1..=end {
                let (j, h) = (usize::from(k), usize::from(i - k));
                let (fk, g) = (coefficient(f, j), coefficient(out, h));
                sum = sum
                    + match method {
                        Series::Reciprocal => fk * g,
                        Series::Exp => (T::from(k) * fk) * g,
                        Series::Log => (T::from(k) * coefficient(out, j)) * coefficient(f, h),
                    };
            }
            match method {
                Series::Reciprocal => -sum / f0,
                Series::Exp => sum / T::from(i),
                Series::Log => (coefficient(f, index) - sum / T::from(i)) / f0,
            }
        };
        if !value.is_finite() {
            return Err(no_value("nonfinite series coefficient"));
        }
        if let Some(entry) = out.get_mut(index) {
            *entry = value;
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/pade.rs"]
mod forms;
pub use forms::*;
