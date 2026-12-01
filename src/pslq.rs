//! Integer relations by the PSLQ algorithm in the float type: integers `m_i`, not all 0, with
//! `m_1 x_1 + ... + m_n x_n = 0` to the precision of the type.
//!
//! Status: planned. Row `PSLQ-INTEGER-RELATIONS` writes this module and its test file
//! `tests/pslq.rs`, and sets `status: implemented` in `spec/pslq.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn pslq<T: Float>(x: &[T], max_coeff: i64, max_iter: u32, rel: &mut [i64]) -> Result<u32, Error>
//! ```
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
//! 2. Reduction of the pair `(i, j)`: `q = round(H[i][j] / H[j][j])` (`Float::round`, halfway
//!    away from 0); `q` not finite or outside `i64` gives `no_value(..)`; when `q != 0`:
//!    `y[j] = y[j] + q * y[i]`; `H[i][k] = H[i][k] - q * H[j][k]` for `k = 0..=j`; and for each
//!    row `r` of `B`: `B[r][j] = B[r][j] + q * B[r][i]` (checked `i64`, overflow gives
//!    `no_value(..)`). The full reduction: for `i = 1..n`, for `j = i-1` down to 0.
//! 3. Iteration `it = 1..=max_iter`:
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
