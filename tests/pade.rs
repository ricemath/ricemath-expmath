//! Padé fixture replay (routes O and X) and defining identities (route P).
mod common;

use common::{Case, Out, fl};
use ricemath_expmath::pade::{pade, pade_eval};
use ricemath_expmath::{Error, Float};

fn pade_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (l, m) = (c.size(0), c.size(1));
    let s = c.floats::<T>(3, c.len());
    let (mut num, mut den, mut work) = (
        vec![T::ZERO; l + 1],
        vec![T::ZERO; m + 1],
        vec![T::ZERO; c.size(2)],
    );
    pade(&s, &mut num, &mut den, &mut work)?;
    Ok(num.iter().chain(&den).map(|&v| fl(v)).collect())
}

fn eval_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (l, m) = (c.size(0), c.size(1));
    let num = c.floats::<T>(2, 3 + l);
    let den = c.floats::<T>(3 + l, 4 + l + m);
    Ok(vec![fl(pade_eval(&num, &den, c.arg::<T>(4 + l + m))?)])
}

#[test]
fn replay_f64_and_f32() {
    for r in [
        common::replay::<f64, _>("pade", pade_case::<f64>).unwrap(),
        common::replay::<f32, _>("pade", pade_case::<f32>).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows, r.x_rows), (89, 4, 85));
    }
    for r in [
        common::replay::<f64, _>("pade_eval", eval_case::<f64>).unwrap(),
        common::replay::<f32, _>("pade_eval", eval_case::<f32>).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows), (12, 4));
    }
}

fn exp_series() -> [f64; 7] {
    let mut c = [1.0; 7];
    let mut term = 1.0;
    for (k, value) in (1_u16..).zip(c.iter_mut().skip(1)) {
        term /= f64::from(k);
        *value = term;
    }
    c
}

