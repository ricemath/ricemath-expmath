#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, ptr::{null, null_mut}};
    macro_rules! call {
        ($f:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: test buffers are live, aligned and disjoint; nulls exercise rejection.
            unsafe { $f($($arg),*) }
        }};
    }
    macro_rules! floats {
        ($test:ident, $t:ty, $constant:ident, $terms:ident, $value:ident) => {
            #[test]
            fn $test() {
                let mut out: $t = 19.0;
                for (c, expected) in (0..12).zip(Constant::ALL) {
                    assert_eq!(call!($constant(c, &raw mut out)), 0);
                    assert_eq!(out.to_bits(), constants::constant::<$t>(expected).to_bits());
                }
                for c in [-1, 12] {
                    out = 19.0;
                    assert_eq!(call!($constant(c, &raw mut out)), 257);
                    assert_eq!(out.to_bits(), (19.0 as $t).to_bits());
                    assert_eq!(call!($constant(c, null_mut())), 515);
                }
                assert_eq!(call!($constant(0, null_mut())), 515);
                let mut buf = [91; 8];
                let mut expected = buf;
                let (mut n, mut complete) = (99, 99);
                let result = contfrac::cf_terms(<$t>::PI, &mut expected);
                assert_eq!(call!($terms(<$t>::PI, buf.as_mut_ptr(), 8, &raw mut n, &raw mut complete)), 0);
                assert_eq!(result, Ok((n, complete == 1)));
                assert_eq!(buf, expected);
                assert_eq!(call!($terms(-2.75, buf.as_mut_ptr(), 8, &raw mut n, &raw mut complete)), 0);
                assert_eq!((n, complete), (2, 1));
                assert_eq!(buf.get(..2), Some([-3, 4].as_slice()));
                for (x, len, code) in [(<$t>::NAN, 8, 257), (1.0, 0, 513), (1e-30, 8, 2)] {
                    (n, complete) = (99, 99);
                    assert_eq!(call!($terms(x, buf.as_mut_ptr(), len, &raw mut n, &raw mut complete)), code);
                    assert_eq!((n, complete), (99, 99));
                }
                assert_eq!(call!($terms(1.0, null_mut(), 0, &raw mut n, &raw mut complete)), 515);
                assert_eq!(call!($terms(1.0, buf.as_mut_ptr(), 8, null_mut(), &raw mut complete)), 1027);
                assert_eq!(call!($terms(1.0, buf.as_mut_ptr(), 8, &raw mut n, null_mut())), 1283);
                assert_eq!(call!($terms(1.0, null_mut(), 8, null_mut(), &raw mut complete)), 515);
                assert_eq!((n, complete), (99, 99));
                let terms = [-3, 4];
                assert_eq!(call!($value(terms.as_ptr(), 2, &raw mut out)), 0);
                assert_eq!(out.to_bits(), (-2.75 as $t).to_bits());
                assert_eq!(out.to_bits(), contfrac::cf_value::<$t>(&terms).map(<$t>::to_bits).unwrap_or_default());
                for (ptr, len, code) in [(terms.as_ptr(), 0, 257), (null(), 0, 259), (null(), 2, 259)] {
                    out = 19.0;
                    assert_eq!(call!($value(ptr, len, &raw mut out)), code);
                    assert_eq!(out.to_bits(), (19.0 as $t).to_bits());
                }
            }
        };
    }
    floats! { f64_boundary, f64, rm_expmath_constant, rm_expmath_cf_terms, rm_expmath_cf_value }
    floats! { f32_boundary, f32, rm_expmath_constant_f32, rm_expmath_cf_terms_f32, rm_expmath_cf_value_f32 }
    #[test]
    fn integer_and_dd_boundary() {
        let (mut hi, mut lo) = (19.0_f64, 19.0_f64);
        for (c, expected) in (0..12).zip(Constant::ALL) {
            assert_eq!(call!(rm_expmath_constant_dd(c, &raw mut hi, &raw mut lo)), 0);
            let (a, b) = constants::constant_dd(expected);
            assert_eq!((hi.to_bits(), lo.to_bits()), (a.to_bits(), b.to_bits()));
        }
        (hi, lo) = (19.0, 19.0);
        assert_eq!(call!(rm_expmath_constant_dd(0, null_mut(), &raw mut lo)), 515);
        assert_eq!(call!(rm_expmath_constant_dd(0, &raw mut hi, null_mut())), 771);
        assert_eq!((hi.to_bits(), lo.to_bits()), (19.0_f64.to_bits(), 19.0_f64.to_bits()));
        let terms = [3, 7, 15, 1];
        let (mut p, mut q) = ([0; 4], [0; 4]);
        assert_eq!(call!(rm_expmath_convergents(terms.as_ptr(), 4, p.as_mut_ptr(), 4, q.as_mut_ptr(), 4)), 0);
        assert_eq!((p, q), ([3, 22, 333, 355], [1, 7, 106, 113]));
        for (pl, ql, code) in [(3, 4, 769), (4, 3, 1281)] {
            assert_eq!(call!(rm_expmath_convergents(terms.as_ptr(), 4, p.as_mut_ptr(), pl, q.as_mut_ptr(), ql)), code);
            assert_eq!((p, q), ([3, 22, 333, 355], [1, 7, 106, 113]));
        }
    }
    #[test]
    fn codes_and_text() {
        assert_eq!(error_code(&Error::InvalidInput { name: "none", reason: "r" }, &["x"]), 1);
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["x"]), 2);
        assert_eq!(rm_expmath_error_kind(1281), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (1281, c"invalid_input"), (99, c"unknown")] {
            // SAFETY: kind names are static NUL-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_expmath_error_kind_name(code)) }, name);
        }
        // SAFETY: the version is a static NUL-terminated array.
        assert_eq!(unsafe { CStr::from_ptr(rm_expmath_version()) }.to_bytes(), ricemath_expmath::VERSION.as_bytes());
    }
    #[cfg(feature = "std")]
    #[test]
    fn catches_panic() {
        assert_eq!(finish(&[], || { assert!(core::hint::black_box(false)); Ok(()) }), 4);
    }
}
