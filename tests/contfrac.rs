//! Tests of the continued-fraction module (seed): the replay of every fixture row with the
//! routes O and X, and properties of the functions (route P).

mod common;

use common::{Case, Out, fl};
use ricemath_expmath::contfrac::{cf_terms, cf_value, convergents};
use ricemath_expmath::{Error, Float};

/// One `cf_terms` case: `args` = `x, slots`; result: `[n, complete, a0, ..., a_(n-1)]`.
fn terms_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let mut t = vec![0_i64; c.size(1)];
    let (n, done) = cf_terms(c.arg::<T>(0), &mut t)?;
    let mut v = vec![Out::from(n), Out::from(done)];
    v.extend(t.iter().take(n).map(|&a| Out::from(a)));
    Ok(v)
}

/// One `convergents` case: `args` = `len_p, len_q, a0, ...`; result: `[p_0, ..., q_0, ...]`.
fn convergents_case(c: &Case) -> Result<Vec<Out>, Error> {
    let terms = c.ints(2, c.len());
    let (mut p, mut q) = (vec![0_i64; c.size(0)], vec![0_i64; c.size(1)]);
    convergents(&terms, &mut p, &mut q)?;
    Ok(p.iter().chain(&q).map(|&v| Out::from(v)).collect())
}

/// One `cf_value` case: `args` = the terms; result: `[value]`.
fn value_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    Ok(vec![fl(cf_value::<T>(&c.ints(0, c.len()))?)])
}

#[test]
fn replay_f64_and_f32() {
    let r = common::replay::<f64, _>("cf_terms", terms_case::<f64>).unwrap();
    assert_eq!((r.rows, r.error_rows), (273, 6));
    let r = common::replay::<f32, _>("cf_terms", terms_case::<f32>).unwrap();
    assert_eq!((r.rows, r.error_rows), (166, 6));
    for r in [
        common::replay::<f64, _>("convergents", convergents_case).unwrap(),
        common::replay::<f32, _>("convergents", convergents_case).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows), (221, 7));
    }
    let r = common::replay::<f64, _>("cf_value", value_case::<f64>).unwrap();
    assert_eq!((r.rows, r.error_rows, r.x_rows), (11, 3, 8));
    let r = common::replay::<f32, _>("cf_value", value_case::<f32>).unwrap();
    assert_eq!((r.rows, r.error_rows, r.x_rows), (11, 3, 8));
}

/// A complete expansion gives back `x` exactly: the last convergent `p / q` divides to the
/// bits of `x`, and `p_k q_(k-1) - p_(k-1) q_k = (-1)^(k-1)` holds for every `k`.
#[test]
fn round_trip_and_determinant() {
    for x in [
        core::f64::consts::PI,
        core::f64::consts::E,
        core::f64::consts::SQRT_2,
        0.1,
        -0.3,
        123_456.789,
        -2.75,
    ] {
        let mut t = [0_i64; 80];
        let (n, done) = cf_terms(x, &mut t).unwrap();
        assert!(done, "{x}");
        let terms = &t[..n];
        let (mut p, mut q) = (vec![0; n], vec![0; n]);
        convergents(terms, &mut p, &mut q).unwrap();
        let (pl, ql) = (p[n - 1], q[n - 1]);
        let back = <f64 as Float>::from_i64(pl) / <f64 as Float>::from_i64(ql);
        assert_eq!(back.to_bits(), x.to_bits(), "{x}");
        assert!(u64::try_from(ql).unwrap().is_power_of_two(), "{x}");
        for k in 1..n {
            let d =
                i128::from(p[k]) * i128::from(q[k - 1]) - i128::from(p[k - 1]) * i128::from(q[k]);
            assert_eq!(d, if k % 2 == 1 { 1 } else { -1 }, "{x} {k}");
        }
        let v: f64 = cf_value(terms).unwrap();
        assert!((v - x).abs() <= 4.0 * f64::EPSILON * x.abs(), "{x}");
    }
}

/// A short buffer gives the first terms of the full expansion; f32 agrees with the f64
/// expansion of the same value; the last term of a complete expansion is at least 2.
#[test]
fn prefixes_types_and_last_term() {
    let mut full = [0_i64; 40];
    let (n, _) = cf_terms(core::f64::consts::PI, &mut full).unwrap();
    let mut short = [0_i64; 5];
    assert_eq!(cf_terms(core::f64::consts::PI, &mut short), Ok((5, false)));
    assert_eq!(short, full[..5]);
    assert!(full[n - 1] >= 2);
    let x32 = 0.1_f32;
    let (mut a, mut b) = ([0_i64; 40], [0_i64; 40]);
    let ra = cf_terms(x32, &mut a).unwrap();
    let rb = cf_terms(f64::from(x32), &mut b).unwrap();
    assert_eq!((ra, a), (rb, b));
    assert_eq!(
        cf_value::<f32>(&[1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2])
            .map(|v| (v - core::f32::consts::SQRT_2).abs() < 1e-6),
        Ok(true)
    );
}

/// Given exact dyadics across the documented range, full expansion and evaluation
/// return the same bits for both float types, including signed range boundaries.
#[test]
fn exact_dyadics_across_range() {
    fn check<T: Float>(x: T) {
        let mut terms = [0; 128];
        let (n, complete) = cf_terms(x, &mut terms).unwrap();
        assert!(complete, "{x}");
        assert_eq!(
            cf_value::<T>(&terms[..n]).unwrap().to_f64().to_bits(),
            x.to_f64().to_bits(),
            "{x} {terms:?}"
        );
    }
    let fraction_mask = (1_u64 << 52) - 1;
    for exponent in -62..62 {
        for fraction in [0, 1, fraction_mask / 3, fraction_mask - 1, fraction_mask] {
            let bits = (u64::try_from(exponent + 1023).unwrap() << 52) | fraction;
            for sign in [0, 1_u64 << 63] {
                let x = f64::from_bits(bits | sign);
                check(x);
                let y = <f32 as Float>::from_f64(x);
                if f64::from(y).abs() < 2.0_f64.powi(62) {
                    check(y);
                }
            }
        }
    }
}

/// Given a fraction whose exact integers exceed i128, evaluation still uses the
/// documented backward float recurrence without imposing a new size limit.
#[test]
fn value_falls_back_when_exact_integers_overflow() {
    let terms = [1; 256];
    let mut expected = 1.0_f64;
    for _ in 1..terms.len() {
        expected = 1.0 + 1.0 / expected;
    }
    assert_eq!(
        cf_value::<f64>(&terms).unwrap().to_bits(),
        expected.to_bits()
    );
    let mut expected = 1.0_f32;
    for _ in 1..terms.len() {
        expected = 1.0 + 1.0 / expected;
    }
    assert_eq!(
        cf_value::<f32>(&terms).unwrap().to_bits(),
        expected.to_bits()
    );
}
