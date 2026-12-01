//! Quadratic irrationals: the periodic continued fraction of `sqrt(n)` and the fundamental
//! solution of the Pell equation `x^2 - n y^2 = 1`.
//!
//! Status: planned. Row `SQRT-PERIOD-AND-PELL` writes this module and its test file
//! `tests/quadratic.rs`, and sets `status: implemented` in `spec/quadratic.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn sqrt_cf(n: u64, terms: &mut [u64]) -> (u64, usize)
//! pub fn pell(n: u64) -> Result<(u64, u64), Error>
//! ```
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
