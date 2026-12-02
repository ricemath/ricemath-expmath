//! Stateless C boundary for constants and continued fractions; buffers belong to the caller.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_expmath::{Constant, Error, Float, constants, contfrac};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // The core functions return errors and do not panic; a static library is the last Rust
    // artifact of a firmware image, so it must hold the handler; firmware links one Rust static library only.
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_EXPMATH_OK: i32 = 0;
/// An Error::InvalidInput.
pub const RM_EXPMATH_INVALID_INPUT: i32 = 1;
/// An Error::NoValue.
pub const RM_EXPMATH_NO_VALUE: i32 = 2;
/// A null caller pointer.
pub const RM_EXPMATH_NULL_POINTER: i32 = 3;
/// A caught panic.
pub const RM_EXPMATH_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_EXPMATH_UNKNOWN_ERROR: i32 = 5;
/// Constant code for PI.
pub const RM_EXPMATH_CONSTANT_PI: i32 = 0;
/// Constant code for E.
pub const RM_EXPMATH_CONSTANT_E: i32 = 1;
/// Constant code for LN2.
pub const RM_EXPMATH_CONSTANT_LN2: i32 = 2;
/// Constant code for LN10.
pub const RM_EXPMATH_CONSTANT_LN10: i32 = 3;
/// Constant code for SQRT2.
pub const RM_EXPMATH_CONSTANT_SQRT2: i32 = 4;
/// Constant code for SQRT3.
pub const RM_EXPMATH_CONSTANT_SQRT3: i32 = 5;
/// Constant code for GOLDEN_RATIO.
pub const RM_EXPMATH_CONSTANT_GOLDEN_RATIO: i32 = 6;
/// Constant code for EULER_GAMMA.
pub const RM_EXPMATH_CONSTANT_EULER_GAMMA: i32 = 7;
/// Constant code for CATALAN.
pub const RM_EXPMATH_CONSTANT_CATALAN: i32 = 8;
/// Constant code for ZETA3.
pub const RM_EXPMATH_CONSTANT_ZETA3: i32 = 9;
/// Constant code for KHINCHIN.
pub const RM_EXPMATH_CONSTANT_KHINCHIN: i32 = 10;
/// Constant code for GLAISHER.
pub const RM_EXPMATH_CONSTANT_GLAISHER: i32 = 11;

fn code(kind: i32, name: &str, params: &[&str]) -> i32 {
    (1..)
        .zip(params)
        .find(|(_, p)| **p == name)
        .map_or(kind, |(p, _)| kind + 256 * p)
}
/// Encode an error using the first matching C parameter name, or its kind alone.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => code(RM_EXPMATH_INVALID_INPUT, name, params),
        Error::NoValue { .. } => RM_EXPMATH_NO_VALUE,
        _ => RM_EXPMATH_UNKNOWN_ERROR,
    }
}
/// Decode one of the twelve supported constant codes.
/// # Errors
/// Returns `InvalidInput` for a code outside 0 to 11.
pub fn constant_of(code: i32) -> Result<Constant, Error> {
    let invalid = Error::InvalidInput {
        name: "c",
        reason: "must be 0 to 11 (an RM_EXPMATH_CONSTANT_* code)",
    };
    if !(0..=11).contains(&code) {
        return Err(invalid);
    }
    usize::try_from(code)
        .ok()
        .and_then(|i| Constant::ALL.get(i))
        .copied()
        .ok_or(invalid)
}

