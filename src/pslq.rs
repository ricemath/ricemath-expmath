//! Integer relations by the PSLQ algorithm in the float type: integers `m_i`, not all 0, with
//! `m_1 x_1 + ... + m_n x_n = 0` to the precision of the type.
//!
//! Writes the relation into `rel` and returns the number of iterations of step 3. The
//! relation is primitive, every `|rel[i]| <= max_coeff`, and its first nonzero entry is
//! positive. A relation found in `f32` or `f64` is a relation of the rounded inputs to about
//! `2^-39` (f64) or `2^-17` (f32) of `|x|`; it is a candidate, not a proof.
//!
//! Inputs, checked first in this order: `2 <= x.len() <= 8` and each `x[i]` finite
//! (`invalid("x", ..)`); `rel.len() == x.len()` (`"rel"`); `max_coeff >= 1` (`"max_coeff"`).
//! Then: when some `x[i] == 0`, the result is the unit vector of the first such `i`, with 0
//! iterations (also for `max_iter = 0`).
//!
//! Method (design point E9 of `PLAN.md`; the fixtures were made with this operation order, so
//! code that keeps it takes the same decisions; fixed arrays `[[T; 7]; 8]` for `H` and
//! `[[i64; 8]; 8]` for `B` on the stack, no allocation; `n = x.len()`, 0-based indices):
//!
//! 1. `s[k] = sqrt(acc)` with `acc = acc + x[k] * x[k]` for `k = n-1` down to 0 (from
//!    `acc = 0`). `top = s[0]`; `top` not finite or not above 0 gives `no_value(..)`.
//!    `y[k] = x[k] / top`, `s[k] = s[k] / top`. `H` is `n x (n-1)`: `H[i][j] = 0` for `j > i`,
//!    `H[j][j] = s[j+1] / s[j]`, and for `i > j`: `H[i][j] = -((y[i] * y[j]) / (s[j] *
//!    s[j+1]))`. `B` is the identity.
//! 2. Before each reduction of `(i, j)`, check step 3e and stop reducing when a relation
//!    is available. Never divide by `|H[j][j]| <= tol`; if no relation passes step 3e,
//!    return `no_value(..)`. Otherwise `q = round(H[i][j] / H[j][j])` (`Float::round`, halfway
//!    away from 0); `q` not finite or outside `i64` gives `no_value(..)`; when `q != 0`:
//!    `y[j] = y[j] + q * y[i]`; `H[i][k] = H[i][k] - q * H[j][k]` for `k = 0..=j`; and for each
//!    row `r` of `B`: `B[r][j] = B[r][j] + q * B[r][i]` (checked `i64`, overflow gives
//!    `no_value(..)`). The full reduction: for `i = 1..n`, for `j = i-1` down to 0.
//! 3. When `max_iter > 0`, apply step 3e after the initial reduction (return 0 if found).
//!    Iteration `it = 1..=max_iter`:
//!    a. `gamma = T::from_f64(1.154_700_538_379_251_5)` (`sqrt(4/3)`); `g = gamma`; for
//!    `j = 0..n-1`: `v = g * |H[j][j]|`, keep the first `j` with the largest `v` (a later `j`
//!    replaces it only when strictly larger; start below 0), then `g = g * gamma`. Call it
//!    `r`.
//!    b. Swap `y[r]` and `y[r+1]`, the whole rows `r` and `r+1` of `H`, and the columns `r` and
//!    `r+1` of `B`.
//!    c. When `r < n - 2`: `a = H[r][r]`, `b = H[r][r+1]`, `t0 = sqrt(a * a + b * b)`,
//!    `t1 = a / t0`, `t2 = b / t0`; for `i = r..n`: `t3 = H[i][r]`, `t4 = H[i][r+1]`,
//!    `H[i][r] = t1 * t3 + t2 * t4`, `H[i][r+1] = t1 * t4 - t2 * t3`.
//!    d. Reduction (step 2) for `i = r+1..n`, for `j = min(i, r+2) - 1` down to 0.
//!    e. `m` = the first index of the smallest `|y[j]|`. When `|y[m]| <= tol` (`tol =
//!    2^-39` for f64, `2^-17` for f32, chosen by `T::MANTISSA_DIGITS`): the relation is the
//!    column `m` of `B`; an entry above `max_coeff` in absolute value gives `no_value(..)`;
//!    negate it when its first nonzero entry is negative; write it to `rel`; return `it`.
//!    f. `hmax` = the largest `|H[j][j]|`, `j = 0..n-1`. When `!(hmax > 0)` or
//!    `1 / hmax > T::from_i64(max_coeff) * sqrt(T::from(n))` (no relation with entries up
//!    to `max_coeff` exists): `no_value(..)`.
//! 4. After `max_iter` iterations: `no_value(..)`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv` (each file has its own cases:
//! the f32 file holds only relations that f32 resolves). `args` = `max_coeff, max_iter, x_1,
//! ..., x_n`; result vector `rel` (exact integer rows). The rows with `NoValue` are cases
//! without a relation within `max_coeff` and the case `max_iter = 0`.