#[test]
fn polynomial_and_geometric_cases() {
    let c = exp_series();
    let (mut num, mut den) = ([0.0_f64; 5], [0.0]);
    pade(&c, &mut num, &mut den, &mut []).unwrap();
    for (actual, expected) in num.iter().zip(c) {
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
    assert_eq!(den[0].to_bits(), 1.0_f64.to_bits());
    let (mut num, mut den) = ([0.0_f64], [0.0; 2]);
    pade(&[1.0, 1.0], &mut num, &mut den, &mut [0.0; 2]).unwrap();
    assert_eq!(num.map(f64::to_bits), [1.0_f64.to_bits()]);
    assert_eq!(
        den.map(f64::to_bits),
        [1.0_f64.to_bits(), (-1.0_f64).to_bits()]
    );
}

#[test]
fn exp_product_residual_and_value() {
    let c = exp_series();
    let (mut num, mut den) = ([0.0; 4], [0.0; 4]);
    pade(&c, &mut num, &mut den, &mut [0.0; 12]).unwrap();
    for i in 0..=6 {
        let product: f64 = (0..=i.min(3)).map(|j| den[j] * c[i - j]).sum();
        let residual = product - num.get(i).copied().unwrap_or(0.0);
        assert!(residual.abs() < 1e-14, "coefficient {i}: {residual}");
    }
    assert!((pade_eval(&num, &den, 0.1).unwrap() - 0.1_f64.exp()).abs() < 1e-9);
}

#[test]
fn log1p_types_agree() {
    let c = [0.0, 1.0, -0.5, 1.0 / 3.0, -0.25];
    let c32 = c.map(<f32 as Float>::from_f64);
    let (mut n64, mut d64) = ([0.0; 3], [0.0; 3]);
    let (mut n32, mut d32) = ([0.0_f32; 3], [0.0; 3]);
    pade(&c, &mut n64, &mut d64, &mut [0.0; 6]).unwrap();
    pade(&c32, &mut n32, &mut d32, &mut [0.0; 6]).unwrap();
    for (&a, &b) in n64.iter().chain(&d64).zip(n32.iter().chain(&d32)) {
        assert!((a - f64::from(b)).abs() <= 1e-5 * a.abs());
    }
    for x in [-0.25_f32, 0.125, 0.5] {
        let a = pade_eval(&n64, &d64, f64::from(x)).unwrap();
        let b = pade_eval(&n32, &d32, x).unwrap();
        assert!((a - f64::from(b)).abs() <= 1e-5 * a.abs());
    }
}

#[test]
fn singular_and_short_work() {
    let (mut num, mut den) = ([0.0_f64; 2], [0.0; 2]);
    assert!(matches!(
        pade(&[1.0, 0.0, -0.5], &mut num, &mut den, &mut [0.0; 2]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pade(&[1.0, 0.0, -0.5], &mut num, &mut den, &mut [0.0; 1]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

#[test]
fn input_checks_precede_writes() {
    let (mut num, mut den, mut work) = ([7.0_f64; 2], [8.0; 2], [9.0; 2]);
    for (series, slots, name) in [
        (&[f64::NAN][..], 0, "c"),
        (&[1.0, f64::INFINITY, 1.0][..], 0, "c"),
        (&[1.0, 1.0, 0.5][..], 1, "work"),
    ] {
        assert!(matches!(
            pade(series, &mut num, &mut den, &mut work[..slots]),
            Err(Error::InvalidInput { name: got, .. }) if got == name
        ));
        assert_eq!(num.map(f64::to_bits), [7.0_f64.to_bits(); 2]);
        assert_eq!(den.map(f64::to_bits), [8.0_f64.to_bits(); 2]);
        assert_eq!(work.map(f64::to_bits), [9.0_f64.to_bits(); 2]);
    }
    assert!(matches!(
        pade::<f64>(&[], &mut [], &mut [], &mut []),
        Err(Error::InvalidInput { name: "num", .. })
    ));
    assert!(matches!(
        pade(&[], &mut num, &mut [], &mut []),
        Err(Error::InvalidInput { name: "den", .. })
    ));
}

#[test]
fn pivot_swap_and_unused_tails() {
    // The second matrix row has the larger first pivot; Q c - P must still vanish.
    let c = [1.0_f64, 0.0, 1.0, 2.0, 3.0, f64::NAN];
    let (mut num, mut den, mut work) = ([0.0; 3], [0.0; 3], [f64::NAN; 8]);
    pade(&c, &mut num, &mut den, &mut work).unwrap();
    for i in 0..5 {
        let product: f64 = (0..=i.min(2)).map(|j| den[j] * c[i - j]).sum();
        assert!((product - num.get(i).copied().unwrap_or(0.0)).abs() < 1e-14);
    }
    for value in &work[6..] {
        assert_eq!(value.to_bits(), f64::NAN.to_bits());
    }
}

#[test]
fn evaluation_checks_poles_and_overflow() {
    for (num, den, x, name) in [
        (&[][..], &[][..], f64::NAN, "num"),
        (&[f64::NAN][..], &[][..], f64::NAN, "num"),
        (&[1.0][..], &[][..], f64::NAN, "den"),
        (&[1.0][..], &[f64::INFINITY][..], f64::NAN, "den"),
        (&[1.0][..], &[1.0][..], f64::NAN, "x"),
    ] {
        assert!(matches!(
            pade_eval(num, den, x),
            Err(Error::InvalidInput { name: got, .. }) if got == name
        ));
    }
    for result in [
        pade_eval(&[1.0_f64], &[1.0, -1.0], 1.0),
        pade_eval(&[1.0_f64], &[-0.0], 0.0),
        pade_eval(&[f64::MAX, f64::MAX], &[1.0], 2.0),
    ] {
        assert!(matches!(result, Err(Error::NoValue { .. })));
    }
    let (mut num, mut den) = ([0.0_f64], [0.0; 2]);
    assert!(matches!(
        pade(
            &[f64::MIN_POSITIVE, f64::MAX],
            &mut num,
            &mut den,
            &mut [0.0; 2]
        ),
        Err(Error::NoValue { .. })
    ));
}
