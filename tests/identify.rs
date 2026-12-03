//! Tests of constant recognition by PSLQ: replay of every fixture row (routes O and X) and
//! properties of the polynomial and the linear relation (route P).

mod common;

use common::Out;
use ricemath_expmath::identify::{find_poly, identify_linear};
use ricemath_expmath::{Error, Float};

/// One `find_poly` case: `args` = `max_coeff, max_iter, d, x`; result: `coeffs` of length `d + 1`.
fn find_poly_case<T: Float>(c: &common::Case) -> Result<Vec<Out>, Error> {
    let mut co = vec![0_i64; c.size(2) + 1];
    find_poly(
        c.arg::<T>(3),
        c.int(0),
        u32::try_from(c.uint(1)).unwrap_or(0),
        &mut co,
    )?;
    Ok(co.iter().map(|&v| Out::from(v)).collect())
}

/// One `identify_linear` case: `args` = `max_coeff, max_iter, coeffs_len, x, basis...`.
fn identify_linear_case<T: Float>(c: &common::Case) -> Result<Vec<Out>, Error> {
    let basis = c.floats::<T>(4, c.len());
    let mut co = vec![0_i64; c.size(2)];
    identify_linear(
        c.arg::<T>(3),
        &basis,
        c.int(0),
        u32::try_from(c.uint(1)).unwrap_or(0),
        &mut co,
    )?;
    Ok(co.iter().map(|&v| Out::from(v)).collect())
}

#[test]
fn replay_f64_and_f32() {
    let r = common::replay::<f64, _>("find_poly", find_poly_case::<f64>).unwrap();
    assert_eq!((r.rows, r.error_rows), (30, 6));
    let r = common::replay::<f32, _>("find_poly", find_poly_case::<f32>).unwrap();
    assert_eq!((r.rows, r.error_rows), (21, 6));
    let r = common::replay::<f64, _>("identify_linear", identify_linear_case::<f64>).unwrap();
    assert_eq!((r.rows, r.error_rows), (21, 6));
    let r = common::replay::<f32, _>("identify_linear", identify_linear_case::<f32>).unwrap();
    assert_eq!((r.rows, r.error_rows), (17, 6));
}

/// `3/4` has polynomial `[-3, 4]`. `sqrt(2)` has `[-2, 0, 1]` and a residual below `1e-12`.
#[test]
fn route_p_rational_and_sqrt2() {
    let mut rational = [0; 2];
    assert_eq!(find_poly(0.75_f64, 100, 1000, &mut rational), Ok(()));
    assert_eq!(rational, [-3, 4]);

    let x = core::f64::consts::SQRT_2;
    let mut poly = [0; 3];
    assert_eq!(find_poly(x, 100, 1000, &mut poly), Ok(()));
    assert_eq!(poly, [-2, 0, 1]);
    let mut power = 1.0_f64;
    let mut residual = 0.0_f64;
    for &coeff in &poly {
        residual += <f64 as Float>::from_i64(coeff) * power;
        power *= x;
    }
    assert!(residual.abs() < 1e-12, "{residual}");

    let mut poly32 = [0; 3];
    assert_eq!(
        find_poly(core::f32::consts::SQRT_2, 100, 1000, &mut poly32),
        Ok(())
    );
    assert_eq!(poly32, [-2, 0, 1]);
}

/// A basis value gives the unit relation. `(3 + 2 pi) / 7` on `[pi, 1]` gives `[7, -2, -3]`.
#[test]
fn route_p_unit_and_pi_combination() {
    let pi = core::f64::consts::PI;
    let mut unit = [0; 2];
    assert_eq!(identify_linear(pi, &[pi], 100, 1000, &mut unit), Ok(()));
    assert_eq!(unit, [1, -1]);

    route_p_linear::<f64>();
    route_p_linear::<f32>();
}

fn route_p_linear<T: Float>() {
    let x = (T::from(3) + T::from(2) * T::PI) / T::from(7);
    let mut coeffs = [0; 3];
    assert_eq!(
        identify_linear(x, &[T::PI, T::ONE], 100, 1000, &mut coeffs),
        Ok(())
    );
    assert_eq!(coeffs, [7, -2, -3]);

    // Scaling the basis by 2 multiplies `c_0` by 2 and leaves the basis coefficients.
    let mut scaled = [0; 3];
    assert_eq!(
        identify_linear(x, &[T::from(2) * T::PI, T::from(2)], 100, 1000, &mut scaled),
        Ok(())
    );
    assert_eq!(scaled, [14, -2, -3]);
}

/// Eight basis values are rejected. A relation on the basis alone does not identify `x`.
#[test]
fn route_p_invalid_basis_and_no_x() {
    let mut wide = [0; 9];
    let err = identify_linear(1.0_f64, &[1.0; 8], 100, 1000, &mut wide).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "basis", .. }));
    let err = identify_linear(1.0_f32, &[1.0; 8], 100, 1000, &mut wide).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "basis", .. }));

    let ln2 = <f64 as Float>::ln(2.0);
    let mut rel = [0; 3];
    let err = identify_linear(1.234, &[ln2, 2.0 * ln2], 100, 1000, &mut rel).unwrap_err();
    assert!(matches!(err, Error::NoValue { .. }));
    let ln2_32 = <f32 as Float>::ln(2.0);
    let err = identify_linear(1.234_f32, &[ln2_32, 2.0 * ln2_32], 100, 1000, &mut rel).unwrap_err();
    assert!(matches!(err, Error::NoValue { .. }));
}

/// Given PI as both input and basis, identification returns their unit relation.
#[test]
fn exact_pi_basis_both_precisions() {
    fn check<T: Float>() {
        let mut coeffs = [0; 2];
        assert_eq!(
            identify_linear(T::PI, &[T::PI], 100, 1000, &mut coeffs),
            Ok(())
        );
        assert_eq!(coeffs, [1, -1]);
    }
    check::<f32>();
    check::<f64>();
}
