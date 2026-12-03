//! Tests of integer relations by PSLQ: replay of every fixture row (routes O and X) and
//! properties of the relation (route P).

mod common;

use common::{Case, Out};
use ricemath_expmath::pslq::pslq;
use ricemath_expmath::{Error, Float};

/// One `pslq` case: `args` = `max_coeff, max_iter, x_1, ..., x_n`; result: `rel`.
fn pslq_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let x = c.floats::<T>(2, c.len());
    let width = if c.label == "short_rel" {
        x.len().saturating_sub(1)
    } else {
        x.len()
    };
    let mut rel = vec![0_i64; width];
    pslq(
        &x,
        c.int(0),
        u32::try_from(c.uint(1)).unwrap_or(0),
        &mut rel,
    )?;
    Ok(rel.iter().map(|&v| Out::from(v)).collect())
}

#[test]
fn replay_f64_and_f32() {
    let r = common::replay::<f64, _>("pslq", pslq_case::<f64>).unwrap();
    assert_eq!((r.rows, r.error_rows), (41, 8));
    let r = common::replay::<f32, _>("pslq", pslq_case::<f32>).unwrap();
    assert_eq!((r.rows, r.error_rows), (29, 8));
}

fn dot(x: &[f64], rel: &[i64]) -> f64 {
    x.iter()
        .zip(rel.iter())
        .map(|(&xi, &mi)| <f64 as Float>::from_i64(mi) * xi)
        .sum()
}

/// `ln 2, ln 3, ln 6` has relation `[1, 1, -1]`; a permutation and a power-of-two scale
/// give the permuted or the same relation, and the residual is below `2^-30`.
#[test]
fn route_p_logs_permutation_and_scale() {
    let ln = <f64 as Float>::ln;
    let x = [ln(2.0), ln(3.0), ln(6.0)];
    let mut rel = [0_i64; 3];
    assert!(pslq(&x, 100, 200, &mut rel).is_ok());
    assert_eq!(rel, [1, 1, -1]);
    let bound = 1.0 / 1_073_741_824.0;
    let err = dot(&x, &rel).abs();
    assert!(err < bound, "{err}");

    let permuted = [ln(6.0), ln(2.0), ln(3.0)];
    assert!(pslq(&permuted, 100, 200, &mut rel).is_ok());
    assert_eq!(rel, [1, -1, -1]);

    let scaled = [x[0] * 4.0, x[1] * 4.0, x[2] * 4.0];
    assert!(pslq(&scaled, 100, 200, &mut rel).is_ok());
    assert_eq!(rel, [1, 1, -1]);
}

/// `[3, 4]` has the primitive relation `[4, -3]` (first nonzero entry positive).
#[test]
fn route_p_small_integers() {
    let mut rel64 = [0_i64; 2];
    assert!(pslq(&[3.0_f64, 4.0], 100, 100, &mut rel64).is_ok());
    assert_eq!(rel64, [4, -3]);
    let mut rel32 = [0_i64; 2];
    assert!(pslq(&[3.0_f32, 4.0], 100, 100, &mut rel32).is_ok());
    assert_eq!(rel32, [4, -3]);
}

/// A zero entry is its unit vector and costs 0 iterations, including when `max_iter` is 0.
#[test]
fn route_p_zero_entry() {
    let x = [1.5_f64, 0.0, 2.0];
    let mut rel = [9_i64; 3];
    assert_eq!(pslq(&x, 10, 20, &mut rel), Ok(0));
    assert_eq!(rel, [0, 1, 0]);
    rel = [9_i64; 3];
    assert_eq!(pslq(&x, 10, 0, &mut rel), Ok(0));
    assert_eq!(rel, [0, 1, 0]);
    let x32 = [1.5_f32, 0.0, 2.0];
    let mut rel32 = [9_i64; 3];
    assert_eq!(pslq(&x32, 10, 0, &mut rel32), Ok(0));
    assert_eq!(rel32, [0, 1, 0]);
}

/// `max_coeff = 0` is an input error; `[1, sqrt(2)]` has no relation inside the bound.
#[test]
fn route_p_invalid_coeff_and_no_relation() {
    let mut rel = [0_i64; 2];
    let err = pslq(&[1.0_f64, 2.0], 0, 10, &mut rel).unwrap_err();
    assert!(matches!(
        err,
        Error::InvalidInput {
            name: "max_coeff",
            ..
        }
    ));
    let x = [1.0_f64, <f64 as Float>::sqrt(2.0)];
    let err = pslq(&x, 100, 1_000, &mut rel).unwrap_err();
    assert!(matches!(err, Error::NoValue { .. }));
    let x32 = [1.0_f32, <f32 as Float>::sqrt(2.0)];
    let err = pslq(&x32, 100, 1_000, &mut rel).unwrap_err();
    assert!(matches!(err, Error::NoValue { .. }));
}

/// Given exact dependent pairs, reduction returns a primitive relation in either precision.
#[test]
fn exact_dependent_pairs_both_precisions() {
    fn check<T: Float>() {
        let mut rel = [0; 2];
        assert!(pslq(&[T::from_f64(1.5), T::from(3)], 100, 1000, &mut rel).is_ok());
        assert_eq!(rel, [2, -1]);
        assert!(pslq(&[T::PI, T::PI], 100, 1000, &mut rel).is_ok());
        assert_eq!(rel, [1, -1]);
    }
    check::<f32>();
    check::<f64>();
}

/// Given repeated entries in a longer vector, return the relation between those entries.
#[test]
fn exact_repeated_entries_both_precisions() {
    fn check<T: Float>() {
        let mut rel = [0; 3];
        assert!(pslq(&[T::PI, T::from(2).sqrt(), T::PI], 100, 1000, &mut rel).is_ok());
        assert_eq!(rel, [1, 0, -1]);
    }
    check::<f32>();
    check::<f64>();
}

/// Given an exact relation above `max_coeff`, reject it without writing the output.
#[test]
fn exact_relation_respects_coefficient_bound() {
    fn check<T: Float>() {
        let mut rel = [9; 2];
        assert!(matches!(
            pslq(&[T::from_f64(1.5), T::from(3)], 1, 1000, &mut rel),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(rel, [9, 9]);
    }
    check::<f32>();
    check::<f64>();
}

/// Given a pair within the type tolerance, return its relation; preserve the iteration limit.
#[test]
fn near_dependent_pair_and_zero_iteration_limit() {
    fn check<T: Float>() {
        let offset = if T::MANTISSA_DIGITS > 24 {
            T::from_f64(1.0 / 1_099_511_627_776.0)
        } else {
            T::from_f64(1.0 / 262_144.0)
        };
        let mut rel = [0; 2];
        assert!(pslq(&[T::ONE, T::ONE + offset], 1, 1000, &mut rel).is_ok());
        assert_eq!(rel, [1, -1]);
        assert!(matches!(
            pslq(&[T::PI, T::PI], 100, 0, &mut rel),
            Err(Error::NoValue { .. })
        ));
    }
    check::<f32>();
    check::<f64>();
}
