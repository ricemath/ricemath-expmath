//! Fixture replay and integer properties for quadratic continued fractions and Pell solutions.

mod common;

use common::Out;
use ricemath_expmath::quadratic::{pell, sqrt_cf};
use ricemath_expmath::{Error, Float};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("sqrt_cf", |c| {
        let mut terms = vec![0_u64; c.size(1)];
        let (a0, period) = sqrt_cf(c.uint(0), &mut terms);
        let mut values = vec![Out::from(a0), Out::from(period)];
        values.extend(terms.iter().take(period).map(|&a| Out::from(a)));
        Ok(values)
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (190, 0));

    let r = common::replay::<T, _>("pell", |c| {
        let (x, y) = pell(c.uint(0))?;
        Ok(vec![Out::from(x), Out::from(y)])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (31, 7));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

#[test]
fn pell_residuals() {
    for n in 2_u64..=300 {
        if n.isqrt().pow(2) == n {
            continue;
        }
        if let Ok((x, y)) = pell(n) {
            let (x, y) = (u128::from(x), u128::from(y));
            assert_eq!(x * x - u128::from(n) * y * y, 1, "n = {n}");
        }
    }
}

#[test]
fn periods_are_palindromes_before_the_last_term() {
    for n in 2_u64..=300 {
        if n.isqrt().pow(2) == n {
            continue;
        }
        let mut terms = [0_u64; 300];
        let (a0, period) = sqrt_cf(n, &mut terms);
        assert!(period > 0 && period <= terms.len(), "n = {n}");
        assert_eq!(terms.get(period - 1), Some(&(2 * a0)), "n = {n}");
        let prefix: Vec<_> = terms.iter().take(period - 1).copied().collect();
        assert!(prefix.iter().eq(prefix.iter().rev()), "n = {n}");
    }
}

#[test]
fn one_term_period_family() {
    for a in [1_u64, 10, 1000, 1 << 31] {
        let n = a * a + 1;
        let mut terms = [0_u64; 2];
        assert_eq!(sqrt_cf(n, &mut terms), (a, 1));
        assert_eq!(terms, [2 * a, 0]);
        assert_eq!(pell(n), Ok((2 * a * a + 1, 2 * a)));
    }
}

#[test]
fn short_and_empty_slices_preserve_period() {
    let (mut short, mut long) = ([0_u64; 3], [0_u64; 40]);
    let full = sqrt_cf(151, &mut long);
    assert!(full.1 > short.len());
    assert_eq!(sqrt_cf(151, &mut short), full);
    assert!(short.iter().eq(long.iter().take(short.len())));
    assert_eq!(sqrt_cf(151, &mut []), full);
}

#[test]
fn squares_write_nothing_and_pell_rejects_them() {
    for a in [0_u64, 1, 4, (1 << 32) - 1] {
        let n = a * a;
        let mut terms = [17_u64; 3];
        assert_eq!(sqrt_cf(n, &mut terms), (a, 0));
        assert_eq!(terms, [17; 3]);
        assert!(matches!(
            pell(n),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
}

#[test]
fn pell_overflow_and_largest_input() {
    assert!(matches!(pell(661), Err(Error::NoValue { .. })));
    let a = (1_u64 << 32) - 1;
    let mut terms = [0_u64; 3];
    assert_eq!(sqrt_cf(u64::MAX, &mut terms), (a, 2));
    assert_eq!(terms, [1, 2 * a, 0]);
    assert_eq!(pell(u64::MAX), Ok((1_u64 << 32, 1)));
}
