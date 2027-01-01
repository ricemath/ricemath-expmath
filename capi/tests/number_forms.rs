//! Number-form coverage follows the shared index and checks conversion failures.
use core::ptr::null_mut;
use ricemath_expmath_capi::*;

macro_rules! call {
    ($expression:expr) => {{
        // SAFETY: each test supplies live, aligned, disjoint buffers with matching lengths.
        unsafe { $expression }
    }};
}

#[test]
fn rounded_forms_refuse_inexact_integers_and_zero_denominators() {
    let mut out = RmRatio { num: 0, den: 1 };
    // SAFETY: output is writable and disjoint; detail may be null.

    assert_eq!(
        rm_expmath_error_kind(call!(rm_expmath_best_rational_i64(
            9_007_199_254_740_993,
            100,
            &raw mut out,
            null_mut(),
        ))),
        RM_EXPMATH_INVALID_INPUT
    );
    assert_eq!(
        rm_expmath_error_kind(call!(rm_expmath_best_rational_ratio(
            RmRatio { num: 1, den: 0 },
            100,
            &raw mut out,
            null_mut(),
        ))),
        RM_EXPMATH_INVALID_INPUT
    );

    assert_eq!((out.num, out.den), (0, 1));
}

#[test]
fn every_index_form_has_a_declaration_or_a_documented_reason() {
    let header = include_str!("../include/ricemath_expmath.h");
    let page = include_str!("../../docs/c-api.md");
    for line in include_str!("../../docs/number-forms.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[1];
        for (column, suffix) in [(3, "f32"), (4, "u"), (5, "ratio"), (6, "i64")] {
            if fields[column] == "-" {
                continue;
            }
            let export = format!("rm_expmath_{name}_{suffix}");
            assert!(
                header.contains(&format!(" {export}("))
                    || page.contains(&format!("| `{name}` | `{suffix}` |")),
                "no declaration or reason for {export}"
            );
        }
    }
}

#[test]
fn scalar_examples_agree_with_plain_and_exact_outputs() {
    let mut exact = RmRatio { num: 0, den: 1 };
    let mut p = 0;
    let mut q = 0;
    let ratio = |num, den| RmRatio { num, den };
    // SAFETY: all buffers are live, disjoint and sized by their lengths.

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
    assert_eq!(
        call!(rm_expmath_best_rational_ratio(
            ratio(11, 4),
            100,
            &raw mut exact,
            null_mut()
        )),
        0
    );
    assert_eq!((exact.num, exact.den), (p, i64::from(q)));
    assert_eq!(
        call!(rm_expmath_best_rational_i64(
            2,
            100,
            &raw mut exact,
            null_mut()
        )),
        0
    );
    assert_eq!((exact.num, exact.den), (2, 1));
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
    assert_eq!(
        call!(rm_expmath_rational_within_ratio(
            ratio(11, 4),
            ratio(1, 8),
            &raw mut exact,
            null_mut()
        )),
        0
    );
    assert_eq!((exact.num, exact.den), (p, i64::from(q)));
    assert_eq!(
        call!(rm_expmath_rational_within_i64(
            2,
            1,
            &raw mut exact,
            null_mut()
        )),
        0
    );
    assert_eq!(
        call!(rm_expmath_rational_within(
            2.0,
            1.0,
            &raw mut p,
            &raw mut q,
            null_mut()
        )),
        0
    );
    assert_eq!((exact.num, exact.den), (p, i64::from(q)));
}

#[test]
fn continued_fraction_examples() {
    let ratio = |num, den| RmRatio { num, den };
    let mut plain = [0; 4];
    let mut terms = [0; 4];
    let mut n = 0;
    let mut done = 0;
    let mut m = 0;
    let mut complete = 0;
    assert_eq!(
        call!(rm_expmath_cf_terms(
            2.75,
            plain.as_mut_ptr(),
            4,
            &raw mut n,
            &raw mut done,
            null_mut()
        )),
        0
    );
    assert_eq!(
        call!(rm_expmath_cf_terms_ratio(
            ratio(11, 4),
            terms.as_mut_ptr(),
            4,
            &raw mut m,
            &raw mut complete,
            null_mut()
        )),
        0
    );
    assert_eq!((terms, m, complete), (plain, n, done));
    assert_eq!(
        call!(rm_expmath_cf_terms_i64(
            2,
            terms.as_mut_ptr(),
            4,
            &raw mut m,
            &raw mut complete,
            null_mut()
        )),
        0
    );
    assert_eq!((terms[0], m, complete), (2, 1, 1));
}

