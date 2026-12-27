//! Checks of the starting equations of the derivations in `docs/methods/`.
//!
//! No value is typed from a table: each test builds an input, calls the function and checks an
//! identity that the derivation proves, with an independent calculation in the test.

use ricemath_expmath::contfrac::convergents;
use ricemath_expmath::pade::{series_exp, series_log, series_reciprocal};
use ricemath_expmath::quadratic::{pell, pell_nth, sqrt_cf};
use ricemath_expmath::rational::farey_neighbors;

/// Small index as a float, without a lossy cast.
fn fl(k: usize) -> f64 {
    f64::from(u32::try_from(k).unwrap())
}

const F: [f64; 6] = [0.5, 0.7, -0.2, 0.4, 0.1, -0.3];

/// `f g = 1` coefficient by coefficient (derivation of `series_reciprocal`).
#[test]
fn series_reciprocal_residual() {
    let mut g = [0.0_f64; 6];
    series_reciprocal(&F, &mut g).unwrap();
    for n in 0..6 {
        let s: f64 = (0..=n).map(|k| F[k] * g[n - k]).sum();
        let want = if n == 0 { 1.0 } else { 0.0 };
        assert!((s - want).abs() < 1e-12, "n = {n}: {s}");
    }
}

/// `n E_n = sum k f_k E_(n-k)` (derivation of `series_exp`).
#[test]
fn series_exp_residual() {
    let mut e = [0.0_f64; 6];
    series_exp(&F, &mut e).unwrap();
    assert!((e[0] - F[0].exp()).abs() < 1e-14);
    for n in 1..6 {
        let s: f64 = (1..=n).map(|k| fl(k) * F[k] * e[n - k]).sum();
        assert!((fl(n) * e[n] - s).abs() < 1e-12, "n = {n}");
    }
}

/// `f L' = f'`, that is `sum k L_k f_(n-k) = n f_n` (derivation of `series_log`).
#[test]
fn series_log_residual() {
    let mut l = [0.0_f64; 6];
    series_log(&F, &mut l).unwrap();
    assert!((l[0] - F[0].ln()).abs() < 1e-14);
    for n in 1..6 {
        let s: f64 = (1..=n).map(|k| fl(k) * l[k] * F[n - k]).sum();
        assert!((s - fl(n) * F[n]).abs() < 1e-12, "n = {n}");
    }
}

/// `p_k q_(k-1) - p_(k-1) q_k = (-1)^(k-1)` (derivation of `convergents`).
#[test]
fn convergent_determinant() {
    let terms = [3_i64, 7, 15, 1, 292, 1, 1, 1, 2];
    let (mut p, mut q) = ([0_i64; 9], [0_i64; 9]);
    convergents(&terms, &mut p, &mut q).unwrap();
    for k in 1..terms.len() {
        let det = i128::from(p[k]) * i128::from(q[k - 1]) - i128::from(p[k - 1]) * i128::from(q[k]);
        let sign = if k % 2 == 1 { 1 } else { -1 };
        assert_eq!(det, sign, "k = {k}");
    }
}

/// `p_k^2 - n q_k^2 = (-1)^(k+1) Q_(k+1)` with `Q` from the state recurrence, and the first
/// solution of the Pell equation at the end of the period (derivation of `pell`).
#[test]
fn pell_norm_of_convergents() {
    for n in [13_u64, 61, 94] {
        let mut t = [0_u64; 64];
        let (a0, r) = sqrt_cf(n, &mut t);
        let mut all = vec![i64::try_from(a0).unwrap()];
        all.extend(t[..r].iter().map(|&v| i64::try_from(v).unwrap()));
        all.extend(t[..r].iter().map(|&v| i64::try_from(v).unwrap()));
        let (mut p, mut q) = (vec![0_i64; all.len()], vec![0_i64; all.len()]);
        convergents(&all, &mut p, &mut q).unwrap();
        // States (P, Q) of the complete quotients.
        let (mut pp, mut qq) = (0_i128, 1_i128);
        let nn = i128::from(n);
        let root = i128::from(a0);
        for k in 0..all.len() - 1 {
            let a = (root + pp) / qq;
            pp = a * qq - pp;
            qq = (nn - pp * pp) / qq;
            let norm = i128::from(p[k]).pow(2) - nn * i128::from(q[k]).pow(2);
            let sign = if k % 2 == 0 { -1 } else { 1 };
            assert_eq!(norm, sign * qq, "n = {n}, k = {k}");
        }
        let (x, y) = pell(n).unwrap();
        let norm = i128::from(x).pow(2) - nn * i128::from(y).pow(2);
        assert_eq!(norm, 1);
        let (x2, y2) = pell_nth(n, 2).unwrap();
        assert_eq!(u128::from(x2), 2 * u128::from(x).pow(2) - 1);
        assert_eq!(u128::from(y2), 2 * u128::from(x) * u128::from(y));
    }
}

