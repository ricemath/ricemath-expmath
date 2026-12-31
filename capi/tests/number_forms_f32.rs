//! Calls of the shared index examples at both C precisions.
use core::ptr::null_mut;
use ricemath_expmath::Float;
use ricemath_expmath_capi::*;
macro_rules! call {
    ($expression:expr) => {{
        // SAFETY: local buffers are live, disjoint and match the supplied lengths.
        unsafe { $expression }
    }};
}

#[test]
fn constant_index_example() {
    let plain = {
        let mut result = 0.0_f64;
        assert_eq!(
            call!(rm_expmath_constant(1, &raw mut result, null_mut())),
            0
        );
        result
    };
    let single = {
        let mut result = 0.0_f32;
        assert_eq!(
            call!(rm_expmath_constant_f32(1, &raw mut result, null_mut())),
            0
        );
        result
    };
    assert_eq!(single.to_bits(), f32::from_f64(plain).to_bits());
}

#[test]
fn cf_value_index_example() {
    let plain = {
        let terms = [2_i64, 1];
        let mut result = 0.0_f64;
        assert_eq!(
            call!(rm_expmath_cf_value(
                terms.as_ptr(),
                2,
                &raw mut result,
                null_mut()
            )),
            0
        );
        result
    };
    let single = {
        let terms = [2_i64, 1];
        let mut result = 0.0_f32;
        assert_eq!(
            call!(rm_expmath_cf_value_f32(
                terms.as_ptr(),
                2,
                &raw mut result,
                null_mut()
            )),
            0
        );
        result
    };
    assert_eq!(single.to_bits(), f32::from_f64(plain).to_bits());
}

#[test]
fn cf_terms_index_example() {
    let plain = {
        let mut terms = [0_i64; 4];
        let mut n = 0_usize;
        let mut complete = 0_i32;
        assert_eq!(
            call!(rm_expmath_cf_terms(
                2.75,
                terms.as_mut_ptr(),
                4,
                &raw mut n,
                &raw mut complete,
                null_mut()
            )),
            0
        );
        (terms, n, complete)
    };
    let single = {
        let mut terms = [0_i64; 4];
        let mut n = 0_usize;
        let mut complete = 0_i32;
        assert_eq!(
            call!(rm_expmath_cf_terms_f32(
                2.75,
                terms.as_mut_ptr(),
                4,
                &raw mut n,
                &raw mut complete,
                null_mut()
            )),
            0
        );
        (terms, n, complete)
    };
    assert_eq!(single, plain);
}

#[test]
fn best_rational_index_example() {
    let plain = {
        let mut p = 0_i64;
        let mut q = 0_u32;
        assert_eq!(
            call!(rm_expmath_best_rational(
                2.75,
                100,
                &raw mut p,
                &raw mut q,
                null_mut()
            )),
            0
        );
        (p, q)
    };
    let single = {
        let mut p = 0_i64;
        let mut q = 0_u32;
        assert_eq!(
            call!(rm_expmath_best_rational_f32(
                2.75,
                100,
                &raw mut p,
                &raw mut q,
                null_mut()
            )),
            0
        );
        (p, q)
    };
    assert_eq!(single, plain);
}

#[test]
fn rational_within_index_example() {
    let plain = {
        let mut p = 0_i64;
        let mut q = 0_u32;
        assert_eq!(
            call!(rm_expmath_rational_within(
                2.75,
                0.125,
                &raw mut p,
                &raw mut q,
                null_mut()
            )),
            0
        );
        (p, q)
    };
    let single = {
        let mut p = 0_i64;
        let mut q = 0_u32;
        assert_eq!(
            call!(rm_expmath_rational_within_f32(
                2.75,
                0.125,
                &raw mut p,
                &raw mut q,
                null_mut()
            )),
            0
        );
        (p, q)
    };
    assert_eq!(single, plain);
}

#[test]
fn find_poly_index_example() {
    let plain = {
        let mut coeffs = [0_i64; 2];
        assert_eq!(
            call!(rm_expmath_find_poly(
                1.5,
                100,
                1000,
                coeffs.as_mut_ptr(),
                2,
                null_mut()
            )),
            0
        );
        coeffs
    };
    let single = {
        let mut coeffs = [0_i64; 2];
        assert_eq!(
            call!(rm_expmath_find_poly_f32(
                1.5,
                100,
                1000,
                coeffs.as_mut_ptr(),
                2,
                null_mut()
            )),
            0
        );
        coeffs
    };
    assert_eq!(single, plain);
}

#[test]
fn identify_linear_index_example() {
    let plain = {
        let basis = [1.0_f64];
        let mut coeffs = [0_i64; 2];
        assert_eq!(
            call!(rm_expmath_identify_linear(
                1.5,
                basis.as_ptr(),
                1,
                100,
                1000,
                coeffs.as_mut_ptr(),
                2,
                null_mut()
            )),
            0
        );
        coeffs
    };
    let single = {
        let basis = [1.0_f32];
        let mut coeffs = [0_i64; 2];
        assert_eq!(
            call!(rm_expmath_identify_linear_f32(
                1.5,
                basis.as_ptr(),
                1,
                100,
                1000,
                coeffs.as_mut_ptr(),
                2,
                null_mut()
            )),
            0
        );
        coeffs
    };
    assert_eq!(single, plain);
}

