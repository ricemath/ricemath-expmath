//! Exact fixture replay and residual properties for integer kernels and solutions.
use ricemath_expmath::Error;
use ricemath_expmath::lll::{integer_kernel, solve_integer};

#[test]
fn validation_precedes_computation() {
    assert!(matches!(integer_kernel(&[], 0, &mut []), Err(Error::InvalidInput { name: "cols", .. })));
    assert!(matches!(solve_integer(&[1], 1, &[1], &mut []), Err(Error::InvalidInput { name: "x", .. })));
}