use crate::error::{Error, check_finite, invalid, mul_add_i64, no_value};
use crate::float::Float;

fn value<T: Copy>(items: &[T], i: usize) -> Result<T, Error> {
    items
        .get(i)
        .copied()
        .ok_or(no_value("internal index outside workspace"))
}

fn slot<T>(items: &mut [T], i: usize) -> Result<&mut T, Error> {
    items
        .get_mut(i)
        .ok_or(no_value("internal index outside workspace"))
}

fn swap<T: Copy>(items: &mut [T], i: usize, j: usize) -> Result<(), Error> {
    let a = value(items, i)?;
    let b = value(items, j)?;
    *slot(items, i)? = b;
    *slot(items, j)? = a;
    Ok(())
}

struct State<T> {
    n: usize,
    y: [T; 8],
    h: [[T; 7]; 8],
    b: [[i64; 8]; 8],
}

impl<T: Float> State<T> {
    fn new(x: &[T]) -> Result<Self, Error> {
        let n = x.len();
        let mut s = [T::ZERO; 8];
        let mut acc = T::ZERO;
        for (&xi, si) in x.iter().zip(s.iter_mut()).rev() {
            acc = acc + xi * xi;
            *si = acc.sqrt();
        }
        let top = value(&s, 0)?;
        if !top.is_finite() || top <= T::ZERO {
            return Err(no_value("input norm is not finite and positive"));
        }
        let mut state = Self {
            n,
            y: [T::ZERO; 8],
            h: [[T::ZERO; 7]; 8],
            b: [[0; 8]; 8],
        };
        for ((&xi, yi), si) in x.iter().zip(state.y.iter_mut()).zip(s.iter_mut()) {
            *yi = xi / top;
            *si = *si / top;
        }
        for (i, row) in state.h.iter_mut().enumerate().take(n) {
            for (j, hij) in row.iter_mut().enumerate().take(n - 1) {
                if i == j {
                    *hij = value(&s, j + 1)? / value(&s, j)?;
                } else if i > j {
                    *hij = -((value(&state.y, i)? * value(&state.y, j)?)
                        / (value(&s, j)? * value(&s, j + 1)?));
                }
            }
        }
        for (i, row) in state.b.iter_mut().enumerate().take(n) {
            *slot(row, i)? = 1;
        }
        for i in 1..n {
            for j in (0..i).rev() {
                state.reduce(i, j)?;
            }
        }
        Ok(state)
    }

    fn reduce(&mut self, i: usize, j: usize) -> Result<(), Error> {
        if self.relation_column().is_some() {
            return Ok(());
        }
        let source = value(&self.h, j)?;
        if value(&source, j)?.abs() <= Self::tolerance() {
            return Err(no_value("reduction diagonal is below precision tolerance"));
        }
        let q = (value(&value(&self.h, i)?, j)? / value(&source, j)?)
            .round_to_i64()
            .ok_or(no_value("reduction quotient is outside i64"))?;
        if q == 0 {
            return Ok(());
        }
        let qf = T::from_i64(q);
        let yi = value(&self.y, i)?;
        let yj = slot(&mut self.y, j)?;
        *yj = *yj + qf * yi;
        for (target, &origin) in slot(&mut self.h, i)?.iter_mut().zip(&source).take(j + 1) {
            *target = *target - qf * origin;
        }
        for row in self.b.iter_mut().take(self.n) {
            let origin = value(row, i)?;
            let target = slot(row, j)?;
            *target = mul_add_i64(q, origin, *target)?;
        }
        Ok(())
    }

    fn diagonal_max(&self, weighted: bool) -> Result<(usize, T), Error> {
        let gamma = T::from_f64(1.154_700_538_379_251_5);
        let mut g = if weighted { gamma } else { T::ONE };
        let (mut r, mut largest) = (0, -T::ONE);
        for (j, row) in self.h.iter().enumerate().take(self.n - 1) {
            let v = g * value(row, j)?.abs();
            if v > largest {
                (r, largest) = (j, v);
            }
            if weighted {
                g = g * gamma;
            }
        }
        Ok((r, largest))
    }

