//! Lattice basis reduction by the Lenstra-Lenstra-Lovasz algorithm (`delta = 3/4`) for small
//! integer bases.
//!
//! Status: planned. Row `LLL-LATTICE-REDUCTION` writes this module and its test file
//! `tests/lll.rs`, and sets `status: implemented` in `spec/lll.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn lll_reduce(basis: &mut [i64], dim: usize) -> Result<u32, Error>
//! ```
//!
//! `basis` holds `n` vectors of length `dim`, vector after vector (row-major). The function
//! reduces it in place and returns the number of swaps. The result spans the same lattice, is
//! size reduced (`|mu[i][j]| <= 1/2`) and meets the Lovasz test with `delta = 3/4`.
//!
//! Inputs, checked first in this order: `1 <= dim <= 8` (`invalid("dim", ..)`);
//! `basis.len()` a multiple of `dim` with `1 <= n <= 8` (`"basis"`); every
//! `|basis[i]| <= 2^20` (`"basis"`).
//!
//! Method (design point E10 of `PLAN.md`; the decisions are those of the exact rational
//! algorithm: the fixtures hold only cases where each decision is more than `1e-9` from a
//! tie, so any `f64` Gram-Schmidt with the operations below takes the same decisions):
//!
//! 1. Gram-Schmidt in `f64` from the integer vectors `b_i` (recomputed after each change of
//!    the basis; fixed arrays `[[f64; 8]; 8]`): for `i = 0..n`: `v = b_i`; for `j < i`:
//!    `mu[i][j] = (b_i . v_j) / B[j]`, `v = v - mu[i][j] v_j`; `v_i = v`, `B[i] = v . v`. When
//!    `B[i] <= 2^-40 (b_i . b_i)` the vectors are dependent (or `b_i = 0`): `no_value(..)`.
//! 2. `k = 1`, `swaps = 0`. While `k < n`: `q = round(mu[k][k-1])` (`Float::round_to_i64`,
//!    halfway away from 0); when `q != 0`: `b_k = b_k - q b_(k-1)` and recompute. When
//!    `B[k] < (3/4 - mu[k][k-1]^2) B[k-1]`: swap `b_k` and `b_(k-1)`, `swaps += 1`, recompute,
//!    `k = max(k - 1, 1)`. Else: for `j = k-2` down to 0: `q = round(mu[k][j])`; when `q != 0`:
//!    `b_k = b_k - q b_j` and recompute; then `k = k + 1`.
//! 3. Integer updates use checked `i64` arithmetic: an overflow gives `no_value(..)`.
//!
//! Fixture rows (both files hold the same rows: the function has no float type): `args` =
//! `dim, b_0[0], ..., b_(n-1)[dim-1]`; result vector `[swaps, reduced basis row-major...]`
//! (exact integer rows).
