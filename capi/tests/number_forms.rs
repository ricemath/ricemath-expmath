//! Number-form coverage follows the shared index and checks conversion failures.
use core::ptr::null_mut;
use ricemath_expmath_capi::*;

#[test]
fn rounded_forms_refuse_inexact_integers_and_zero_denominators() {
    let mut out = RmRatio { num: 0, den: 1 };
    // SAFETY: output is writable and disjoint; detail may be null.
    unsafe {
        assert_eq!(
            rm_expmath_error_kind(rm_expmath_best_rational_i64(
                9_007_199_254_740_993,
                100,
                &mut out,
                null_mut(),
            )),
            RM_EXPMATH_INVALID_INPUT
        );
        assert_eq!(
            rm_expmath_error_kind(rm_expmath_best_rational_ratio(
                RmRatio { num: 1, den: 0 },
                100,
                &mut out,
                null_mut(),
            )),
            RM_EXPMATH_INVALID_INPUT
        );
    }
    assert_eq!((out.num, out.den), (0, 1));
}