    fn step(&mut self) -> Result<(), Error> {
        let (r, _) = self.diagonal_max(true)?;
        swap(&mut self.y, r, r + 1)?;
        swap(&mut self.h, r, r + 1)?;
        for row in self.b.iter_mut().take(self.n) {
            swap(row, r, r + 1)?;
        }
        if r < self.n - 2 {
            let row = value(&self.h, r)?;
            let a = value(&row, r)?;
            let b = value(&row, r + 1)?;
            let t0 = (a * a + b * b).sqrt();
            let t1 = a / t0;
            let t2 = b / t0;
            for row in self.h.iter_mut().take(self.n).skip(r) {
                let t3 = value(row, r)?;
                let t4 = value(row, r + 1)?;
                *slot(row, r)? = t1 * t3 + t2 * t4;
                *slot(row, r + 1)? = t1 * t4 - t2 * t3;
            }
        }
        for i in r + 1..self.n {
            for j in (0..i.min(r + 2)).rev() {
                self.reduce(i, j)?;
            }
        }
        Ok(())
    }

    fn tolerance() -> T {
        if T::MANTISSA_DIGITS > 24 {
            T::from_f64(1.0 / 549_755_813_888.0)
        } else {
            T::from_f64(1.0 / 131_072.0)
        }
    }

    fn relation_column(&self) -> Option<usize> {
        let (mut m, mut smallest) = (0, T::MAX);
        for (j, &yj) in self.y.iter().enumerate().take(self.n) {
            if yj.abs() < smallest {
                (m, smallest) = (j, yj.abs());
            }
        }
        (smallest <= Self::tolerance()).then_some(m)
    }

    fn relation(&self, max_coeff: i64, rel: &mut [i64]) -> Result<bool, Error> {
        let Some(m) = self.relation_column() else {
            return Ok(false);
        };
        let mut sign = 0;
        for row in self.b.iter().take(self.n) {
            let v = value(row, m)?;
            if v.checked_abs().is_none_or(|a| a > max_coeff) {
                return Err(no_value("relation exceeds max_coeff"));
            }
            if sign == 0 {
                sign = v.signum();
            }
        }
        for (row, target) in self.b.iter().zip(rel) {
            *target = value(row, m)? * sign;
        }
        Ok(true)
    }
}

