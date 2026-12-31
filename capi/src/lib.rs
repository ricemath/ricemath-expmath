//! Stateless C boundary for experimental mathematics; buffers belong to the caller.
#![cfg_attr(not(feature = "std"), no_std)]
mod number_forms;
pub use number_forms::*;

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
/// An `Error::InvalidInput`.
pub const RM_EXPMATH_INVALID_INPUT: i32 = 1;
/// An `Error::NoValue`.
pub const RM_EXPMATH_NO_VALUE: i32 = 2;
/// A null caller pointer.
pub const RM_EXPMATH_NULL_POINTER: i32 = 3;
/// A caught panic.
pub const RM_EXPMATH_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_EXPMATH_UNKNOWN_ERROR: i32 = 5;
/// The expected count is valid.
pub const RM_EXPMATH_DETAIL_EXPECTED: u32 = 1;
/// The found count is valid.
pub const RM_EXPMATH_DETAIL_FOUND: u32 = 2;
/// The index is valid.
pub const RM_EXPMATH_DETAIL_INDEX: u32 = 4;
/// The expected value is valid.
pub const RM_EXPMATH_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found value is valid.
pub const RM_EXPMATH_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error detail shared by both floating-point interfaces.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmExpmathErrorDetail {
    /// Complete result code, including the C argument position.
    pub code: i32,
    /// Validity bits for numeric fields; always zero for this crate.
    pub set: u32,
    /// Expected count, or zero when unset.
    pub expected: u64,
    /// Found count, or zero when unset.
    pub found: u64,
    /// Error index, or zero when unset.
    pub index: u64,
    /// Expected value, or zero when unset.
    pub expected_value: f64,
    /// Found value, or zero when unset.
    pub found_value: f64,
    /// Core field name as NUL-terminated UTF-8, with zero-filled trailing bytes.
    pub field: [c_char; 32],
    /// Error reason as NUL-terminated UTF-8, with zero-filled trailing bytes.
    pub reason: [c_char; 128],
}
const EMPTY_DETAIL: RmExpmathErrorDetail = RmExpmathErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// Small error carrier; expanded only when writing the caller's detail.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Preserve the result code and the core error's field and reason.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
fn copy_text(output: &mut [c_char], text: &str) {
    output.fill(0);
    let mut len = text.len().min(output.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len = len.saturating_sub(1);
    }
    for (slot, byte) in output.iter_mut().zip(text.bytes().take(len)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
impl Fault {
    /// Expand this fault into a zero-filled C detail with bounded UTF-8 texts.
    #[must_use]
    pub fn detail(&self) -> RmExpmathErrorDetail {
        let mut detail = EMPTY_DETAIL;
        detail.code = self.code;
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}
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
/// Constant code for `GOLDEN_RATIO`.
pub const RM_EXPMATH_CONSTANT_GOLDEN_RATIO: i32 = 6;
/// Constant code for `EULER_GAMMA`.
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
    let index = usize::try_from(code).map_err(|_| invalid)?;
    Constant::ALL.get(index).copied().ok_or(invalid)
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
fn run(params: &[&str], body: impl FnOnce() -> Result<(), Fail>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(body)) else {
        return Err(Fault {
            code: RM_EXPMATH_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = body();
    match result {
        Ok(()) => Ok(()),
        Err(Fail::Null(name)) => Err(Fault {
            code: code(RM_EXPMATH_NULL_POINTER, name, params),
            field: name,
            reason: "the pointer is null",
        }),
        Err(Fail::Core(e)) => Err(fault_of(&e, params)),
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmExpmathErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| EMPTY_DETAIL);
    if !detail.is_null() {
        // SAFETY: the C caller guarantees aligned, disjoint storage for one detail struct.
        unsafe { detail.write(value) };
    }
    value.code
}
unsafe fn read<'a, T>(name: &'static str, ptr: *const T, len: usize) -> Result<&'a [T], Fail> {
    not_null(name, ptr)?;
    // SAFETY: the caller guarantees a live, aligned readable buffer for this lifetime and len.
    Ok(unsafe { core::slice::from_raw_parts(ptr, len) })
}
unsafe fn write<'a, T>(name: &'static str, ptr: *mut T, len: usize) -> Result<&'a mut [T], Fail> {
    not_null(name, ptr)?;
    // SAFETY: the caller guarantees an exclusive, live, aligned buffer for this lifetime and len.
    Ok(unsafe { core::slice::from_raw_parts_mut(ptr, len) })
}
macro_rules! ty {
    (num_in, $t:ty) => { *const $t };
    (i64, $t:ty) => { i64 }; (u32, $t:ty) => { u32 }; (u32_out, $t:ty) => { *mut u32 };
    (u64, $t:ty) => { u64 }; (u64_out, $t:ty) => { *mut u64 };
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
        /// Null data pointers are rejected, including for zero lengths. No concurrent access to outputs.
        /// Output buffers may contain a prefix after a core error; scalar outputs stay unchanged.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. Use one struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($param: ty!($ty, $t)),*, detail: *mut RmExpmathErrorDetail) -> i32 {
            finish(run(&[$(stringify!($param)),*], || {
                // SAFETY: the exported caller contract is passed through to the boundary body.
                unsafe { $body($($param),*) }
            }), detail)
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
    unsafe { out.write(value) };
    Ok(())
}
unsafe fn constant_dd(c: i32, out_hi: *mut f64, out_lo: *mut f64) -> Result<(), Fail> {
    not_null("out_hi", out_hi)?;
    not_null("out_lo", out_lo)?;
    let (hi, lo) = constants::constant_dd(constant_of(c)?);
    // SAFETY: out_hi was checked non-null and the caller guarantees writable storage.
    unsafe { out_hi.write(hi) };
    // SAFETY: out_lo was checked non-null and the caller guarantees disjoint writable storage.
    unsafe { out_lo.write(lo) };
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
    unsafe { out_n.write(n) };
    // SAFETY: out_complete was checked and caller supplies disjoint writable storage.
    unsafe { out_complete.write(i32::from(complete)) };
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
    unsafe { out.write(value) };
    Ok(())
}
export! { "Return a mathematical constant.", rm_expmath_constant, rm_expmath_constant_f32, constant, c: i32, out: num_out }
export_single! { "Return a double-double constant.", rm_expmath_constant_dd, constant_dd, c: i32, out_hi: num_out, out_lo: num_out }
export! { "Expand a float into continued fraction terms.", rm_expmath_cf_terms, rm_expmath_cf_terms_f32, cf_terms, x: num, terms: i64_out, terms_len: size, out_n: size_out, out_complete: i32_out }
export_single! { "Compute integer convergents.", rm_expmath_convergents, convergents, terms: i64_in, terms_len: size, p: i64_out, p_len: size, q: i64_out, q_len: size }
export! { "Evaluate continued fraction terms.", rm_expmath_cf_value, rm_expmath_cf_value_f32, cf_value, terms: i64_in, terms_len: size, out: num_out }
unsafe fn best_rational<T: Float>(
    x: T,
    max_den: u32,
    out_p: *mut i64,
    out_q: *mut u32,
) -> Result<(), Fail> {
    not_null("out_p", out_p)?;
    not_null("out_q", out_q)?;
    let (p, q) = ricemath_expmath::rational::best_rational(x, max_den)?;
    // SAFETY: out_p was checked; caller guarantees disjoint writable storage.
    unsafe { out_p.write(p) };
    // SAFETY: out_q was checked; caller guarantees disjoint writable storage.
    unsafe { out_q.write(q) };
    Ok(())
}
export! { "Return the nearest fraction with bounded denominator.", rm_expmath_best_rational, rm_expmath_best_rational_f32, best_rational, x: num, max_den: u32, out_p: i64_out, out_q: u32_out }
unsafe fn rational_within<T: Float>(
    x: T,
    tol: T,
    out_p: *mut i64,
    out_q: *mut u32,
) -> Result<(), Fail> {
    not_null("out_p", out_p)?;
    not_null("out_q", out_q)?;
    let (p, q) = ricemath_expmath::rational::rational_within(x, tol)?;
    // SAFETY: out_p was checked; caller guarantees disjoint writable storage.
    unsafe { out_p.write(p) };
    // SAFETY: out_q was checked; caller guarantees disjoint writable storage.
    unsafe { out_q.write(q) };
    Ok(())
}
export! { "Return the fraction of smallest denominator within tolerance.", rm_expmath_rational_within, rm_expmath_rational_within_f32, rational_within, x: num, tol: num, out_p: i64_out, out_q: u32_out }
unsafe fn sqrt_cf(
    n: u64,
    terms: *mut u64,
    terms_len: usize,
    out_a0: *mut u64,
    out_period: *mut usize,
) -> Result<(), Fail> {
    not_null("terms", terms)?;
    not_null("out_a0", out_a0)?;
    not_null("out_period", out_period)?;
    // SAFETY: caller guarantees live, aligned, disjoint storage of terms_len entries.
    let terms = unsafe { write("terms", terms, terms_len)? };
    let (a0, period) = ricemath_expmath::quadratic::sqrt_cf(n, terms);
    // SAFETY: out_a0 was checked; caller guarantees disjoint writable storage.
    unsafe { out_a0.write(a0) };
    // SAFETY: out_period was checked; caller guarantees disjoint writable storage.
    unsafe { out_period.write(period) };
    Ok(())
}
export_single! { "Return the integer part and period of sqrt(n), writing at most one period.", rm_expmath_sqrt_cf, sqrt_cf, n: u64, terms: u64_out, terms_len: size, out_a0: u64_out, out_period: size_out }
unsafe fn pell(n: u64, out_x: *mut u64, out_y: *mut u64) -> Result<(), Fail> {
    not_null("out_x", out_x)?;
    not_null("out_y", out_y)?;
    let (x, y) = ricemath_expmath::quadratic::pell(n)?;
    // SAFETY: out_x was checked; caller guarantees disjoint writable storage.
    unsafe { out_x.write(x) };
    // SAFETY: out_y was checked; caller guarantees disjoint writable storage.
    unsafe { out_y.write(y) };
    Ok(())
}
export_single! { "Return the fundamental positive integer Pell solution.", rm_expmath_pell, pell, n: u64, out_x: u64_out, out_y: u64_out }
unsafe fn pade<T: Float>(
    c: *const T,
    c_len: usize,
    num: *mut T,
    num_len: usize,
    den: *mut T,
    den_len: usize,
    work: *mut T,
    work_len: usize,
) -> Result<(), Fail> {
    not_null("c", c)?;
    not_null("num", num)?;
    not_null("den", den)?;
    not_null("work", work)?;
    // SAFETY: caller guarantees live, aligned, disjoint storage of c_len entries.
    let c = unsafe { read("c", c, c_len)? };
    // SAFETY: caller guarantees live, aligned, disjoint storage of num_len entries.
    let num = unsafe { write("num", num, num_len)? };
    // SAFETY: caller guarantees live, aligned, disjoint storage of den_len entries.
    let den = unsafe { write("den", den, den_len)? };
    // SAFETY: caller guarantees live, aligned, disjoint storage of work_len entries.
    let work = unsafe { write("work", work, work_len)? };
    let () = ricemath_expmath::pade::pade(c, num, den, work)?;
    Ok(())
}
export! { "Build a Pade approximant with denominator constant coefficient one.", rm_expmath_pade, rm_expmath_pade_f32, pade, c: num_in, c_len: size, num: num_out, num_len: size, den: num_out, den_len: size, work: num_out, work_len: size }
unsafe fn pade_eval<T: Float>(
    num: *const T,
    num_len: usize,
    den: *const T,
    den_len: usize,
    x: T,
    out: *mut T,
) -> Result<(), Fail> {
    not_null("num", num)?;
    not_null("den", den)?;
    not_null("out", out)?;
    // SAFETY: caller guarantees live, aligned, disjoint storage of num_len entries.
    let num = unsafe { read("num", num, num_len)? };
    // SAFETY: caller guarantees live, aligned, disjoint storage of den_len entries.
    let den = unsafe { read("den", den, den_len)? };
    let value = ricemath_expmath::pade::pade_eval(num, den, x)?;
    // SAFETY: out was checked; caller guarantees disjoint writable storage.
    unsafe { out.write(value) };
    Ok(())
}
export! { "Evaluate the rational function given by numerator and denominator coefficients.", rm_expmath_pade_eval, rm_expmath_pade_eval_f32, pade_eval, num: num_in, num_len: size, den: num_in, den_len: size, x: num, out: num_out }
unsafe fn pslq<T: Float>(
    x: *const T,
    x_len: usize,
    max_coeff: i64,
    max_iter: u32,
    rel: *mut i64,
    rel_len: usize,
    out: *mut u32,
) -> Result<(), Fail> {
    not_null("x", x)?;
    not_null("rel", rel)?;
    not_null("out", out)?;
    // SAFETY: caller guarantees live, aligned, disjoint storage of x_len entries.
    let x = unsafe { read("x", x, x_len)? };
    // SAFETY: caller guarantees live, aligned, disjoint storage of rel_len entries.
    let rel = unsafe { write("rel", rel, rel_len)? };
    let value = ricemath_expmath::pslq::pslq(x, max_coeff, max_iter, rel)?;
    // SAFETY: out was checked; caller guarantees disjoint writable storage.
    unsafe { out.write(value) };
    Ok(())
}
export! { "Find an integer relation, returning the iteration count.", rm_expmath_pslq, rm_expmath_pslq_f32, pslq, x: num_in, x_len: size, max_coeff: i64, max_iter: u32, rel: i64_out, rel_len: size, out: u32_out }
unsafe fn lll_reduce(
    basis: *mut i64,
    basis_len: usize,
    dim: usize,
    out: *mut u32,
) -> Result<(), Fail> {
    not_null("basis", basis)?;
    not_null("out", out)?;
    // SAFETY: caller guarantees live, aligned, disjoint storage of basis_len entries.
    let basis = unsafe { write("basis", basis, basis_len)? };
    let value = ricemath_expmath::lll::lll_reduce(basis, dim)?;
    // SAFETY: out was checked; caller guarantees disjoint writable storage.
    unsafe { out.write(value) };
    Ok(())
}
export_single! { "Read and reduce an integer basis in place, returning the swap count.", rm_expmath_lll_reduce, lll_reduce, basis: i64_out, basis_len: size, dim: size, out: u32_out }
unsafe fn find_poly<T: Float>(
    x: T,
    max_coeff: i64,
    max_iter: u32,
    coeffs: *mut i64,
    coeffs_len: usize,
) -> Result<(), Fail> {
    not_null("coeffs", coeffs)?;
    // SAFETY: caller guarantees live, aligned, disjoint storage of coeffs_len entries.
    let coeffs = unsafe { write("coeffs", coeffs, coeffs_len)? };
    let () = ricemath_expmath::identify::find_poly(x, max_coeff, max_iter, coeffs)?;
    Ok(())
}
export! { "Find an integer polynomial with the given root.", rm_expmath_find_poly, rm_expmath_find_poly_f32, find_poly, x: num, max_coeff: i64, max_iter: u32, coeffs: i64_out, coeffs_len: size }
unsafe fn identify_linear<T: Float>(
    x: T,
    basis: *const T,
    basis_len: usize,
    max_coeff: i64,
    max_iter: u32,
    coeffs: *mut i64,
    coeffs_len: usize,
) -> Result<(), Fail> {
    not_null("basis", basis)?;
    not_null("coeffs", coeffs)?;
    // SAFETY: caller guarantees live, aligned, disjoint storage of basis_len entries.
    let basis = unsafe { read("basis", basis, basis_len)? };
    // SAFETY: caller guarantees live, aligned, disjoint storage of coeffs_len entries.
    let coeffs = unsafe { write("coeffs", coeffs, coeffs_len)? };
    let () = ricemath_expmath::identify::identify_linear(x, basis, max_coeff, max_iter, coeffs)?;
    Ok(())
}
export! { "Find an integer relation between x and the caller basis.", rm_expmath_identify_linear, rm_expmath_identify_linear_f32, identify_linear, x: num, basis: num_in, basis_len: size, max_coeff: i64, max_iter: u32, coeffs: i64_out, coeffs_len: size }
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
        let mut output: &mut [u8] = &mut result;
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
unsafe fn series_reciprocal<T: Float>(
    f: *const T,
    f_len: usize,
    out: *mut T,
    out_len: usize,
) -> Result<(), Fail> {
    not_null("f", f)?;
    not_null("out", out)?;
    // SAFETY: caller guarantees readable f_len entries disjoint from out.
    let f = unsafe { read("f", f, f_len)? };
    // SAFETY: caller guarantees exclusive writable out_len entries disjoint from f.
    let out = unsafe { write("out", out, out_len)? };
    Ok(ricemath_expmath::pade::series_reciprocal(f, out)?)
}
export! { "Compute truncated reciprocal series coefficients.", rm_expmath_series_reciprocal, rm_expmath_series_reciprocal_f32, series_reciprocal, f: num_in, f_len: size, out: num_out, out_len: size }
unsafe fn series_exp<T: Float>(
    f: *const T,
    f_len: usize,
    out: *mut T,
    out_len: usize,
) -> Result<(), Fail> {
    not_null("f", f)?;
    not_null("out", out)?;
    // SAFETY: caller guarantees readable f_len entries disjoint from out.
    let f = unsafe { read("f", f, f_len)? };
    // SAFETY: caller guarantees exclusive writable out_len entries disjoint from f.
    let out = unsafe { write("out", out, out_len)? };
    Ok(ricemath_expmath::pade::series_exp(f, out)?)
}
export! { "Compute truncated exp series coefficients.", rm_expmath_series_exp, rm_expmath_series_exp_f32, series_exp, f: num_in, f_len: size, out: num_out, out_len: size }
unsafe fn series_log<T: Float>(
    f: *const T,
    f_len: usize,
    out: *mut T,
    out_len: usize,
) -> Result<(), Fail> {
    not_null("f", f)?;
    not_null("out", out)?;
    // SAFETY: caller guarantees readable f_len entries disjoint from out.
    let f = unsafe { read("f", f, f_len)? };
    // SAFETY: caller guarantees exclusive writable out_len entries disjoint from f.
    let out = unsafe { write("out", out, out_len)? };
    Ok(ricemath_expmath::pade::series_log(f, out)?)
}
export! { "Compute truncated log series coefficients.", rm_expmath_series_log, rm_expmath_series_log_f32, series_log, f: num_in, f_len: size, out: num_out, out_len: size }

unsafe fn hermite_normal_form(
    a: *mut i64,
    a_len: usize,
    cols: usize,
    out: *mut usize,
) -> Result<(), Fail> {
    not_null("a", a)?;
    not_null("out", out)?;
    // SAFETY: caller supplies aligned, disjoint storage of a_len entries.
    let a = unsafe { write("a", a, a_len)? };
    let value = ricemath_expmath::lll::hermite_normal_form(a, cols)?;
    // SAFETY: out was checked; caller supplies disjoint writable storage.
    unsafe { out.write(value) };
    Ok(())
}
export! { "Call integer matrix `hermite_normal_form`.", rm_expmath_hermite_normal_form, rm_expmath_hermite_normal_form_f32, hermite_normal_form, a: i64_out, a_len: size, cols: size, out: size_out }
unsafe fn smith_normal_form(
    a: *mut i64,
    a_len: usize,
    cols: usize,
    diag: *mut i64,
    diag_len: usize,
    out: *mut usize,
) -> Result<(), Fail> {
    not_null("a", a)?;
    not_null("diag", diag)?;
    not_null("out", out)?;
    // SAFETY: caller supplies aligned, disjoint storage of a_len entries.
    let a = unsafe { write("a", a, a_len)? };
    // SAFETY: caller supplies aligned, disjoint storage of diag_len entries.
    let diag = unsafe { write("diag", diag, diag_len)? };
    let value = ricemath_expmath::lll::smith_normal_form(a, cols, diag)?;
    // SAFETY: out was checked; caller supplies disjoint writable storage.
    unsafe { out.write(value) };
    Ok(())
}
export! { "Call integer matrix `smith_normal_form`.", rm_expmath_smith_normal_form, rm_expmath_smith_normal_form_f32, smith_normal_form, a: i64_out, a_len: size, cols: size, diag: i64_out, diag_len: size, out: size_out }
unsafe fn integer_kernel(
    a: *const i64,
    a_len: usize,
    cols: usize,
    kernel: *mut i64,
    kernel_len: usize,
    out: *mut usize,
) -> Result<(), Fail> {
    not_null("a", a)?;
    not_null("kernel", kernel)?;
    not_null("out", out)?;
    // SAFETY: caller supplies aligned, disjoint storage of a_len entries.
    let a = unsafe { read("a", a, a_len)? };
    // SAFETY: caller supplies aligned, disjoint storage of kernel_len entries.
    let kernel = unsafe { write("kernel", kernel, kernel_len)? };
    let value = ricemath_expmath::lll::integer_kernel(a, cols, kernel)?;
    // SAFETY: out was checked; caller supplies disjoint writable storage.
    unsafe { out.write(value) };
    Ok(())
}
export! { "Call integer matrix `integer_kernel`.", rm_expmath_integer_kernel, rm_expmath_integer_kernel_f32, integer_kernel, a: i64_in, a_len: size, cols: size, kernel: i64_out, kernel_len: size, out: size_out }
unsafe fn solve_integer(
    a: *const i64,
    a_len: usize,
    cols: usize,
    b: *const i64,
    b_len: usize,
    x: *mut i64,
    x_len: usize,
) -> Result<(), Fail> {
    not_null("a", a)?;
    not_null("b", b)?;
    not_null("x", x)?;
    // SAFETY: caller supplies aligned, disjoint storage of a_len entries.
    let a = unsafe { read("a", a, a_len)? };
    // SAFETY: caller supplies aligned, disjoint storage of b_len entries.
    let b = unsafe { read("b", b, b_len)? };
    // SAFETY: caller supplies aligned, disjoint storage of x_len entries.
    let x = unsafe { write("x", x, x_len)? };
    let () = ricemath_expmath::lll::solve_integer(a, cols, b, x)?;
    Ok(())
}
export! { "Call integer matrix `solve_integer`.", rm_expmath_solve_integer, rm_expmath_solve_integer_f32, solve_integer, a: i64_in, a_len: size, cols: size, b: i64_in, b_len: size, x: i64_out, x_len: size }
unsafe fn pell_negative(n: u64, out_x: *mut u64, out_y: *mut u64) -> Result<(), Fail> {
    not_null("out_x", out_x)?;
    not_null("out_y", out_y)?;
    let (a, b) = ricemath_expmath::quadratic::pell_negative(n)?;
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_x.write(a) };
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_y.write(b) };
    Ok(())
}
export! { "Call `pell_negative` with integer arguments at either precision.", rm_expmath_pell_negative, rm_expmath_pell_negative_f32, pell_negative, n: u64, out_x: u64_out, out_y: u64_out }
unsafe fn pell_nth(n: u64, k: u32, out_x: *mut u64, out_y: *mut u64) -> Result<(), Fail> {
    not_null("out_x", out_x)?;
    not_null("out_y", out_y)?;
    let (a, b) = ricemath_expmath::quadratic::pell_nth(n, k)?;
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_x.write(a) };
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_y.write(b) };
    Ok(())
}
export! { "Call `pell_nth` with integer arguments at either precision.", rm_expmath_pell_nth, rm_expmath_pell_nth_f32, pell_nth, n: u64, k: u32, out_x: u64_out, out_y: u64_out }
unsafe fn pell_general_next(
    n: u64,
    x: u64,
    y: u64,
    out_x: *mut u64,
    out_y: *mut u64,
) -> Result<(), Fail> {
    not_null("out_x", out_x)?;
    not_null("out_y", out_y)?;
    let (a, b) = ricemath_expmath::quadratic::pell_general_next(n, x, y)?;
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_x.write(a) };
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_y.write(b) };
    Ok(())
}
export! { "Call `pell_general_next` with integer arguments at either precision.", rm_expmath_pell_general_next, rm_expmath_pell_general_next_f32, pell_general_next, n: u64, x: u64, y: u64, out_x: u64_out, out_y: u64_out }
unsafe fn simplest_between(
    p1: i64,
    q1: u32,
    p2: i64,
    q2: u32,
    out_p: *mut i64,
    out_q: *mut u32,
) -> Result<(), Fail> {
    not_null("out_p", out_p)?;
    not_null("out_q", out_q)?;
    let (a, b) = ricemath_expmath::rational::simplest_between(p1, q1, p2, q2)?;
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_p.write(a) };
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_q.write(b) };
    Ok(())
}
export! { "Call `simplest_between` with integer arguments at either precision.", rm_expmath_simplest_between, rm_expmath_simplest_between_f32, simplest_between, p1: i64, q1: u32, p2: i64, q2: u32, out_p: i64_out, out_q: u32_out }
unsafe fn farey_neighbors(
    p: i64,
    q: u32,
    n: u32,
    left_num: *mut i64,
    left_den: *mut u32,
    right_num: *mut i64,
    right_den: *mut u32,
) -> Result<(), Fail> {
    not_null("left_num", left_num)?;
    not_null("left_den", left_den)?;
    not_null("right_num", right_num)?;
    not_null("right_den", right_den)?;
    let ((a, b), (c, d)) = ricemath_expmath::rational::farey_neighbors(p, q, n)?;
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { left_num.write(a) };
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { left_den.write(b) };
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { right_num.write(c) };
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { right_den.write(d) };
    Ok(())
}
export! { "Call `farey_neighbors` with integer arguments at either precision.", rm_expmath_farey_neighbors, rm_expmath_farey_neighbors_f32, farey_neighbors, p: i64, q: u32, n: u32, left_num: i64_out, left_den: u32_out, right_num: i64_out, right_den: u32_out }
unsafe fn quadratic_cf(
    p: i64,
    q: i64,
    d: u64,
    terms: *mut i64,
    terms_len: usize,
    out_k: *mut usize,
    out_period: *mut usize,
) -> Result<(), Fail> {
    not_null("terms", terms)?;
    not_null("out_k", out_k)?;
    not_null("out_period", out_period)?;
    // SAFETY: caller supplies exclusive storage of terms_len entries.
    let terms = unsafe { write("terms", terms, terms_len)? };
    let (k, period) = ricemath_expmath::quadratic::quadratic_cf(p, q, d, terms)?;
    // SAFETY: pointers checked; caller supplies disjoint writable storage.
    unsafe { out_k.write(k) };
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_period.write(period) };
    Ok(())
}
export! { "Expand a quadratic irrational, returning prefix and period lengths.", rm_expmath_quadratic_cf, rm_expmath_quadratic_cf_f32, quadratic_cf, p: i64, q: i64, d: u64, terms: i64_out, terms_len: size, out_k: size_out, out_period: size_out }
unsafe fn pell_general(
    n: u64,
    c: i64,
    out: *mut u64,
    out_len: usize,
    out_count: *mut usize,
) -> Result<(), Fail> {
    not_null("out", out)?;
    not_null("out_count", out_count)?;
    let len = out_len.checked_mul(2).ok_or(Error::InvalidInput {
        name: "out",
        reason: "pair buffer length overflows usize",
    })?;
    // SAFETY: caller supplies two u64 entries per pair, disjoint from out_count.
    let out = unsafe { write("out", out, len)? };
    // Positive continued-fraction convergents grow at least as Fibonacci numbers:
    // fewer than 128 can precede a fundamental solution fitting u64.
    let mut pairs = [(0_u64, 0_u64); 128];
    let count = ricemath_expmath::quadratic::pell_general(n, c, &mut pairs)?;
    for (slot, (x, y)) in out.chunks_exact_mut(2).zip(pairs).take(count) {
        slot.copy_from_slice(&[x, y]);
    }
    // SAFETY: pointer checked; caller supplies disjoint writable storage.
    unsafe { out_count.write(count) };
    Ok(())
}
export! { "Write interleaved x,y pairs; `out_len` counts pairs; return the full count.", rm_expmath_pell_general, rm_expmath_pell_general_f32, pell_general, n: u64, c: i64, out: u64_out, out_len: size, out_count: size_out }
#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    use core::ptr::{null, null_mut};
    macro_rules! check {
        ($actual:expr, $expected:expr $(,)?) => {
            assert_eq!($actual, $expected);
        };
    }
    macro_rules! call {
        ($f:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: test buffers are live, aligned and disjoint; nulls exercise rejection.
            unsafe { $f($($arg),*, null_mut()) }
        }};
    }
    macro_rules! floats {
        ($test:ident, $t:ty, $constant:ident, $terms:ident, $value:ident) => {
            #[test]
            fn $test() {
                let mut out: $t = 19.0;
                for (c, expected) in (0..12).zip(Constant::ALL) {
                    check! { call!($constant(c, &raw mut out)), 0 };
                    check! { out.to_bits(), constants::constant::<$t>(expected).to_bits() };
                }
                for c in [-1, 12] {
                    out = 19.0;
                    check! { call!($constant(c, &raw mut out)), 257 };
                    check! { out.to_bits(), <$t>::from(19_u16).to_bits() };
                    check! { call!($constant(c, null_mut())), 515 };
                }
                check! { call!($constant(0, null_mut())), 515 };
                let mut buf = [91; 8];
                let mut expected = buf;
                let (mut n, mut complete) = (99, 99);
                let result = contfrac::cf_terms(<$t>::PI, &mut expected).map(|(n, b)| (n, i32::from(b)));
                check! { call!($terms(<$t>::PI, buf.as_mut_ptr(), 8, &raw mut n, &raw mut complete)), 0 };
                check! { result, Ok((n, complete)) };
                check! { buf, expected };
                check! { call!($terms(-2.75, buf.as_mut_ptr(), 8, &raw mut n, &raw mut complete)), 0 };
                check! { (n, complete), (2, 1) };
                check! { buf.get(..2), Some([-3, 4].as_slice()) };
                for (x, len, code) in [(<$t>::NAN, 8, 257), (1.0, 0, 513), (1e-30, 8, 2)] {
                    (n, complete) = (99, 99);
                    check! { call!($terms(x, buf.as_mut_ptr(), len, &raw mut n, &raw mut complete)), code };
                    check! { (n, complete), (99, 99) };
                }
                check! { call!($terms(1.0, null_mut(), 0, &raw mut n, &raw mut complete)), 515 };
                check! { call!($terms(1.0, buf.as_mut_ptr(), 8, null_mut(), &raw mut complete)), 1027 };
                check! { call!($terms(1.0, buf.as_mut_ptr(), 8, &raw mut n, null_mut())), 1283 };
                check! { call!($terms(1.0, null_mut(), 8, null_mut(), &raw mut complete)), 515 };
                check! { (n, complete), (99, 99) };
                let terms = [-3, 4];
                check! { call!($value(terms.as_ptr(), 2, &raw mut out)), 0 };
                check! { out.to_bits(), <$t>::from_f64(-2.75).to_bits() };
                check! { Ok(out.to_bits()), contfrac::cf_value::<$t>(&terms).map(<$t>::to_bits) };
                for (ptr, len, code) in
                    [(terms.as_ptr(), 0, 257), (null(), 0, 259), (null(), 2, 259)]
                {
                    out = 19.0;
                    check! { call!($value(ptr, len, &raw mut out)), code };
                    check! { out.to_bits(), <$t>::from(19_u16).to_bits() };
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
            check! { call!(rm_expmath_constant_dd(c, &raw mut hi, &raw mut lo)), 0 };
            let (a, b) = constants::constant_dd(expected);
            check! { (hi.to_bits(), lo.to_bits()), (a.to_bits(), b.to_bits()) };
        }
        (hi, lo) = (19.0, 19.0);
        check! { call!(rm_expmath_constant_dd(0, null_mut(), &raw mut lo)), 515 };
        check! { call!(rm_expmath_constant_dd(0, &raw mut hi, null_mut())), 771 };
        check! { (hi.to_bits(), lo.to_bits()), (19.0_f64.to_bits(), 19.0_f64.to_bits()) };
        let terms = [3, 7, 15, 1];
        let (mut p, mut q) = ([0; 4], [0; 4]);
        check! { call!(rm_expmath_convergents(terms.as_ptr(), 4, p.as_mut_ptr(), 4, q.as_mut_ptr(), 4)), 0 };
        check! { (p, q), ([3, 22, 333, 355], [1, 7, 106, 113]) };
        for (pl, ql, code) in [(3, 4, 769), (4, 3, 1281)] {
            check! { call!(rm_expmath_convergents(terms.as_ptr(), 4, p.as_mut_ptr(), pl, q.as_mut_ptr(), ql)), code };
            check! { (p, q), ([3, 22, 333, 355], [1, 7, 106, 113]) };
        }
    }
    #[test]
    fn codes_and_text() {
        check! { error_code( &Error::InvalidInput { name: "none", reason: "r" }, &["x"] ), 1 };
        check! { error_code(&Error::NoValue { reason: "r" }, &["x"]), 2 };
        check! { rm_expmath_error_kind(1281), 1 };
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
            check! { unsafe { CStr::from_ptr(rm_expmath_error_kind_name(code)) }, name };
        }
        // SAFETY: the version is a static NUL-terminated array.
        check! { unsafe { CStr::from_ptr(rm_expmath_version()) }.to_bytes(), ricemath_expmath::VERSION.as_bytes() };
    }
    #[cfg(feature = "std")]
    #[test]
    fn catches_panic() {
        let mut d = marked_detail();
        check! { finish( run(&[], || { assert!(core::hint::black_box(false)); Ok(()) }), &raw mut d ), 4 };
        assert_detail(&d, 4, "", "the library had an internal error");
    }
    fn marked_detail() -> RmExpmathErrorDetail {
        RmExpmathErrorDetail {
            code: 99,
            set: 99,
            expected: 99,
            found: 99,
            index: 99,
            expected_value: 99.0,
            found_value: 99.0,
            field: [99; 32],
            reason: [99; 128],
        }
    }
    fn assert_text<const N: usize>(text: &[c_char; N], expected: &str) {
        let bytes = text.map(|c| c.to_ne_bytes()[0]);
        let end = bytes.iter().position(|b| *b == 0).unwrap_or(N);
        let (prefix, tail) = bytes.split_at(end);
        check! { core::str::from_utf8(prefix), Ok(expected) };
        assert!(!tail.is_empty() && tail.iter().all(|b| *b == 0));
    }
    fn assert_detail(d: &RmExpmathErrorDetail, code: i32, field: &str, reason: &str) {
        check! { (d.code, d.set, d.expected, d.found, d.index), (code, 0, 0, 0, 0) };
        check! { (d.expected_value.to_bits(), d.found_value.to_bits()), (0, 0) };
        assert_text(&d.field, field);
        assert_text(&d.reason, reason);
    }
    macro_rules! detailed {
        ($d:ident, $f:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: test arguments and detail are aligned, live, disjoint buffers or null.
            unsafe { $f($($arg),*, &raw mut $d) }
        }};
    }
    macro_rules! chain_tests {
        ($module:ident, $t:ty, $best:ident, $within:ident, $pade:ident, $eval:ident, $pslq:ident, $poly:ident, $linear:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn rationals() {
                    for (x, bound, code) in [(<$t>::PI, 113, 0), (1.0, 0, 513), (<$t>::from_f64(1_073_741_824.0), 10, 2)] {
                        let (mut p, mut q) = (91, 91);
                        let expected = ricemath_expmath::rational::best_rational(x, bound);
                        check! { call!($best(x, bound, &raw mut p, &raw mut q)), code };
                        check! { (p, q), expected.unwrap_or((91, 91)) };
                    }
                    for (tol, code) in [(0.125, 0), (0.0, 513)] {
                        let (mut p, mut q) = (91, 91);
                        let expected = ricemath_expmath::rational::rational_within(<$t>::from_f64(0.375), tol);
                        check! { call!($within(0.375, tol, &raw mut p, &raw mut q)), code };
                        check! { (p, q), expected.unwrap_or((91, 91)) };
                    }
                }
                #[test]
                fn approximants() {
                    for (c, nl, wl, code) in [([1.0, 1.0], 1, 2, 0), ([1.0, 1.0], 1, 1, 1793), ([1.0, <$t>::NAN], 1, 2, 257), ([1.0, 1.0], 0, 2, 769)] {
                        let (mut n, mut d, mut w) = ([<$t>::from(91_u16); 1], [91.0; 2], [91.0; 2]);
                        let (mut en, mut ed, mut ew) = (n, d, w);
                        let expected = ricemath_expmath::pade::pade(&c, &mut en[..nl], &mut ed, &mut ew[..wl]);
                        check! { call!($pade(c.as_ptr(), 2, n.as_mut_ptr(), nl, d.as_mut_ptr(), 2, w.as_mut_ptr(), wl)), code };
                        check! { expected.map_or_else(|e| error_code(&e, &["c", "c_len", "num", "num_len", "den", "den_len", "work"]), |()| 0), code };
                        check! { (n.map(<$t>::to_bits), d.map(<$t>::to_bits), w.map(<$t>::to_bits)), (en.map(<$t>::to_bits), ed.map(<$t>::to_bits), ew.map(<$t>::to_bits)) };
                    }
                    for (num, den, x, code) in [(1.0, -1.0, 0.5, 0), (1.0, -1.0, 1.0, 2), (<$t>::INFINITY, -1.0, 0.5, 257), (1.0, <$t>::NAN, 0.5, 769), (1.0, -1.0, <$t>::NAN, 1281)] {
                        let (n, d) = ([num], [1.0, den]);
                        let mut out: $t = 91.0;
                        let expected = ricemath_expmath::pade::pade_eval(&n, &d, x);
                        check! { call!($eval(n.as_ptr(), 1, d.as_ptr(), 2, x, &raw mut out)), code };
                        check! { out.to_bits(), expected.unwrap_or(91.0).to_bits() };
                    }
                    let (mut n, mut d, mut w) = ([91.0; 1], [91.0; 2], [91.0; 2]);
                    let mut detail = marked_detail();
                    check! { detailed!(detail, $pade([1.0, 1.0].as_ptr(), 2, n.as_mut_ptr(), 1, d.as_mut_ptr(), 2, w.as_mut_ptr(), 1)), 1793 };
                    assert_detail(&detail, 1793, "work", "too short");
                    check! { detailed!(detail, $eval([1.0].as_ptr(), 1, [1.0, -1.0].as_ptr(), 2, 1.0, n.as_mut_ptr())), 2 };
                    assert_detail(&detail, 2, "", "zero or undefined denominator");
                }
                #[test]
                fn relations() {
                    for (xl, max, rl, code) in [(2, 100, 2, 0), (1, 100, 2, 257), (2, 0, 2, 769), (2, 100, 1, 1281)] {
                        let x: [$t; 2] = [3.0, 4.0];
                        let (mut rel, mut expected, mut out) = ([91; 2], [91; 2], 91);
                        let result = ricemath_expmath::pslq::pslq(&x[..xl], max, 200, &mut expected[..rl]);
                        assert_eq!(call!($pslq(x.as_ptr(), xl, max, 200, rel.as_mut_ptr(), rl, &raw mut out)), code, "pslq core: {result:?}");
                        check! { (rel, out), (expected, result.unwrap_or(91)) };
                    }
                    for (len, code) in [(2, 0), (1, 1025)] {
                        let (mut coeffs, mut expected) = ([91; 2], [91; 2]);
                        let result = ricemath_expmath::identify::find_poly(<$t>::from_f64(0.75), 100, 1000, &mut expected[..len]);
                        assert_eq!(call!($poly(0.75, 100, 1000, coeffs.as_mut_ptr(), len)), code, "find_poly core: {result:?}");
                        check! { result.is_ok(), code == 0 };
                        check! { coeffs, expected };
                    }
                    for (basis, len, code) in [(<$t>::PI, 2, 0), (<$t>::NAN, 2, 513), (<$t>::PI, 1, 1537)] {
                        let (mut coeffs, mut expected) = ([91; 2], [91; 2]);
                        let result = ricemath_expmath::identify::identify_linear(<$t>::PI, &[basis], 100, 1000, &mut expected[..len]);
                        let actual_code = result.as_ref().map_or_else(|e| error_code(e, &["x", "basis", "basis_len", "max_coeff", "max_iter", "coeffs"]), |()| 0);
                        check! { call!($linear(<$t>::PI, [basis].as_ptr(), 1, 100, 1000, coeffs.as_mut_ptr(), len)), actual_code };
                        if code != 0 { check! { actual_code, code }; }
                        if stringify!($t) == "f64" { check! { actual_code, code }; }
                        check! { coeffs, expected };
                    }
                }
            }
        };
    }
    chain_tests! { chain_f64, f64, rm_expmath_best_rational, rm_expmath_rational_within, rm_expmath_pade, rm_expmath_pade_eval, rm_expmath_pslq, rm_expmath_find_poly, rm_expmath_identify_linear }
    chain_tests! { chain_f32, f32, rm_expmath_best_rational_f32, rm_expmath_rational_within_f32, rm_expmath_pade_f32, rm_expmath_pade_eval_f32, rm_expmath_pslq_f32, rm_expmath_find_poly_f32, rm_expmath_identify_linear_f32 }
    #[test]
    fn chain_f64_examples() {
        let (mut p, mut q) = (91, 91);
        check! { call!(rm_expmath_best_rational(core::f64::consts::PI, 113, &raw mut p, &raw mut q)), 0 };
        check! { (p, q), (355, 113) };
        check! { call!(rm_expmath_rational_within(0.375, 0.125, &raw mut p, &raw mut q)), 0 };
        check! { (p, q), (1, 2) };
        let (mut n, mut d, mut w) = ([91.0_f64], [91.0_f64; 2], [91.0; 2]);
        check! { call!(rm_expmath_pade([1.0, 1.0].as_ptr(), 2, n.as_mut_ptr(), 1, d.as_mut_ptr(), 2, w.as_mut_ptr(), 2)), 0 };
        check! { (n.map(f64::to_bits), d.map(f64::to_bits)), ([1.0_f64.to_bits()], [1.0_f64.to_bits(), (-1.0_f64).to_bits()]) };
        let mut out = 91.0_f64;
        check! { call!(rm_expmath_pade_eval(n.as_ptr(), 1, d.as_ptr(), 2, 0.5, &raw mut out)), 0 };
        check! { out.to_bits(), 2.0_f64.to_bits() };
        let (mut rel, mut iterations) = ([91; 2], 91);
        check! { call!(rm_expmath_pslq([3.0, 4.0].as_ptr(), 2, 100, 200, rel.as_mut_ptr(), 2, &raw mut iterations)), 0 };
        check! { rel, [4, -3] };
        check! { call!(rm_expmath_find_poly(0.75, 100, 1000, rel.as_mut_ptr(), 2)), 0 };
        check! { rel, [-3, 4] };
        check! { call!(rm_expmath_identify_linear(core::f64::consts::PI, [core::f64::consts::PI].as_ptr(), 1, 100, 1000, rel.as_mut_ptr(), 2)), 0 };
        check! { rel, [1, -1] };
    }
    #[test]
    fn square_root_periods() {
        for (n, len) in [(3, 4), (4, 4), (3, 0)] {
            let (mut terms, mut expected, mut a0, mut period) = ([0; 4], [0; 4], 91, 91);
            let result = ricemath_expmath::quadratic::sqrt_cf(n, &mut expected[..len]);
            check! { call!(rm_expmath_sqrt_cf(n, terms.as_mut_ptr(), len, &raw mut a0, &raw mut period)), 0 };
            check! { ((a0, period), terms), (result, expected) };
            if n == 3 {
                check! { (a0, period), (1, 2) };
                if len == 4 {
                    check! { terms, [1, 2, 0, 0] };
                }
            } else {
                check! { ((a0, period), terms), ((2, 0), [0; 4]) };
            }
        }
        let (mut a0, mut period, mut detail) = (91, 91, marked_detail());
        check! { detailed!(detail, rm_expmath_sqrt_cf(3, null_mut(), 0, &raw mut a0, &raw mut period)), 515 };
        assert_detail(&detail, 515, "terms", "the pointer is null");
        check! { call!(rm_expmath_sqrt_cf(3, null_mut(), 0, &raw mut a0, &raw mut period)), 515 };
        check! { (a0, period), (91, 91) };
    }
    #[test]
    fn pell_and_lattice() {
        let mut detail = marked_detail();
        for (n, code) in [(3, 0), (4, 257), (661, 2)] {
            let (mut x, mut y) = (91, 91);
            check! { call!(rm_expmath_pell(n, &raw mut x, &raw mut y)), code };
            check! { (x, y), ricemath_expmath::quadratic::pell(n).unwrap_or((91, 91)) };
            if n == 3 {
                check! { (x, y), (2, 1) };
            }
        }
        let (mut x, mut y) = (91, 91);
        check! { detailed!(detail, rm_expmath_pell(4, &raw mut x, &raw mut y)), 257 };
        assert_detail(&detail, 257, "n", "must not be a perfect square");
        for (dim, code) in [(2, 0), (0, 769)] {
            let (mut basis, mut expected, mut out) = ([1, 0, 5, 1], [1, 0, 5, 1], 91);
            let result = ricemath_expmath::lll::lll_reduce(&mut expected, dim);
            check! { call!(rm_expmath_lll_reduce(basis.as_mut_ptr(), 4, dim, &raw mut out)), code };
            check! { (basis, out), (expected, result.unwrap_or(91)) };
            if dim == 2 {
                check! { (basis, out), ([1, 0, 0, 1], 0) };
            }
        }
    }
    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        check! { size_of::<RmExpmathErrorDetail>(), 208 };
        check! {
            [offset_of!(RmExpmathErrorDetail, code), offset_of!(RmExpmathErrorDetail, set),
             offset_of!(RmExpmathErrorDetail, expected), offset_of!(RmExpmathErrorDetail, found),
             offset_of!(RmExpmathErrorDetail, index), offset_of!(RmExpmathErrorDetail, expected_value),
             offset_of!(RmExpmathErrorDetail, found_value), offset_of!(RmExpmathErrorDetail, field),
             offset_of!(RmExpmathErrorDetail, reason)],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        };
        check! { [ RM_EXPMATH_DETAIL_EXPECTED, RM_EXPMATH_DETAIL_FOUND, RM_EXPMATH_DETAIL_INDEX, RM_EXPMATH_DETAIL_EXPECTED_VALUE, RM_EXPMATH_DETAIL_FOUND_VALUE ], [1, 2, 4, 8, 16] };
    }
    macro_rules! float_details {
        ($test:ident, $t:ty, $constant:ident, $terms:ident, $value:ident) => {
            #[test]
            fn $test() {
                let mut d = marked_detail();
                let mut out: $t = 19.0;
                check! { detailed!(d, $constant(12, &raw mut out)), 257 };
                assert_detail(
                    &d,
                    257,
                    "c",
                    "must be 0 to 11 (an RM_EXPMATH_CONSTANT_* code)",
                );
                check! { call!($constant(12, &raw mut out)), 257 };
                check! { out.to_bits(), <$t>::from(19_u16).to_bits() };
                for (x, code, field, reason) in [
                    (<$t>::NAN, 257, "x", "must be finite"),
                    (1e-30, 2, "", "x is outside the range 2^-62 <= |x| < 2^62"),
                ] {
                    let mut buf = [91; 4];
                    let (mut n, mut complete) = (99, 99);
                    d = marked_detail();
                    check! { detailed!( d, $terms(x, buf.as_mut_ptr(), 4, &raw mut n, &raw mut complete) ), code };
                    assert_detail(&d, code, field, reason);
                    check! { call!($terms( x, buf.as_mut_ptr(), 4, &raw mut n, &raw mut complete )), code };
                    check! { (n, complete, buf), (99, 99, [91; 4]) };
                }
                let mut buf = [91; 4];
                let mut complete = 99;
                d = marked_detail();
                check! { detailed!( d, $terms(1.0, buf.as_mut_ptr(), 4, null_mut(), &raw mut complete) ), 1027 };
                assert_detail(&d, 1027, "out_n", "the pointer is null");
                check! { call!($terms( 1.0, buf.as_mut_ptr(), 4, null_mut(), &raw mut complete )), 1027 };
                check! { (complete, buf), (99, [91; 4]) };
                check! { detailed!(d, $constant(0, &raw mut out)), 0 };
                assert_detail(&d, 0, "", "");
                d = marked_detail();
                check! { detailed!(d, $value(buf.as_ptr(), 1, &raw mut out)), 0 };
                assert_detail(&d, 0, "", "");
            }
        };
    }
    float_details!(
        f64_details,
        f64,
        rm_expmath_constant,
        rm_expmath_cf_terms,
        rm_expmath_cf_value
    );
    float_details!(
        f32_details,
        f32,
        rm_expmath_constant_f32,
        rm_expmath_cf_terms_f32,
        rm_expmath_cf_value_f32
    );
    #[test]
    fn integer_and_dd_details() {
        let mut d = marked_detail();
        let terms = [3, 7, 15, 1];
        let (mut p, mut q) = ([91; 4], [91; 3]);
        check! { detailed!( d, rm_expmath_convergents(terms.as_ptr(), 4, p.as_mut_ptr(), 4, q.as_mut_ptr(), 3) ), 1281 };
        assert_detail(&d, 1281, "q", "must have one entry for each term");
        check! { call!(rm_expmath_convergents( terms.as_ptr(), 4, p.as_mut_ptr(), 4, q.as_mut_ptr(), 3 )), 1281 };
        check! { (p, q), ([91; 4], [91; 3]) };
        let (mut hi, mut lo) = (19.0_f64, 19.0_f64);
        d = marked_detail();
        check! { detailed!(d, rm_expmath_constant_dd(12, &raw mut hi, &raw mut lo)), 257 };
        assert_detail(
            &d,
            257,
            "c",
            "must be 0 to 11 (an RM_EXPMATH_CONSTANT_* code)",
        );
        check! { call!(rm_expmath_constant_dd(12, &raw mut hi, &raw mut lo)), 257 };
        check! { (hi.to_bits(), lo.to_bits()), (19.0_f64.to_bits(), 19.0_f64.to_bits()) };
        check! { detailed!(d, rm_expmath_constant_dd(0, &raw mut hi, &raw mut lo)), 0 };
        assert_detail(&d, 0, "", "");
    }
    #[test]
    fn fault_text_and_numbers() {
        assert_detail(
            &fault_of(
                &Error::InvalidInput {
                    name: "tol",
                    reason: "r",
                },
                &["x", "tol"],
            )
            .detail(),
            513,
            "tol",
            "r",
        );
        assert_detail(
            &fault_of(&Error::NoValue { reason: "r" }, &[]).detail(),
            2,
            "",
            "r",
        );
        for text in [
            "a".repeat(31),
            "a".repeat(32),
            "a".repeat(40),
            "a".repeat(30) + "é",
        ] {
            let mut field = [99; 32];
            copy_text(&mut field, &text);
            let len = if text.ends_with('é') { 30 } else { 31 };
            assert_text(&field, &"a".repeat(len));
        }
        for len in [127, 128, 140] {
            let mut reason = [99; 128];
            copy_text(&mut reason, &"b".repeat(len));
            assert_text(&reason, &"b".repeat(127));
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn thread_details_are_independent() {
        std::thread::scope(|scope| {
            for (code, field) in [(257, "c"), (515, "out"), (771, "out_lo"), (1027, "out_n")] {
                scope.spawn(move || {
                    let mut d = marked_detail();
                    let mut out = 19.0;
                    let result = match code {
                        257 => detailed!(d, rm_expmath_constant(12, &raw mut out)),
                        515 => detailed!(d, rm_expmath_constant_f32(0, null_mut())),
                        771 => detailed!(d, rm_expmath_constant_dd(0, &raw mut out, null_mut())),
                        _ => {
                            let mut buf = [0; 4];
                            let mut complete = 99;
                            detailed!(
                                d,
                                rm_expmath_cf_terms_f32(
                                    1.0,
                                    buf.as_mut_ptr(),
                                    4,
                                    null_mut(),
                                    &raw mut complete
                                )
                            )
                        }
                    };
                    check! { result, code };
                    check! { d.code, code };
                    assert_text(&d.field, field);
                });
            }
        });
    }
}
