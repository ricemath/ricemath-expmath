//! Tests for the mutants not caught in `src/rational.rs` and `src/float.rs`.
//!
//! The other mutants not caught in `src/rational.rs`, `src/float.rs`, `src/quadratic.rs`,
//! `src/pslq.rs`, `src/contfrac.rs` and `src/identify.rs` are equivalent; see
//! `docs/mutants/8-rational-float.md`. Reference values are exact mathematics: the
//! determinant identity of Farey neighbors, exact distances between fractions, and the
//! integer values one and minus one.

use ricemath_expmath::Float;
use ricemath_expmath::rational::{best_rational, farey_neighbors};

fn gcd(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// For each reduced `p/q` and each order `n`, the left neighbor `a/b` has
/// `p*b - q*a == 1` and the right neighbor `c/d` has `c*q - d*p == 1`, and both
/// denominators are the largest with that property that do not exceed `n`.
#[test]
fn farey_neighbors_satisfy_the_determinant_identity() {
    for q in 1_u32..=24 {
        let qi = i64::from(q);
        for p in -3 * qi..=3 * qi {
            if gcd(p, qi) != 1 {
                continue;
            }
            for n in q..=q + 30 {
                let ((a, b), (c, d)) = farey_neighbors(p, q, n).expect("valid input");
                let (b, d) = (i64::from(b), i64::from(d));
                assert_eq!(p * b - qi * a, 1, "left of {p}/{q} at order {n}");
                assert_eq!(c * qi - d * p, 1, "right of {p}/{q} at order {n}");
                let n = i64::from(n);
                assert!(b <= n && b + qi > n, "left denominator of {p}/{q} at {n}");
                assert!(d <= n && d + qi > n, "right denominator of {p}/{q} at {n}");
            }
        }
    }
}

/// The fraction with denominator at most `max_den` nearest the dyadic `k / 2^j`, by an
/// exact search; an exact tie goes to the smaller denominator, then the smaller numerator.
fn nearest(k: i64, j: u32, max_den: u32) -> (i64, u32) {
    let scale = 1_i128 << j;
    let mut best: Option<(i128, i128, i64, u32)> = None;
    for q in 1..=max_den {
        let qq = i128::from(q);
        let floor = (i128::from(k) * qq).div_euclid(scale);
        for p in [floor, floor + 1] {
            if gcd(i64::try_from(p).expect("small"), i64::from(q)) != 1 {
                continue;
            }
            // |k/2^j - p/q| = |k*q - p*2^j| / (2^j * q); compare by cross multiplication.
            let num = (i128::from(k) * qq - p * scale).abs();
            let better = match best {
                None => true,
                Some((bn, bq, bp, bd)) => {
                    let (lhs, rhs) = (num * bq, bn * qq);
                    lhs < rhs || (lhs == rhs && (q, p) < (bd, i128::from(bp)))
                }
            };
            if better {
                best = Some((num, qq, i64::try_from(p).expect("small"), q));
            }
        }
    }
    let (_, _, p, q) = best.expect("max_den is positive");
    (p, q)
}

/// Dyadic inputs include midpoints of two candidate fractions, where the two distances
/// are exactly equal; the smaller denominator must win.
#[test]
fn best_rational_breaks_exact_ties_toward_the_smaller_denominator() {
    let mut ties = 0;
    for j in 1_u32..=7 {
        for k in -(2_i64 << j)..=(2_i64 << j) {
            let x = f64::from(i32::try_from(k).expect("small")) / f64::from(1_u32 << j);
            for max_den in 1_u32..=12 {
                let expected = nearest(k, j, max_den);
                assert_eq!(best_rational(x, max_den), Ok(expected), "x = {k}/2^{j}, max_den = {max_den}");
                let x32 = f32::from(i16::try_from(k).expect("small")) / f32::from(1_u16 << j);
                assert_eq!(best_rational(x32, max_den), Ok(expected), "f32 x = {k}/2^{j}");
                if (k * 2) % (1 << j) != 0 && max_den >= 2 {
                    ties += 1;
                }
            }
        }
    }
    assert!(ties > 0);
}

/// Values with binary exponent zero (magnitude in `[1, 2)`) round to one or two.
#[test]
fn round_to_i64_at_exponent_zero() {
    assert_eq!(1.0_f64.round_to_i64(), Some(1));
    assert_eq!((-1.0_f64).round_to_i64(), Some(-1));
    assert_eq!(1.25_f64.round_to_i64(), Some(1));
    assert_eq!((-1.25_f64).round_to_i64(), Some(-1));
    assert_eq!(1.0_f32.round_to_i64(), Some(1));
    assert_eq!((-1.0_f32).round_to_i64(), Some(-1));
    assert_eq!(1.75_f64.round_to_i64(), Some(2));
}