#[test]
fn polynomial_examples() {
    let ratio = |num, den| RmRatio { num, den };
    let mut a = [0; 2];
    let mut b = [0; 2];
    assert_eq!(
        call!(rm_expmath_find_poly(
            1.5,
            100,
            1000,
            a.as_mut_ptr(),
            2,
            null_mut()
        )),
        0
    );
    assert_eq!(
        call!(rm_expmath_find_poly_ratio(
            ratio(3, 2),
            100,
            1000,
            b.as_mut_ptr(),
            2,
            null_mut()
        )),
        0
    );
    assert_eq!(a, b);
    assert_eq!(
        call!(rm_expmath_find_poly_i64(
            2,
            100,
            1000,
            b.as_mut_ptr(),
            2,
            null_mut()
        )),
        0
    );
    assert_eq!(
        call!(rm_expmath_find_poly(
            2.0,
            100,
            1000,
            a.as_mut_ptr(),
            2,
            null_mut()
        )),
        0
    );
    assert_eq!(a, b);
}

#[test]
fn double_double_single_components() {
    let mut hi = 0.0;
    let mut lo = 0.0;
    assert_eq!(
        call!(rm_expmath_constant_dd_f32(
            1,
            &raw mut hi,
            &raw mut lo,
            null_mut()
        )),
        0
    );
    let (h, l) = ricemath_expmath::constants::constant_dd(ricemath_expmath::Constant::E);
    assert_eq!(
        hi.to_bits(),
        <f32 as ricemath_expmath::Float>::from_f64(h).to_bits()
    );
    assert_eq!(
        lo.to_bits(),
        <f32 as ricemath_expmath::Float>::from_f64(l).to_bits()
    );
}

#[test]
fn conversion_errors_preserve_outputs_and_report_argument_positions() {
    let mut out = RmRatio { num: 7, den: 9 };
    let mut terms = [7; 4];
    let mut n = 11;
    let mut complete = 12;
    let mut coeffs = [7; 2];
    let big = 9_007_199_254_740_993;
    // SAFETY: all outputs are valid and disjoint; null is used only to test null rejection.

    for value in [
        RmRatio { num: 1, den: 0 },
        RmRatio { num: big, den: 1 },
        RmRatio { num: -big, den: -1 },
    ] {
        assert_eq!(
            call!(rm_expmath_rational_within_ratio(
                value,
                RmRatio { num: 1, den: 8 },
                &raw mut out,
                null_mut()
            )),
            257
        );
        assert_eq!(
            call!(rm_expmath_cf_terms_ratio(
                value,
                terms.as_mut_ptr(),
                4,
                &raw mut n,
                &raw mut complete,
                null_mut()
            )),
            257
        );
        assert_eq!(
            call!(rm_expmath_find_poly_ratio(
                value,
                100,
                1000,
                coeffs.as_mut_ptr(),
                2,
                null_mut()
            )),
            257
        );
    }
    assert_eq!(
        call!(rm_expmath_rational_within_i64(
            1,
            big,
            &raw mut out,
            null_mut()
        )),
        513
    );
    assert_eq!(
        call!(rm_expmath_cf_terms_i64(
            big,
            terms.as_mut_ptr(),
            4,
            &raw mut n,
            &raw mut complete,
            null_mut()
        )),
        257
    );
    assert_eq!(
        call!(rm_expmath_find_poly_i64(
            big,
            100,
            1000,
            coeffs.as_mut_ptr(),
            2,
            null_mut()
        )),
        257
    );

    assert_eq!((out.num, out.den), (7, 9));
    assert_eq!((terms, n, complete, coeffs), ([7; 4], 11, 12, [7; 2]));
}

#[test]
fn single_precision_rejects_above_range_input() {
    let mut f = 7.0_f32;
    // A value above f32 range arrives as infinity and must be rejected by the core.
    assert_ne!(
        call!(rm_expmath_pade_eval_f32(
            [1.0].as_ptr(),
            1,
            [1.0].as_ptr(),
            1,
            f32::INFINITY,
            &raw mut f,
            null_mut()
        )),
        0
    );
    assert_eq!(f.to_bits(), 7.0_f32.to_bits());
}

#[test]
fn null_output_precedes_conversion_failure() {
    assert_eq!(
        call!(rm_expmath_best_rational_ratio(
            RmRatio { num: 1, den: 0 },
            100,
            null_mut(),
            null_mut()
        )),
        771
    );
}