/// Neighbours in `F_n` have determinant 1 and denominators with `b + q > n` (derivation of
/// `farey_neighbors`).
#[test]
fn farey_neighbours_are_adjacent() {
    for (p, q, n) in [(3_i64, 7_u32, 20_u32), (-5, 12, 30), (1, 2, 9), (2, 5, 5)] {
        let ((a, b), (c, d)) = farey_neighbors(p, q, n).unwrap();
        let (p, q) = (i128::from(p), i128::from(q));
        let (a, b, c, d) = (i128::from(a), i128::from(b), i128::from(c), i128::from(d));
        assert_eq!(p * b - a * q, 1);
        assert_eq!(c * q - p * d, 1);
        assert!(b <= i128::from(n) && b + q > i128::from(n));
        assert!(d <= i128::from(n) && d + q > i128::from(n));
    }
}

/// Gram entries of two integer rows, independently of the floating projections in the library.
fn pair_gram(basis: &[i64], dim: usize) -> (i128, i128, i128) {
    let (a, b) = basis.split_at(dim);
    let dot = |x: &[i64], y: &[i64]| {
        x.iter()
            .zip(y)
            .map(|(&u, &v)| i128::from(u) * i128::from(v))
            .sum::<i128>()
    };
    (dot(a, a), dot(a, b), dot(b, b))
}

/// Given independent integer pairs, when reduced, then exact projection equations,
/// size reduction, the adjacent condition, and the Gram determinant are preserved.
#[test]
fn lll_projection_equations_and_reduction() {
    for (mut basis, dim) in [
        (vec![4_i64, 1, 1, 1], 2), // swap and subsequent size reduction
        (vec![2, 1, 0, 3, -1, 1], 3), // rectangular basis
        (vec![2, 0, 1, 2], 2), // positive halfway projection
        (vec![2, 0, -1, 2], 2), // negative halfway projection
        (vec![2, 0, 0, 1, 1, 1], 3), // equality in the adjacent condition
        (vec![1, 0, 5, 1], 2), // size reduction without a swap
    ] {
        let (a0, h0, c0) = pair_gram(&basis, dim);
        let determinant = a0 * c0 - h0 * h0;
        assert!(determinant > 0);
        ricemath_expmath::lll_reduce(&mut basis, dim).unwrap();
        let (a, h, c) = pair_gram(&basis, dim);
        assert_eq!(a * c - h * h, determinant);
        assert!(2 * h.abs() <= a, "size reduction: {basis:?}");
        // For two rows, B[1] + mu[1][0]^2 B[0] = |b_1|^2 = c.
        assert!(4 * c >= 3 * a, "adjacent condition: {basis:?}");
        let (first, second) = basis.split_at(dim);
        // w = a v_1 = a b_1 - h b_0 avoids division and all floating rounding.
        let w: Vec<i128> = first
            .iter()
            .zip(second)
            .map(|(&u, &v)| a * i128::from(v) - h * i128::from(u))
            .collect();
        let orthogonality: i128 = w
            .iter()
            .zip(first)
            .map(|(&v, &u)| v * i128::from(u))
            .sum();
        assert_eq!(orthogonality, 0);
        let norm: i128 = w.iter().map(|&v| v * v).sum();
        assert_eq!(norm, a * determinant);
        let once = basis.clone();
        assert_eq!(ricemath_expmath::lll_reduce(&mut basis, dim).unwrap(), 0);
        assert_eq!(basis, once);
    }
}
