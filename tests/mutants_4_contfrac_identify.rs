//! Observable boundary checks accompanying the equivalent-mutant analysis.

use ricemath_expmath::{cf_terms, find_poly};

#[test]
fn signed_zero_has_the_same_complete_continued_fraction() {
    // Given either signed zero, when expanded, then exactly one zero term is written.
    for x in [0.0_f64, -0.0_f64] {
        let mut terms = [7, 7];
        assert_eq!(cf_terms(x, &mut terms), Ok((1, true)));
        assert_eq!(terms, [0, 7]);
    }
    for x in [0.0_f32, -0.0_f32] {
        let mut terms = [7, 7];
        assert_eq!(cf_terms(x, &mut terms), Ok((1, true)));
        assert_eq!(terms, [0, 7]);
    }
}

#[test]
fn zero_root_has_a_positive_last_nonzero_coefficient() {
    // Given a zero root and spare degree, when recognized, then x = 0 has
    // a positive coefficient of x followed by zero higher coefficients.
    for x in [0.0_f64, -0.0_f64] {
        let mut coeffs = [7; 4];
        assert_eq!(find_poly(x, 1, 0, &mut coeffs), Ok(()));
        assert_eq!(coeffs, [0, 1, 0, 0]);
    }
    for x in [0.0_f32, -0.0_f32] {
        let mut coeffs = [7; 4];
        assert_eq!(find_poly(x, 1, 0, &mut coeffs), Ok(()));
        assert_eq!(coeffs, [0, 1, 0, 0]);
    }
}
