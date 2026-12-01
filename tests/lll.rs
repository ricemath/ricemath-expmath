//! Tests of LLL reduction: replay of every fixture row and route P properties.

mod common;

use common::{Case, Out};
use ricemath_expmath::lll::lll_reduce;
use ricemath_expmath::{Error, Float};

/// One case: `args` = `dim, b_0[0], ...`; result `[swaps, basis...]`.
fn lll_case(c: &Case) -> Result<Vec<Out>, Error> {
    let mut b = c.ints(1, c.len());
    let swaps = lll_reduce(&mut b, c.size(0))?;
    let mut v = vec![Out::from(swaps)];
    v.extend(b.iter().map(|&e| Out::from(e)));
    Ok(v)
}

#[test]
fn replay_f64_and_f32() {
    let r = common::replay::<f64, _>("lll_reduce", lll_case).unwrap();
    assert_eq!((r.rows, r.error_rows), (212, 8));
    let r = common::replay::<f32, _>("lll_reduce", lll_case).unwrap();
    assert_eq!((r.rows, r.error_rows), (212, 8));
}

fn gs(b: &[i64], dim: usize) -> (Vec<Vec<f64>>, Vec<f64>) {
    let mut vs: Vec<Vec<f64>> = Vec::new();
    let mut bb = Vec::new();
    let mut mus = Vec::new();
    for (i, r) in b.chunks(dim).enumerate() {
        let mut v: Vec<f64> = r.iter().map(|&x| <f64 as Float>::from_i64(x)).collect();
        for j in 0..i {
            let m = r
                .iter()
                .zip(&vs[j])
                .map(|(&x, y)| <f64 as Float>::from_i64(x) * y)
                .sum::<f64>()
                / bb[j];
            mus.push(m);
            let w = vs[j].clone();
            for (t, u) in v.iter_mut().zip(w) {
                *t -= m * u;
            }
        }
        bb.push(v.iter().map(|x| x * x).sum());
        vs.push(v);
    }
    (vs, bb)
}

fn mu_of(b: &[i64], dim: usize, i: usize, j: usize) -> f64 {
    let (vs, bb) = gs(b, dim);
    let r = &b[i * dim..(i + 1) * dim];
    // recompute mu[i][j] = (b_i . v_j) / B_j
    r.iter()
        .zip(&vs[j])
        .map(|(&x, y)| <f64 as Float>::from_i64(x) * y)
        .sum::<f64>()
        / bb[j]
}

fn det(m: &[Vec<i128>]) -> i128 {
    if m.len() == 1 {
        return m[0][0];
    }
    let mut s = 0;
    for c in 0..m.len() {
        let minor: Vec<Vec<i128>> = m[1..]
            .iter()
            .map(|r| {
                r.iter()
                    .enumerate()
                    .filter(|&(k, _)| k != c)
                    .map(|(_, &x)| x)
                    .collect()
            })
            .collect();
        let t = m[0][c] * det(&minor);
        s += if c % 2 == 0 { t } else { -t };
    }
    s
}

fn absdet(b: &[i64], dim: usize) -> i128 {
    let m: Vec<Vec<i128>> = b
        .chunks(dim)
        .map(|r| r.iter().map(|&x| i128::from(x)).collect())
        .collect();
    det(&m).abs()
}

#[test]
fn route_p_reduced_and_det() {
    for (mut b, dim) in [
        (vec![1_i64, 1, 1, -1, 0, 2, 3, 5, 7], 3),
        (vec![201, 37, 1648, 297], 2),
    ] {
        let d0 = absdet(&b, dim);
        lll_reduce(&mut b, dim).unwrap();
        let (_, bb) = gs(&b, dim);
        for k in 1..b.len() / dim {
            for j in 0..k {
                assert!(mu_of(&b, dim, k, j).abs() <= 0.5 + 1e-9);
            }
            let m = mu_of(&b, dim, k, k - 1);
            assert!(bb[k] >= (0.75 - m * m) * bb[k - 1]);
        }
        assert_eq!(absdet(&b, dim), d0);
    }
}

#[test]
fn route_p_identity_and_idempotent() {
    let mut id = [0_i64; 16];
    for i in 0..4 {
        id[i * 5] = 1;
    }
    let copy = id;
    assert_eq!(lll_reduce(&mut id, 4).unwrap(), 0);
    assert_eq!(id, copy);
    let mut b = [201_i64, 37, 1648, 297];
    lll_reduce(&mut b, 2).unwrap();
    let once = b;
    assert_eq!(lll_reduce(&mut b, 2).unwrap(), 0);
    assert_eq!(b, once);
}

#[test]
fn route_p_errors() {
    assert!(matches!(
        lll_reduce(&mut [1, 2, 2, 4], 2),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        lll_reduce(&mut [1, 2], 0),
        Err(Error::InvalidInput { name: "dim", .. })
    ));
    assert!(matches!(
        lll_reduce(&mut [(1 << 20) + 1, 0], 2),
        Err(Error::InvalidInput { name: "basis", .. })
    ));
}
