//! Constant recognition with PSLQ: the minimal integer polynomial of an algebraic number, and
//! a value as a rational combination of given constants.
//!
//! Status: planned. Row `IDENTIFY-POLY-AND-LINEAR` writes this module and its test file
//! `tests/identify.rs`, and sets `status: implemented` in `spec/identify.yaml`. It needs
//! `crate::pslq::pslq` (row `PSLQ-INTEGER-RELATIONS`). Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn find_poly<T: Float>(x: T, max_coeff: i64, max_iter: u32, coeffs: &mut [i64]) -> Result<(), Error>
//! pub fn identify_linear<T: Float>(x: T, basis: &[T], max_coeff: i64, max_iter: u32, coeffs: &mut [i64]) -> Result<(), Error>
//! ```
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
