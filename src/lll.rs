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

/// Index of entry `(r, c)` of a row-major matrix with `cols` columns.
fn ix(cols: usize, r: usize, c: usize) -> usize {
    r * cols + c
}

fn rd(a: &[i64], i: usize) -> Result<i64, Error> {
    a.get(i).copied().ok_or_else(|| no_value("index"))
}

/// `a[d] -= q * a[s]` with checked steps.
fn sub_mul(a: &mut [i64], d: usize, s: usize, q: i64) -> Result<(), Error> {
    let nq = q.checked_neg().ok_or_else(|| no_value("overflow"))?;
    let v = mul_add_i64(nq, rd(a, s)?, rd(a, d)?)?;
    *a.get_mut(d).ok_or_else(|| no_value("index"))? = v;
    Ok(())
}

fn row_sub(a: &mut [i64], cols: usize, d: usize, s: usize, q: i64) -> Result<(), Error> {
    for c in 0..cols {
        sub_mul(a, ix(cols, d, c), ix(cols, s, c), q)?;
    }
    Ok(())
}

fn col_sub(a: &mut [i64], cols: usize, d: usize, s: usize, q: i64) -> Result<(), Error> {
    for r in 0..a.len() / cols {
        sub_mul(a, ix(cols, r, d), ix(cols, r, s), q)?;
    }
    Ok(())
}

fn swap_at(a: &mut [i64], i: usize, j: usize) -> Result<(), Error> {
    if i.max(j) >= a.len() {
        return Err(no_value("index"));
    }
    a.swap(i, j);
    Ok(())
}

fn swap_row_pair(a: &mut [i64], cols: usize, i: usize, j: usize) -> Result<(), Error> {
    for c in 0..cols {
        swap_at(a, ix(cols, i, c), ix(cols, j, c))?;
    }
    Ok(())
}

fn swap_col_pair(a: &mut [i64], cols: usize, i: usize, j: usize) -> Result<(), Error> {
    for r in 0..a.len() / cols {
        swap_at(a, ix(cols, r, i), ix(cols, r, j))?;
    }
    Ok(())
}

fn neg_row(a: &mut [i64], cols: usize, r: usize) -> Result<(), Error> {
    for c in 0..cols {
        let i = ix(cols, r, c);
        let v = rd(a, i)?
            .checked_neg()
            .ok_or_else(|| no_value("overflow"))?;
        *a.get_mut(i).ok_or_else(|| no_value("index"))? = v;
    }
    Ok(())
}

fn check_matrix(a: &[i64], cols: usize) -> Result<usize, Error> {
    if !(1..=MAXN).contains(&cols) {
        return Err(invalid("cols", "must be in 1..=8"));
    }
    if a.len() % cols != 0 || !(1..=MAXN).contains(&(a.len() / cols)) {
        return Err(invalid("a", "length must be cols times 1..=8"));
    }
    if a.iter().any(|&x| x.abs() > (1 << 20)) {
        return Err(invalid("a", "entry above 2^20"));
    }
    Ok(a.len() / cols)
}

/// The row of smallest nonzero `|a[r][col]|` among the rows `from..rows`, or `None`.
fn min_in_col(
    a: &[i64],
    cols: usize,
    rows: usize,
    from: usize,
    col: usize,
) -> Result<Option<usize>, Error> {
    let mut best: Option<(usize, i64)> = None;
    for r in from..rows {
        let v = rd(a, ix(cols, r, col))?
            .checked_abs()
            .ok_or_else(|| no_value("overflow"))?;
        if v != 0 && best.is_none_or(|(_, b)| v < b) {
            best = Some((r, v));
        }
    }
    Ok(best.map(|(r, _)| r))
}