enum Fail {
    Null(&'static str),
    Core(Error),
}
impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
fn not_null<T>(name: &'static str, pointer: *const T) -> Result<(), Fail> {
    if pointer.is_null() {
        Err(Fail::Null(name))
    } else {
        Ok(())
    }
}
fn finish(params: &[&str], body: impl FnOnce() -> Result<(), Fail>) -> i32 {
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(body)) {
        Ok(result) => result,
        Err(_) => return RM_EXPMATH_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = body();
    match result {
        Ok(()) => RM_EXPMATH_OK,
        Err(Fail::Null(name)) => code(RM_EXPMATH_NULL_POINTER, name, params),
        Err(Fail::Core(e)) => error_code(&e, params),
    }
}
unsafe fn read<'a, T>(
    name: &'static str,
    pointer: *const T,
    length: usize,
) -> Result<&'a [T], Fail> {
    not_null(name, pointer)?;
    // SAFETY: the caller guarantees a live, aligned readable buffer for this lifetime and length.
    Ok(unsafe { core::slice::from_raw_parts(pointer, length) })
}
unsafe fn write<'a, T>(
    name: &'static str,
    pointer: *mut T,
    length: usize,
) -> Result<&'a mut [T], Fail> {
    not_null(name, pointer)?;
    // SAFETY: the caller guarantees an exclusive, live, aligned buffer for this lifetime and length.
    Ok(unsafe { core::slice::from_raw_parts_mut(pointer, length) })
}
macro_rules! ty {
    (num, $t:ty) => { $t }; (num_out, $t:ty) => { *mut $t };
    (i32, $t:ty) => { i32 }; (i32_out, $t:ty) => { *mut i32 };
    (i64_in, $t:ty) => { *const i64 }; (i64_out, $t:ty) => { *mut i64 };
    (size, $t:ty) => { usize }; (size_out, $t:ty) => { *mut usize };
}
macro_rules! export_single {
    ($doc:literal, $name:ident, $body:ident, $($param:ident: $ty:ident),*) => {
        export_single! { @impl $doc, $name, $body, f64, $($param: $ty),* }
    };
    (@impl $doc:literal, $name:ident, $body:ident, $t:ty, $($param:ident: $ty:ident),*) => {
        #[doc = $doc]
        /// # Safety
        /// Non-null pointers must be aligned and valid for their lengths (outputs writable).
        /// Buffers and output values must not overlap, and their sizes must fit in `isize`.
        /// Null pointers are rejected, including for zero lengths. No concurrent access to outputs.
        /// Output buffers may contain a prefix after a core error; scalar outputs stay unchanged.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($param: ty!($ty, $t)),*) -> i32 {
            finish(&[$(stringify!($param)),*], || {
                // SAFETY: the exported caller contract is passed through to the boundary body.
                unsafe { $body($($param),*) }
            })
        }
    };
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, $body:ident, $($param:ident: $ty:ident),*) => {
        export_single! { @impl $doc, $f64, $body, f64, $($param: $ty),* }
        export_single! { @impl $doc, $f32, $body, f32, $($param: $ty),* }
    };
}
unsafe fn constant<T: Float>(c: i32, out: *mut T) -> Result<(), Fail> {
    not_null("out", out)?;
    let value = constants::constant(constant_of(c)?);
    // SAFETY: out was checked non-null and the caller guarantees writable storage.
    unsafe {
        out.write(value);
    }
    Ok(())
}
unsafe fn constant_dd(c: i32, out_hi: *mut f64, out_lo: *mut f64) -> Result<(), Fail> {
    not_null("out_hi", out_hi)?;
    not_null("out_lo", out_lo)?;
    let (hi, lo) = constants::constant_dd(constant_of(c)?);
    // SAFETY: out_hi was checked non-null and the caller guarantees writable storage.
    unsafe {
        out_hi.write(hi);
    }
    // SAFETY: out_lo was checked non-null and the caller guarantees disjoint writable storage.
    unsafe {
        out_lo.write(lo);
    }
    Ok(())
}
unsafe fn cf_terms<T: Float>(
    x: T,
    terms: *mut i64,
    terms_len: usize,
    out_n: *mut usize,
    out_complete: *mut i32,
) -> Result<(), Fail> {
    not_null("terms", terms)?;
    not_null("out_n", out_n)?;
    not_null("out_complete", out_complete)?;
    // SAFETY: caller supplies exclusive storage of terms_len entries.
    let terms = unsafe { write("terms", terms, terms_len)? };
    let (n, complete) = contfrac::cf_terms(x, terms)?;
    // SAFETY: out_n was checked and caller supplies disjoint writable storage.
    unsafe {
        out_n.write(n);
    }
    // SAFETY: out_complete was checked and caller supplies disjoint writable storage.
    unsafe {
        out_complete.write(i32::from(complete));
    }
    Ok(())
}
unsafe fn convergents(
    terms: *const i64,
    terms_len: usize,
    p: *mut i64,
    p_len: usize,
    q: *mut i64,
    q_len: usize,
) -> Result<(), Fail> {
    not_null("terms", terms)?;
    not_null("p", p)?;
    not_null("q", q)?;
    // SAFETY: caller supplies readable terms_len entries, disjoint from outputs.
    let terms = unsafe { read("terms", terms, terms_len)? };
    // SAFETY: caller supplies p_len exclusive writable entries, disjoint from other buffers.
    let p = unsafe { write("p", p, p_len)? };
    // SAFETY: caller supplies q_len exclusive writable entries, disjoint from other buffers.
    let q = unsafe { write("q", q, q_len)? };
    Ok(contfrac::convergents(terms, p, q)?)
}
unsafe fn cf_value<T: Float>(terms: *const i64, terms_len: usize, out: *mut T) -> Result<(), Fail> {
    not_null("terms", terms)?;
    not_null("out", out)?;
    // SAFETY: caller supplies terms_len readable entries, disjoint from out.
    let terms = unsafe { read("terms", terms, terms_len)? };
    let value = contfrac::cf_value(terms)?;
    // SAFETY: out was checked and caller supplies writable storage.
    unsafe {
        out.write(value);
    }
    Ok(())
}
export! { "Return a mathematical constant.", rm_expmath_constant, rm_expmath_constant_f32, constant, c: i32, out: num_out }
export_single! { "Return a double-double constant.", rm_expmath_constant_dd, constant_dd, c: i32, out_hi: num_out, out_lo: num_out }
export! { "Expand a float into continued fraction terms.", rm_expmath_cf_terms, rm_expmath_cf_terms_f32, cf_terms, x: num, terms: i64_out, terms_len: size, out_n: size_out, out_complete: i32_out }
export_single! { "Compute integer convergents.", rm_expmath_convergents, convergents, terms: i64_in, terms_len: size, p: i64_out, p_len: size, q: i64_out, q_len: size }
export! { "Evaluate continued fraction terms.", rm_expmath_cf_value, rm_expmath_cf_value_f32, cf_value, terms: i64_in, terms_len: size, out: num_out }

