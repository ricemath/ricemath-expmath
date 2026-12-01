//! Lattice basis reduction by the Lenstra-Lenstra-Lovasz algorithm (`delta = 3/4`) for small
//! integer bases.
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

use crate::Float;
use crate::error::{Error, invalid, mul_add_i64, no_value};

const MAXN: usize = 8;
/// `2^-40`, the dependence threshold of the Gram-Schmidt step.
const TINY: f64 = 9.094_947_017_729_282e-13;

struct Gs {
    mu: [f64; 64],
    bb: [f64; 8],
    v: [f64; 64],
}

fn at(a: &[f64], i: usize, j: usize) -> f64 {
    a.get(i * MAXN + j).copied().unwrap_or(0.0)
}

fn put(a: &mut [f64], i: usize, j: usize, x: f64) {
    if let Some(e) = a.get_mut(i * MAXN + j) {
        *e = x;
    }
}

fn row(b: &[i64], dim: usize, i: usize) -> Result<&[i64], Error> {
    let end = i
        .checked_add(1)
        .and_then(|k| k.checked_mul(dim))
        .ok_or_else(|| no_value("index"))?;
    b.get(i * dim..end).ok_or_else(|| no_value("index"))
}

fn dot_iv(b: &[i64], v: &[f64], dim: usize) -> f64 {
    b.iter()
        .zip(v.iter().take(dim))
        .map(|(&x, &y)| <f64 as Float>::from_i64(x) * y)
        .sum()
}

fn gram_schmidt(b: &[i64], dim: usize, n: usize) -> Result<Gs, Error> {
    let mut g = Gs {
        mu: [0.0; 64],
        bb: [0.0; 8],
        v: [0.0; 64],
    };
    for i in 0..n {
        let bi = row(b, dim, i)?;
        let mut v = [0.0_f64; 8];
        for (t, &x) in v.iter_mut().zip(bi.iter()) {
            *t = <f64 as Float>::from_i64(x);
        }
        for j in 0..i {
            let vj: [f64; 8] = {
                let mut w = [0.0; 8];
                for (t, d) in w.iter_mut().enumerate() {
                    *d = at(&g.v, j, t);
                }
                w
            };
            let bj = g.bb.get(j).copied().unwrap_or(0.0);
            let m = dot_iv(bi, &vj, dim) / bj;
            put(&mut g.mu, i, j, m);
            for (t, &w) in v.iter_mut().zip(vj.iter()) {
                *t -= m * w;
            }
        }
        let bn: f64 = v.iter().map(|&x| x * x).sum();
        let own: f64 = bi
            .iter()
            .map(|&x| <f64 as Float>::from_i64(x))
            .map(|x| x * x)
            .sum();
        if bn.is_nan() || bn <= TINY * own {
            return Err(no_value("dependent vectors"));
        }
        for (t, &x) in v.iter().enumerate() {
            put(&mut g.v, i, t, x);
        }
        if let Some(e) = g.bb.get_mut(i) {
            *e = bn;
        }
    }
    Ok(g)
}

/// `b_k = b_k - q b_j` with checked arithmetic.
fn sub_row(b: &mut [i64], dim: usize, k: usize, j: usize, q: i64) -> Result<(), Error> {
    let nq = q.checked_neg().ok_or_else(|| no_value("overflow"))?;
    let src: [i64; 8] = {
        let mut a = [0_i64; 8];
        for (d, &s) in a.iter_mut().zip(row(b, dim, j)?.iter()) {
            *d = s;
        }
        a
    };
    let dst = b
        .get_mut(k * dim..(k + 1) * dim)
        .ok_or_else(|| no_value("index"))?;
    for (d, &s) in dst.iter_mut().zip(src.iter()) {
        *d = mul_add_i64(nq, s, *d)?;
    }
    Ok(())
}

fn swap_rows(b: &mut [i64], dim: usize, k: usize) -> Result<(), Error> {
    let (head, tail) = b.split_at_mut(k * dim);
    let a = head
        .get_mut((k - 1) * dim..)
        .ok_or_else(|| no_value("index"))?;
    let c = tail.get_mut(..dim).ok_or_else(|| no_value("index"))?;
    a.swap_with_slice(c);
    Ok(())
}

fn round_mu(m: f64) -> Result<i64, Error> {
    <f64 as Float>::round_to_i64(m).ok_or_else(|| no_value("overflow"))
}

/// LLL reduction (`delta = 3/4`) of `n <= 8` integer vectors of length `dim`, in place.
///
/// Size reduction uses `q = round(mu_(k,k-1))`; vectors are swapped when
/// `B_k < (3/4 - mu_(k,k-1)^2) B_(k-1)`. Returns the number of swaps.
///
/// # Usage
///
/// Use for short vectors of a small integer lattice. Use [`pslq`](crate::pslq::pslq) for floats.
/// Inputs: `1 <= dim <= 8`; `basis` row-major, `n` vectors with `1 <= n <= 8`;
/// each `|entry| <= 2^20`. The vectors must be independent. The basis is overwritten.
/// Integer input: no float type.
/// Common mistakes: column-major data; passing the number of vectors as `dim`.
///
/// # Errors
///
/// `InvalidInput` `"dim"` for `dim` outside `1..=8`; `InvalidInput` `"basis"` for a length that is
/// not a multiple of `dim` with `1..=8` vectors, or an entry above `2^20` in magnitude; `NoValue`
/// for dependent vectors (including a zero vector) or an `i64` overflow.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::lll_reduce;
///
/// fn main() -> Result<(), ricemath_expmath::Error> {
///     let mut b = [1_i64, 0, 5, 1]; // vectors (1, 0) and (5, 1)
///     let swaps = lll_reduce(&mut b, 2)?;
///     assert_eq!(swaps, 0);
///     assert_eq!(b, [1, 0, 0, 1]);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`pslq`](crate::pslq::pslq): integer relations of float values.
pub fn lll_reduce(basis: &mut [i64], dim: usize) -> Result<u32, Error> {
    if !(1..=MAXN).contains(&dim) {
        return Err(invalid("dim", "must be in 1..=8"));
    }
    if basis.len() % dim != 0 || !(1..=MAXN).contains(&(basis.len() / dim)) {
        return Err(invalid("basis", "length must be dim times 1..=8"));
    }
    if basis.iter().any(|&x| x.abs() > (1 << 20)) {
        return Err(invalid("basis", "entry above 2^20"));
    }
    let n = basis.len() / dim;
    let mut g = gram_schmidt(basis, dim, n)?;
    let mut swaps = 0_u32;
    let mut k = 1_usize;
    while k < n {
        let q = round_mu(at(&g.mu, k, k - 1))?;
        if q != 0 {
            sub_row(basis, dim, k, k - 1, q)?;
            g = gram_schmidt(basis, dim, n)?;
        }
        let m = at(&g.mu, k, k - 1);
        let bk = g.bb.get(k).copied().unwrap_or(0.0);
        let bp = g.bb.get(k - 1).copied().unwrap_or(0.0);
        if bk < (0.75 - m * m) * bp {
            swap_rows(basis, dim, k)?;
            swaps = swaps.checked_add(1).ok_or_else(|| no_value("overflow"))?;
            g = gram_schmidt(basis, dim, n)?;
            k = (k - 1).max(1);
        } else {
            for j in (0..k.saturating_sub(1)).rev() {
                let q = round_mu(at(&g.mu, k, j))?;
                if q != 0 {
                    sub_row(basis, dim, k, j, q)?;
                    g = gram_schmidt(basis, dim, n)?;
                }
            }
            k += 1;
        }
    }
    Ok(swaps)
}
