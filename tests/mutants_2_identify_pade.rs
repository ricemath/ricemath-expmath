//! Regression tests for coefficient limits, pivot choices, and exact rational boundaries.

use ricemath_expmath::{
    Error, Float, best_rational, find_poly, identify_linear, pade, rational_within,
};

#[test]
fn coefficient_limit_one_is_inclusive() {
    fn check<T: Float>() {
        let mut coeffs = [9; 2];
        // The polynomial x and the relation x = 0 need only a unit coefficient.
        assert_eq!(find_poly(T::ZERO, 1, 0, &mut coeffs), Ok(()));
        assert_eq!(coeffs, [0, 1]);
        assert_eq!(
            identify_linear(T::ZERO, &[T::ONE], 1, 0, &mut coeffs),
            Ok(())
        );
        assert_eq!(coeffs, [1, 0]);
    }
    check::<f32>();
    check::<f64>();
}

#[test]
fn negative_coefficient_limit_precedes_overflowing_powers() {
    let mut coeffs = [9; 3];
    for limit in [-1, i64::MIN] {
        assert!(matches!(
            find_poly(f64::MAX, limit, 0, &mut coeffs),
            Err(Error::InvalidInput {
                name: "max_coeff",
                ..
            })
        ));
        assert_eq!(coeffs, [9; 3]);
        assert!(matches!(
            find_poly(f32::MAX, limit, 0, &mut coeffs),
            Err(Error::InvalidInput {
                name: "max_coeff",
                ..
            })
        ));
        assert_eq!(coeffs, [9; 3]);
    }
}

#[test]
fn pade_swaps_a_strictly_larger_pivot() {
    fn check<T: Float>() {
        // 1/(1-x-x^2) starts 1,1,2,3; its [1/2] approximant is exact.
        let c = [T::ONE, T::ONE, T::from(2), T::from(3)];
        let mut num = [T::ZERO; 2];
        let mut den = [T::ZERO; 3];
        let mut work = [T::ZERO; 6];
        assert_eq!(pade(&c, &mut num, &mut den, &mut work), Ok(()));
        for (actual, expected) in num.into_iter().zip([1.0_f64, 0.0]) {
            assert_eq!(actual.to_f64().to_bits(), expected.to_bits());
        }
        for (actual, expected) in den.into_iter().zip([1.0_f64, -1.0, -1.0]) {
            assert_eq!(actual.to_f64().to_bits(), expected.to_bits());
        }
        // The larger leading entry moves the second row to the top.
        for (actual, expected) in work.into_iter().zip([2.0_f64, 1.0, -3.0, 0.0, 0.5, -0.5]) {
            assert_eq!(actual.to_f64().to_bits(), expected.to_bits());
        }
    }
    check::<f32>();
    check::<f64>();
}

#[test]
fn pade_keeps_first_pivot_on_equal_magnitudes() {
    fn check<T: Float>() {
        // [2,1,1,3] gives rows [1,2,-1] and [1,1,-3], with equal leading entries.
        let c = [T::from(2), T::ONE, T::ONE, T::from(3)];
        let mut num = [T::ZERO; 2];
        let mut den = [T::ZERO; 3];
        let mut work = [T::ZERO; 6];
        assert_eq!(pade(&c, &mut num, &mut den, &mut work), Ok(()));
        for (actual, expected) in work.into_iter().zip([1.0_f64, 2.0, -1.0, 0.0, -1.0, -2.0]) {
            assert_eq!(actual.to_f64().to_bits(), expected.to_bits());
        }
    }
    check::<f32>();
    check::<f64>();
}

#[test]
fn interval_integer_nearest_to_center_can_round_up() {
    fn check<T: Float>() {
        // [1/2,1] includes integer 1; [-1,-1/2] includes integer -1.
        assert_eq!(
            rational_within(T::from_f64(0.75), T::from_f64(0.25)),
            Ok((1, 1))
        );
        assert_eq!(
            rational_within(T::from_f64(-0.75), T::from_f64(0.25)),
            Ok((-1, 1))
        );
        // Both 0 and 1 are available, so the center selects 1.
        assert_eq!(rational_within(T::from_f64(0.75), T::ONE), Ok((1, 1)));
    }
    check::<f32>();
    check::<f64>();
}

#[test]
fn best_rational_tie_uses_smaller_numerator() {
    assert_eq!(best_rational(0.5_f64, 1), Ok((0, 1)));
    assert_eq!(best_rational(-0.5_f64, 1), Ok((-1, 1)));
}