/// Hermite normal form `H = U A` of a small integer matrix, in place; returns the rank.
///
/// `a` is row-major with `cols` columns and `rows = a.len() / cols`. The result is a row echelon
/// form with the nonzero rows first, every pivot positive and every entry above a pivot in
/// `[0, pivot)`. `U` is unimodular, so `H` is unique. Method: for each column, Euclid steps on
/// row pairs leave one nonzero entry (the pivot), a sign fix makes it positive, and a floor
/// reduction of the rows above it follows. Integer steps are checked.
///
/// # Usage
///
/// Use for the canonical row form of a small integer matrix (lattice of the rows).
/// Inputs: `cols` in `1..=8`; `a` row-major with `1..=8` rows; each `|entry| <= 2^20`.
/// Integer input: no float type. The matrix is overwritten.
/// Common mistakes: column-major data; a `cols` that is not the row length.
///
/// # Usage
///
/// Use for the invariant factors of a small integer matrix; `a` is overwritten as work space.
/// Inputs: `cols` in `1..=8`; `a` row-major with `1..=8` rows; each `|entry| <= 2^20`.
/// Integer input: no float type. The matrix is overwritten.
/// Common mistakes: column-major data; a `cols` that is not the row length.
///
/// # Errors
///
/// `invalid("cols")` when `cols` is not in `1..=8`; `invalid("a")` when the length is not a
/// multiple of `cols`, the rows are not in `1..=8`, or an entry has `|x| > 2^20`;
/// `no_value` on an `i64` overflow.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::lll::hermite_normal_form;
/// let mut a = [2, 4, 4, -6];
/// assert_eq!(hermite_normal_form(&mut a, 2), Ok(2));
/// assert_eq!(a, [2, 4, 0, 14]);
/// ```
///
/// # See also
///
/// - [`smith_normal_form`]: the invariant factors.
/// - [`lll_reduce`]: short lattice vectors.
pub fn hermite_normal_form(a: &mut [i64], cols: usize) -> Result<usize, Error> {
    let rows = check_matrix(a, cols)?;
    let mut row = 0_usize;
    for col in 0..cols {
        if row >= rows {
            break;
        }
        while let Some(p) = min_in_col(a, cols, rows, row, col)? {
            swap_row_pair(a, cols, row, p)?;
            let pv = rd(a, ix(cols, row, col))?;
            let mut clean = true;
            for r in row + 1..rows {
                let v = rd(a, ix(cols, r, col))?;
                let q = v.checked_div(pv).ok_or_else(|| no_value("overflow"))?;
                row_sub(a, cols, r, row, q)?;
                clean &= rd(a, ix(cols, r, col))? == 0;
            }
            if clean {
                if pv < 0 {
                    neg_row(a, cols, row)?;
                }
                let pv = pv.checked_abs().ok_or_else(|| no_value("overflow"))?;
                for r in 0..row {
                    let q = rd(a, ix(cols, r, col))?.div_euclid(pv);
                    row_sub(a, cols, r, row, q)?;
                }
                row += 1;
                break;
            }
        }
    }
    Ok(row)
}

/// The smallest nonzero `|entry|` of the block `t.., t..`, as `(row, col)`.
fn min_block(a: &[i64], cols: usize, t: usize) -> Result<Option<(usize, usize)>, Error> {
    let mut best: Option<(usize, usize, i64)> = None;
    for r in t..a.len() / cols {
        for c in t..cols {
            let v = rd(a, ix(cols, r, c))?
                .checked_abs()
                .ok_or_else(|| no_value("overflow"))?;
            if v != 0 && best.is_none_or(|(_, _, b)| v < b) {
                best = Some((r, c, v));
            }
        }
    }
    Ok(best.map(|(r, c, _)| (r, c)))
}

/// Clears row `t` and column `t` against the pivot; `true` when both are clean.
fn clear_cross(a: &mut [i64], cols: usize, t: usize) -> Result<bool, Error> {
    let pv = rd(a, ix(cols, t, t))?;
    let mut clean = true;
    for r in t + 1..a.len() / cols {
        let q = rd(a, ix(cols, r, t))?
            .checked_div(pv)
            .ok_or_else(|| no_value("overflow"))?;
        row_sub(a, cols, r, t, q)?;
        clean &= rd(a, ix(cols, r, t))? == 0;
    }
    for c in t + 1..cols {
        let q = rd(a, ix(cols, t, c))?
            .checked_div(pv)
            .ok_or_else(|| no_value("overflow"))?;
        col_sub(a, cols, c, t, q)?;
        clean &= rd(a, ix(cols, t, c))? == 0;
    }
    Ok(clean)
}

/// A row of the block below `t` with an entry not divisible by the pivot.
fn bad_row(a: &[i64], cols: usize, t: usize) -> Result<Option<usize>, Error> {
    let pv = rd(a, ix(cols, t, t))?;
    for r in t + 1..a.len() / cols {
        for c in t + 1..cols {
            if rd(a, ix(cols, r, c))?
                .checked_rem(pv)
                .ok_or_else(|| no_value("overflow"))?
                != 0
            {
                return Ok(Some(r));
            }
        }
    }
    Ok(None)
}

