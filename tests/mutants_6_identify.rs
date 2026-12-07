//! Tests for the sign rule of `find_poly` (`positive_last` in `src/identify.rs`).
//!
//! The only mutant not caught there (`c < 0` to `c <= 0`) is equivalent; see
//! `docs/mutants/6-identify.md`. These tests pin the rule that a user can see: the last
//! nonzero coefficient is positive. Reference values are exact mathematics.

use ricemath_expmath::find_poly;

/// `x = 1/2` is a root of `2x - 1`; the last coefficient must be positive.
#[test]
fn half_gives_positive_leading_coefficient() -> Result<(), ricemath_expmath::Error> {
    let mut coeffs = [0; 2];
    find_poly(0.5_f64, 100, 1000, &mut coeffs)?;
    assert_eq!(coeffs, [-1, 2]);
    Ok(())
}

/// `x = -1/2` is a root of `2x + 1`; the last coefficient must be positive.
#[test]
fn minus_half_gives_positive_leading_coefficient() -> Result<(), ricemath_expmath::Error> {
    let mut coeffs = [0; 2];
    find_poly(-0.5_f64, 100, 1000, &mut coeffs)?;
    assert_eq!(coeffs, [1, 2]);
    Ok(())
}

/// `x = 0` with degree 2: the relation `x = 0` leaves trailing zero coefficients, and the
/// last nonzero coefficient is the one that must be positive.
#[test]
fn zero_root_last_nonzero_coefficient_is_positive() -> Result<(), ricemath_expmath::Error> {
    let mut coeffs = [0; 3];
    find_poly(0.0_f64, 100, 1000, &mut coeffs)?;
    let last = coeffs.iter().rev().copied().find(|c| *c != 0);
    assert!(last.is_some_and(|c| c > 0), "coeffs = {coeffs:?}");
    Ok(())
}
