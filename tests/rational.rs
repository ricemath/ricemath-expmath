//! Exact fixture replay and independent properties of rational approximations.

mod common;

use common::{Case, Out};
use ricemath_expmath::rational::{best_rational, rational_within};
use ricemath_expmath::{Error, Float};

fn best_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (p, q) = best_rational(c.arg::<T>(0), u32::try_from(c.uint(1)).unwrap_or(0))?;
    Ok(vec![Out::from(p), Out::from(q)])
}

fn within_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (p, q) = rational_within(c.arg::<T>(0), c.arg::<T>(1))?;
    Ok(vec![Out::from(p), Out::from(q)])
}

#[test]
fn replay_f64_and_f32() {
    for r in [
        common::replay::<f64, _>("best_rational", best_case::<f64>).unwrap(),
        common::replay::<f32, _>("best_rational", best_case::<f32>).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows), (37, 5));
    }
    for r in [
        common::replay::<f64, _>("rational_within", within_case::<f64>).unwrap(),
        common::replay::<f32, _>("rational_within", within_case::<f32>).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows), (31, 7));
    }
}

#[test]
fn best_known_values_and_symmetry() {
    assert_eq!(best_rational(core::f64::consts::PI, 113), Ok((355, 113)));
    assert_eq!(best_rational(core::f64::consts::PI, 7), Ok((22, 7)));
    let (p, q) = best_rational(core::f64::consts::E, 1000).unwrap();
    assert_eq!(best_rational(-core::f64::consts::E, 1000), Ok((-p, q)));
    assert_eq!(
        best_rational(0.1_f32, 1 << 31),
        Ok((13_421_773, 134_217_728))
    );
    assert!(matches!(
        best_rational(1.5, 0),
        Err(Error::InvalidInput {
            name: "max_den",
            ..
        })
    ));
}

#[test]
fn bounded_best_against_brute_force() {
    for x in [7071.0 / 10_000.0, 2.3456, -1.618] {
        for max_den in 1..=60 {
            let (p, q) = best_rational(x, max_den).unwrap();
            let distance = (x - <f64 as Float>::from_i64(p) / f64::from(q)).abs();
            for d in 1..=max_den {
                let d = f64::from(d);
                let candidate = (x * d).round() / d;
                assert!(distance <= (x - candidate).abs() + 1e-12, "{x} {max_den}");
            }
        }
    }
}

#[test]
fn exact_ties_endpoints_and_signed_zero() {
    for x in [0.0_f64, -0.0] {
        assert_eq!(best_rational(x, 1), Ok((0, 1)));
        assert_eq!(rational_within(x, 1.0), Ok((0, 1)));
    }
    for (x, expected) in [(0.5, (0, 1)), (-1.5, (-2, 1)), (0.25, (0, 1))] {
        assert_eq!(best_rational(x, 1), Ok(expected));
    }
    assert_eq!(best_rational(0.25, 2), Ok((0, 1)));
    assert_eq!(best_rational(-0.25, 2), Ok((0, 1)));
    assert_eq!(rational_within(1.5, 0.5), Ok((1, 1)));
    assert_eq!(rational_within(-1.5, 0.5), Ok((-2, 1)));
    assert_eq!(rational_within(0.375, 0.125), Ok((1, 2)));
    assert_eq!(rational_within(-0.375, 0.125), Ok((-1, 2)));
    let minimum = 1.0 / f64::from(1_u32 << 30);
    assert_eq!(best_rational(minimum, 1 << 30), Ok((1, 1 << 30)));
    assert_eq!(rational_within(minimum, minimum), Ok((0, 1)));
    assert_eq!(rational_within(-minimum, minimum), Ok((0, 1)));
}

#[test]
fn input_checks_follow_declared_order() {
    assert!(matches!(
        best_rational(f64::NAN, 0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        best_rational(f64::MIN_POSITIVE, 0),
        Err(Error::InvalidInput {
            name: "max_den",
            ..
        })
    ));
    assert!(matches!(
        best_rational(0.0, (1 << 31) + 1),
        Err(Error::InvalidInput {
            name: "max_den",
            ..
        })
    ));
    assert!(matches!(
        rational_within(f64::INFINITY, f64::NAN),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    for tol in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::MIN_POSITIVE] {
        assert!(matches!(
            rational_within(f64::MIN_POSITIVE, tol),
            Err(Error::InvalidInput { name: "tol", .. })
        ));
    }
    for x in [f64::MIN_POSITIVE, f64::from(1_u32 << 30)] {
        assert!(matches!(best_rational(x, 1), Err(Error::NoValue { .. })));
        assert!(matches!(
            rational_within(x, 1.0),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn tolerance_and_smallest_denominator() {
    for x in [core::f64::consts::PI, core::f64::consts::SQRT_2, 0.3] {
        for tol in [1e-2, 1e-4, 1e-6] {
            let (p, q) = rational_within(x, tol).unwrap();
            let value = <f64 as Float>::from_i64(p) / f64::from(q);
            assert!((value - x).abs() <= tol + 1e-15, "{x} {tol}");
            for d in 1..q {
                let d = f64::from(d);
                assert!(((x - tol) * d).ceil() > ((x + tol) * d).floor());
            }
        }
    }
}
