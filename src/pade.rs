//! Pade approximants: the rational function `P_L(x) / Q_M(x)` whose Taylor series agrees with
//! a given series up to the power `L + M`, and its value at a point.
//!
//! Status: planned. Row `PADE-APPROXIMANTS` writes this module and its test file
//! `tests/pade.rs`, and sets `status: implemented` in `spec/pade.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn pade<T: Float>(c: &[T], num: &mut [T], den: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn pade_eval<T: Float>(num: &[T], den: &[T], x: T) -> Result<T, Error>
//! ```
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
