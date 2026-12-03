//! Stateless C boundary for experimental mathematics; buffers belong to the caller.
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
    // SAFETY: caller supplies terms_len readable entries, disj
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 39723 bytes)