#[test]
fn pslq_index_example() {
    let plain = {
        let x = [1.0_f64, 1.5];
        let mut rel = [0_i64; 2];
        let mut iterations = 0_u32;
        assert_eq!(
            call!(rm_expmath_pslq(
                x.as_ptr(),
                2,
                100,
                1000,
                rel.as_mut_ptr(),
                2,
                &raw mut iterations,
                null_mut()
            )),
            0
        );
        (rel, iterations)
    };
    let single = {
        let x = [1.0_f32, 1.5];
        let mut rel = [0_i64; 2];
        let mut iterations = 0_u32;
        assert_eq!(
            call!(rm_expmath_pslq_f32(
                x.as_ptr(),
                2,
                100,
                1000,
                rel.as_mut_ptr(),
                2,
                &raw mut iterations,
                null_mut()
            )),
            0
        );
        (rel, iterations)
    };
    assert_eq!(single, plain);
}

#[test]
fn pade_eval_index_example() {
    let plain = {
        let num = [1.0_f64, 0.5];
        let den = [1.0_f64, -0.5];
        let mut result = 0.0_f64;
        assert_eq!(
            call!(rm_expmath_pade_eval(
                num.as_ptr(),
                2,
                den.as_ptr(),
                2,
                0.5,
                &raw mut result,
                null_mut()
            )),
            0
        );
        result
    };
    let single = {
        let num = [1.0_f32, 0.5];
        let den = [1.0_f32, -0.5];
        let mut result = 0.0_f32;
        assert_eq!(
            call!(rm_expmath_pade_eval_f32(
                num.as_ptr(),
                2,
                den.as_ptr(),
                2,
                0.5,
                &raw mut result,
                null_mut()
            )),
            0
        );
        result
    };
    assert_eq!(single.to_bits(), f32::from_f64(plain).to_bits());
}

#[test]
fn pade_index_example() {
    let plain = {
        let c = [1.0_f64, 1.0, 0.5];
        let mut num = [0.0_f64; 2];
        let mut den = [0.0_f64; 2];
        let mut work = [0.0_f64; 2];
        assert_eq!(
            call!(rm_expmath_pade(
                c.as_ptr(),
                3,
                num.as_mut_ptr(),
                2,
                den.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                null_mut()
            )),
            0
        );
        (num, den)
    };
    let single = {
        let c = [1.0_f32, 1.0, 0.5];
        let mut num = [0.0_f32; 2];
        let mut den = [0.0_f32; 2];
        let mut work = [0.0_f32; 2];
        assert_eq!(
            call!(rm_expmath_pade_f32(
                c.as_ptr(),
                3,
                num.as_mut_ptr(),
                2,
                den.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                2,
                null_mut()
            )),
            0
        );
        (num, den)
    };
    for (a, b) in plain
        .0
        .into_iter()
        .chain(plain.1)
        .zip(single.0.into_iter().chain(single.1))
    {
        assert_eq!(b.to_bits(), f32::from_f64(a).to_bits());
    }
}

#[test]
fn series_reciprocal_index_example() {
    let plain = {
        let input = [1.0_f64, 1.0, 0.0];
        let mut out = [0.0_f64; 3];
        assert_eq!(
            call!(rm_expmath_series_reciprocal(
                input.as_ptr(),
                3,
                out.as_mut_ptr(),
                3,
                null_mut()
            )),
            0
        );
        out
    };
    let single = {
        let input = [1.0_f32, 1.0, 0.0];
        let mut out = [0.0_f32; 3];
        assert_eq!(
            call!(rm_expmath_series_reciprocal_f32(
                input.as_ptr(),
                3,
                out.as_mut_ptr(),
                3,
                null_mut()
            )),
            0
        );
        out
    };
    for (a, b) in plain.into_iter().zip(single) {
        assert_eq!(b.to_bits(), f32::from_f64(a).to_bits());
    }
}

#[test]
fn series_exp_index_example() {
    let plain = {
        let input = [0.0_f64, 1.0, 0.0];
        let mut out = [0.0_f64; 3];
        assert_eq!(
            call!(rm_expmath_series_exp(
                input.as_ptr(),
                3,
                out.as_mut_ptr(),
                3,
                null_mut()
            )),
            0
        );
        out
    };
    let single = {
        let input = [0.0_f32, 1.0, 0.0];
        let mut out = [0.0_f32; 3];
        assert_eq!(
            call!(rm_expmath_series_exp_f32(
                input.as_ptr(),
                3,
                out.as_mut_ptr(),
                3,
                null_mut()
            )),
            0
        );
        out
    };
    for (a, b) in plain.into_iter().zip(single) {
        assert_eq!(b.to_bits(), f32::from_f64(a).to_bits());
    }
}

#[test]
fn series_log_index_example() {
    let plain = {
        let input = [1.0_f64, 1.0, 0.0];
        let mut out = [0.0_f64; 3];
        assert_eq!(
            call!(rm_expmath_series_log(
                input.as_ptr(),
                3,
                out.as_mut_ptr(),
                3,
                null_mut()
            )),
            0
        );
        out
    };
    let single = {
        let input = [1.0_f32, 1.0, 0.0];
        let mut out = [0.0_f32; 3];
        assert_eq!(
            call!(rm_expmath_series_log_f32(
                input.as_ptr(),
                3,
                out.as_mut_ptr(),
                3,
                null_mut()
            )),
            0
        );
        out
    };
    for (a, b) in plain.into_iter().zip(single) {
        assert_eq!(b.to_bits(), f32::from_f64(a).to_bits());
    }
}
