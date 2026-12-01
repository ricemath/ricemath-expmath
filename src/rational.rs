//! Best rational approximations of a binary float: the nearest fraction with a bounded
//! denominator, and the fraction with the smallest denominator within a tolerance.
//!
//! Status: planned. Row `BEST-RATIONAL-APPROXIMATION` writes this module and its test file
//! `tests/rational.rs`, and sets `status: implemented` in `spec/rational.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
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