/// Smith normal form diagonal of a small integer matrix; returns the rank.
///
/// `a` is row-major with `cols` columns and is used as work space. `diag` receives
/// `d_1 .. d_min(rows, cols)` with `d_i > 0` for `i <= rank`, `d_i | d_(i+1)`, and `d_i = 0`
/// after the rank. The form is unique. Method: pivot on the smallest `|entry|` of the block,
/// reduce its row and column by Euclid steps, then add a row with an entry not divisible by the
/// pivot and repeat. Integer steps are checked.
///
/// # Usage
///
/// Use for the invariant factors of a small integer matrix; `a` is overwritten as work space.
/// Inputs: `cols` in `1..=8`; `a` row-major with `1..=8` rows; each `|entry| <= 2^20`;
/// `diag` of length at least `min(rows, cols)`. Integer input: no float type.
/// Common mistakes: column-major data; a `diag` that is too short.
///
/// # Errors
///
/// `invalid("cols")` when `cols` is not in `1..=8`; `invalid("a")` when the length is not a
/// multiple of `cols`, the rows are not in `1..=8`, or an entry has `|x| > 2^20`;
/// `invalid("diag")` when `diag.len() < min(rows, cols)`; `no_value` on an `i64` overflow.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::lll::smith_normal_form;
/// let mut a = [2, 4, 4, -6];
/// let mut d = [0; 2];
/// assert_eq!(smith_normal_form(&mut a, 2, &mut d), Ok(2));
/// assert_eq!(d, [2, 14]);
/// ```
///
/// # See also
///
/// - [`hermite_normal_form`]: the row echelon form.
/// - [`lll_reduce`]: short lattice vectors.
pub fn smith_normal_form(a: &mut [i64], cols: usize, diag: &mut [i64]) -> Result<usize, Error> {
    let rows = check_matrix(a, cols)?;
    let m = rows.min(cols);
    if diag.len() < m {
        return Err(invalid("diag", "length must be at least min(rows, cols)"));
    }
    let mut rank = 0_usize;
    for t in 0..m {
        while let Some((r, c)) = min_block(a, cols, t)? {
            swap_row_pair(a, cols, t, r)?;
            swap_col_pair(a, cols, t, c)?;
            if !clear_cross(a, cols, t)? {
                continue;
            }
            let Some(r) = bad_row(a, cols, t)? else {
                rank += 1;
                break;
            };
            row_sub(a, cols, t, r, -1)?;
        }
    }
    for (t, d) in diag.iter_mut().take(m).enumerate() {
        *d = rd(a, ix(cols, t, t))?
            .checked_abs()
            .ok_or_else(|| no_value("overflow"))?;
    }
    Ok(rank)
}

fn check_system(a: &[i64], cols: usize) -> Result<usize, Error> {
    if cols == 0 {
        return Err(invalid("cols", "must be positive"));
    }
    let rows = a.len() / cols;
    if a.len() % cols != 0 || rows == 0 || cols > MAXN || rows > MAXN - cols {
        return Err(invalid("a", "requires rows >= 1 and rows + cols <= 8"));
    }
    if a.iter().any(|v| !(-(1 << 20)..=1 << 20).contains(v)) {
        return Err(invalid("a", "entry above 2^20"));
    }
    Ok(rows)
}

/// Canonical Hermite form of `[A^T | I]`; rank refers only to the first `rows` columns.
fn system_form(a: &[i64], cols: usize, rows: usize) -> Result<([i64; 64], usize), Error> {
    let width = rows + cols;
    let mut m = [0; 64];
    for i in 0..cols {
        for j in 0..rows {
            *m.get_mut(ix(width, i, j))
                .ok_or_else(|| no_value("index"))? = rd(a, ix(cols, j, i))?;
        }
        *m.get_mut(ix(width, i, rows + i))
            .ok_or_else(|| no_value("index"))? = 1;
    }
    hermite_normal_form(
        m.get_mut(..cols * width).ok_or_else(|| no_value("index"))?,
        width,
    )?;
    let mut rank = 0;
    for i in 0..cols {
        if (0..rows).any(|j| rd(&m, ix(width, i, j)).is_ok_and(|v| v != 0)) {
            rank += 1;
        }
    }
    Ok((m, rank))
}