/// Looks for whole numbers that combine a list of numbers into zero. Use it when you think that
/// numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a
/// proof.
///
/// Finds integers `m_i` with `sum(m_i * x_i)` approximately zero by PSLQ.
///
/// Writes a primitive relation to `rel`, with each coefficient bounded by `max_coeff`
/// and the first nonzero coefficient positive. Returns the number of iterations.
/// Inputs must have 2 to 8 finite entries and `rel` must have the same length.
/// A zero input gives its unit vector in zero iterations, even with `max_iter = 0`.
/// The relative relation tolerance is `2^-39` for f64 and `2^-17` for f32.
///
/// # Usage
///
/// Use for an integer relation among values. For powers of one number use
/// [`find_poly`](crate::identify::find_poly); for constants
/// [`identify_linear`](crate::identify::identify_linear).
/// Inputs: 2 to 8 finite `x`; `rel` of the same length; `max_coeff >= 1`; `max_iter`.
/// Tolerance: `2^-39` (`f64`), `2^-17` (`f32`). `f32` resolves fewer relations: prefer `f64`.
/// Common mistakes: inputs typed with too few digits; reading a candidate result as a proof.
///
/// # Errors
///
/// Checks in order: invalid length or nonfinite entries (`InvalidInput`, `"x"`),
/// mismatched output length (`"rel"`), then `max_coeff < 1` (`"max_coeff"`).
/// Returns `NoValue` for an unrepresentable norm, integer overflow, a relation outside
/// the coefficient bound, an exceeded norm bound, or exhaustion of `max_iter`.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::pslq;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let x = [2.0_f64.ln(), 3.0_f64.ln(), 6.0_f64.ln()];
///     let mut rel = [0; 3];
///     pslq(&x, 100, 1000, &mut rel)?;
///     assert_eq!(rel, [1, 1, -1]); // ln 2 + ln 3 - ln 6 = 0
///     Ok(())
/// }
/// ```
///
/// # How it fits
///
/// [`find_poly`](crate::identify::find_poly) and
/// [`identify_linear`](crate::identify::identify_linear) call this function for two common cases.
/// [`lll_reduce`](crate::lll::lll_reduce) is a related tool for exact whole-number vectors. Method:
/// [Integer relation algorithm](https://en.wikipedia.org/wiki/Integer_relation_algorithm).
///
/// # See also
///
/// - [`find_poly`](crate::identify::find_poly): relation among powers of `x`.
/// - [`identify_linear`](crate::identify::identify_linear): `x` against known constants.
/// - [`lll_reduce`](crate::lll::lll_reduce): reduction of an integer lattice basis.
///
/// # References
///
/// - Ferguson, Bailey and Arno (1999), Analysis of PSLQ, an integer relation finding algorithm; algorithm; no locator yet. No one has read this work for this library yet.
/// - Method steps: `docs/methods/pslq.md#pslq`
pub fn pslq<T: Float>(
    x: &[T],
    max_coeff: i64,
    max_iter: u32,
    rel: &mut [i64],
) -> Result<u32, Error> {
    if !(2..=8).contains(&x.len()) {
        return Err(invalid("x", "must have 2 to 8 entries"));
    }
    for &xi in x {
        check_finite("x", xi)?;
    }
    if rel.len() != x.len() {
        return Err(invalid("rel", "must have one entry per input"));
    }
    if max_coeff < 1 {
        return Err(invalid("max_coeff", "must be at least 1"));
    }
    if let Some(i) = x.iter().position(|&v| v == T::ZERO) {
        rel.fill(0);
        *slot(rel, i)? = 1;
        return Ok(0);
    }
    let mut state = State::new(x)?;
    let n = T::from(u16::try_from(x.len()).map_err(|_| no_value("length outside u16"))?);
    let bound = T::from_i64(max_coeff) * n.sqrt();
    if max_iter > 0 && state.relation(max_coeff, rel)? {
        return Ok(0);
    }
    for it in 1..=max_iter {
        state.step()?;
        if state.relation(max_coeff, rel)? {
            return Ok(it);
        }
        let (_, hmax) = state.diagonal_max(false)?;
        if hmax.partial_cmp(&T::ZERO) != Some(core::cmp::Ordering::Greater) || T::ONE / hmax > bound
        {
            return Err(no_value("no relation within the norm bound"));
        }
    }
    Err(no_value("iteration limit reached"))
}

#[rustfmt::skip]
#[path = "generated/pslq.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::State;

    fn diagonal_state(n: usize) -> State<f64> {
        State {
            n,
            y: [1.0; 8],
            h: [[0.0; 7]; 8],
            b: [[0; 8]; 8],
        }
    }

    #[test]
    fn diagonal_uses_only_n_minus_one_columns() -> Result<(), crate::Error> {
        let mut state = diagonal_state(8);
        if let Some(row) = state.h.get_mut(0) {
            if let Some(v) = row.get_mut(0) {
                *v = 1.0;
            }
        }
        let (index, value) = state.diagonal_max(false)?;
        assert_eq!(index, 0);
        assert_eq!(value.to_bits(), 1.0_f64.to_bits());
        Ok(())
    }

    #[test]
    fn diagonal_and_relation_ties_keep_first() -> Result<(), crate::Error> {
        let mut state = diagonal_state(3);
        if let Some(row) = state.h.get_mut(0) {
            if let Some(v) = row.get_mut(0) {
                *v = 1.0;
            }
        }
        if let Some(row) = state.h.get_mut(1) {
            if let Some(v) = row.get_mut(1) {
                *v = 1.0;
            }
        }
        assert_eq!(state.diagonal_max(false)?.0, 0);
        state.y = [0.0; 8];
        assert_eq!(state.relation_column(), Some(0));
        Ok(())
    }
    #[test]
    fn step_reduces_rows_below_the_swapped_pivot() -> Result<(), crate::Error> {
        let mut state = diagonal_state(2);
        if let Some(row) = state.h.get_mut(0) {
            if let Some(v) = row.get_mut(0) {
                *v = 1.0;
            }
        }
        if let Some(row) = state.h.get_mut(1) {
            if let Some(v) = row.get_mut(0) {
                *v = 0.5;
            }
        }
        if let Some(row) = state.b.get_mut(0) {
            if let Some(v) = row.get_mut(0) {
                *v = 1;
            }
        }
        if let Some(row) = state.b.get_mut(1) {
            if let Some(v) = row.get_mut(1) {
                *v = 1;
            }
        }
        state.step()?;
        assert_eq!(state.b.first(), Some(&[2, 1, 0, 0, 0, 0, 0, 0]));
        Ok(())
    }
}