/// Extract the error kind from a complete result code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static NUL-terminated name of an error kind from a complete result code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_error_kind_name(code: i32) -> *const c_char {
    match rm_expmath_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the core version as a static NUL-terminated string.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_expmath_version() -> *const c_char {
    static VERSION: [u8; ricemath_expmath::VERSION.len() + 1] = const {
        let mut result = [0; ricemath_expmath::VERSION.len() + 1];
        let mut input = ricemath_expmath::VERSION.as_bytes();
        let mut output = result.as_mut_slice();
        while let (Some((&byte, rest)), Some((slot, tail))) =
            (input.split_first(), output.split_first_mut())
        {
            *slot = byte;
            input = rest;
            output = tail;
        }
        result
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        ptr::{null, null_mut},
    };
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
                    assert_eq!(out.to_bits(), <$t>::from(19_u16).to_bits());
                    assert_eq!(call!($constant(c, null_mut())), 515);
                }
                assert_eq!(call!($constant(0, null_mut())), 515);
                let mut buf = [91; 8];
                let mut expected = buf;
                let (mut n, mut complete) = (99, 99);
                let result = contfrac::cf_terms(<$t>::PI, &mut expected);
                assert_eq!(
                    call!($terms(
                        <$t>::PI,
                        buf.as_mut_ptr(),
                        8,
                        &raw mut n,
                        &raw mut complete
                    )),
                    0
                );
                assert_eq!(result, Ok((n, complete == 1)));
                assert_eq!(buf, expected);
                assert_eq!(
                    call!($terms(
                        -2.75,
                        buf.as_mut_ptr(),
                        8,
                        &raw mut n,
                        &raw mut complete
                    )),
                    0
                );
                assert_eq!((n, complete), (2, 1));
                assert_eq!(buf.get(..2), Some([-3, 4].as_slice()));
                for (x, len, code) in [(<$t>::NAN, 8, 257), (1.0, 0, 513), (1e-30, 8, 2)] {
                    (n, complete) = (99, 99);
                    assert_eq!(
                        call!($terms(
                            x,
                            buf.as_mut_ptr(),
                            len,
                            &raw mut n,
                            &raw mut complete
                        )),
                        code
                    );
                    assert_eq!((n, complete), (99, 99));
                }
                assert_eq!(
                    call!($terms(1.0, null_mut(), 0, &raw mut n, &raw mut complete)),
                    515
                );
                assert_eq!(
                    call!($terms(
                        1.0,
                        buf.as_mut_ptr(),
                        8,
                        null_mut(),
                        &raw mut complete
                    )),
                    1027
                );
                assert_eq!(
                    call!($terms(1.0, buf.as_mut_ptr(), 8, &raw mut n, null_mut())),
                    1283
                );
                assert_eq!(
                    call!($terms(1.0, null_mut(), 8, null_mut(), &raw mut complete)),
                    515
                );
                assert_eq!((n, complete), (99, 99));
                let terms = [-3, 4];
                assert_eq!(call!($value(terms.as_ptr(), 2, &raw mut out)), 0);
                assert_eq!(out.to_bits(), <$t>::from_f64(-2.75).to_bits());
                assert_eq!(
                    out.to_bits(),
                    contfrac::cf_value::<$t>(&terms)
                        .map(<$t>::to_bits)
                        .unwrap_or_default()
                );
                for (ptr, len, code) in
                    [(terms.as_ptr(), 0, 257), (null(), 0, 259), (null(), 2, 259)]
                {
                    out = 19.0;
                    assert_eq!(call!($value(ptr, len, &raw mut out)), code);
                    assert_eq!(out.to_bits(), <$t>::from(19_u16).to_bits());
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
            assert_eq!(
                call!(rm_expmath_constant_dd(c, &raw mut hi, &raw mut lo)),
                0
            );
            let (a, b) = constants::constant_dd(expected);
            assert_eq!((hi.to_bits(), lo.to_bits()), (a.to_bits(), b.to_bits()));
        }
        (hi, lo) = (19.0, 19.0);
        assert_eq!(
            call!(rm_expmath_constant_dd(0, null_mut(), &raw mut lo)),
            515
        );
        assert_eq!(
            call!(rm_expmath_constant_dd(0, &raw mut hi, null_mut())),
            771
        );
        assert_eq!(
            (hi.to_bits(), lo.to_bits()),
            (19.0_f64.to_bits(), 19.0_f64.to_bits())
        );
        let terms = [3, 7, 15, 1];
        let (mut p, mut q) = ([0; 4], [0; 4]);
        assert_eq!(
            call!(rm_expmath_convergents(
                terms.as_ptr(),
                4,
                p.as_mut_ptr(),
                4,
                q.as_mut_ptr(),
                4
            )),
            0
        );
        assert_eq!((p, q), ([3, 22, 333, 355], [1, 7, 106, 113]));
        for (pl, ql, code) in [(3, 4, 769), (4, 3, 1281)] {
            assert_eq!(
                call!(rm_expmath_convergents(
                    terms.as_ptr(),
                    4,
                    p.as_mut_ptr(),
                    pl,
                    q.as_mut_ptr(),
                    ql
                )),
                code
            );
            assert_eq!((p, q), ([3, 22, 333, 355], [1, 7, 106, 113]));
        }
    }
    #[test]
    fn codes_and_text() {
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "none",
                    reason: "r"
                },
                &["x"]
            ),
            1
        );
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["x"]), 2);
        assert_eq!(rm_expmath_error_kind(1281), 1);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (1281, c"invalid_input"),
            (99, c"unknown"),
        ] {
            // SAFETY: kind names are static NUL-terminated strings.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_expmath_error_kind_name(code)) },
                name
            );
        }
        // SAFETY: the version is a static NUL-terminated array.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_expmath_version()) }.to_bytes(),
            ricemath_expmath::VERSION.as_bytes()
        );
    }
    #[cfg(feature = "std")]
    #[test]
    fn catches_panic() {
        assert_eq!(
            finish(&[], || {
                assert!(core::hint::black_box(false));
                Ok(())
            }),
            4
        );
    }
}