/// Return a canonical row basis of the integer kernel of `a`.
///
/// # Usage
///
/// `a` is row-major with `cols` columns, at least one row, `rows + cols <= 8`, and
/// entries of magnitude at most `2^20`. Supply at least `cols * cols` output entries.
/// The first `d * cols` entries hold the basis; all remaining entries are zero.
/// The Hermite form of `[A^T | I]` supplies the zero-left rows, including their canonical
/// right parts. All arithmetic is checked and no allocation is performed.
///
/// # Errors
///
/// Checks, in order: `invalid("cols")` for zero columns; `invalid("a")` for bad shape
/// or entries; `invalid("kernel")` for a short output. Returns `NoValue` on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::lll::integer_kernel;
/// let mut k = [0; 4];
/// let d = integer_kernel(&[2, 3], 2, &mut k).unwrap();
/// assert_eq!(d, 1);
/// assert_eq!(2 * k[0] + 3 * k[1], 0);
/// ```
///
/// # See also
///
/// [`solve_integer`], [`hermite_normal_form`].
pub fn integer_kernel(a: &[i64], cols: usize, kernel: &mut [i64]) -> Result<usize, Error> {
    let rows = check_system(a, cols)?;
    if kernel.len() < cols * cols {
        return Err(invalid("kernel", "length must be at least cols squared"));
    }
    let (m, rank) = system_form(a, cols, rows)?;
    kernel.fill(0);
    for i in rank..cols {
        for j in 0..cols {
            *kernel
                .get_mut(ix(cols, i - rank, j))
                .ok_or_else(|| no_value("index"))? = rd(&m, ix(rows + cols, i, rows + j))?;
        }
    }
    Ok(cols - rank)
}

/// Find one canonical integer solution of `A x = b`.
///
/// # Usage
///
/// `a` is row-major with `cols` columns, at least one row, `rows + cols <= 8`, and
/// entries of magnitude at most `2^20`. Supply `rows` entries of `b` with the same bound
/// and at least `cols` entries of `x`; entries beyond `cols` are zeroed on success.
/// The Hermite form `[H | U]` of `[A^T | I]` gives the solution by exact forward
/// substitution at the pivots of `H`, followed by `x = z U`. Free coordinates of `z`
/// are zero. Each equation is checked before returning. No allocation is performed.
///
/// # Errors
///
/// Checks, in order: `invalid("cols")` for zero columns; `invalid("a")` for bad shape
/// or entries; `invalid("b")` for wrong length or entries; `invalid("x")` for short output.
/// Returns `NoValue` on overflow or when no integer solution exists.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::lll::solve_integer;
/// let mut x = [0; 2];
/// solve_integer(&[2, 3], 2, &[1], &mut x).unwrap();
/// assert_eq!(2 * x[0] + 3 * x[1], 1);
/// ```
///
/// # See also
///
/// [`integer_kernel`], [`hermite_normal_form`].
pub fn solve_integer(a: &[i64], cols: usize, b: &[i64], x: &mut [i64]) -> Result<(), Error> {
    let rows = check_system(a, cols)?;
    if b.len() != rows || b.iter().any(|v| !(-(1 << 20)..=1 << 20).contains(v)) {
        return Err(invalid(
            "b",
            "requires rows entries of magnitude at most 2^20",
        ));
    }
    if x.len() < cols {
        return Err(invalid("x", "length must be at least cols"));
    }
    let (m, rank) = system_form(a, cols, rows)?;
    let width = rows + cols;
    let mut z = [0_i64; MAXN];
    for i in 0..rank {
        for j in 0..rows {
            let pivot = rd(&m, ix(width, i, j))?;
            if pivot == 0 {
                continue;
            }
            let mut residual = rd(b, j)?;
            for (l, &v) in z.iter().enumerate().take(i) {
                let product = v
                    .checked_mul(rd(&m, ix(width, l, j))?)
                    .ok_or_else(|| no_value("overflow"))?;
                residual = residual
                    .checked_sub(product)
                    .ok_or_else(|| no_value("overflow"))?;
            }
            if residual.checked_rem(pivot) != Some(0) {
                return Err(no_value("no integer solution"));
            }
            *z.get_mut(i).ok_or_else(|| no_value("index"))? = residual
                .checked_div(pivot)
                .ok_or_else(|| no_value("overflow"))?;
            break;
        }
    }
    for j in 0..width {
        let mut value = 0;
        for (i, &v) in z.iter().enumerate().take(rank) {
            value = mul_add_i64(v, rd(&m, ix(width, i, j))?, value)?;
        }
        if j < rows {
            if value != rd(b, j)? {
                return Err(no_value("no integer solution"));
            }
        } else {
            *x.get_mut(j - rows).ok_or_else(|| no_value("index"))? = value;
        }
    }
    x.get_mut(cols..).ok_or_else(|| no_value("index"))?.fill(0);
    Ok(())
}
