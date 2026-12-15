//! SIMD kernels, behind the feature `simd`. The scalar kernels are the reference: a batch result
//! has the bits of the scalar function for that element.
use crate::{Error, Float};
use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_arch = "x86_64")]
mod x86_64;
#[cfg(target_arch = "x86_64")]
use x86_64 as arch;
#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "aarch64")]
use aarch64 as arch;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (a test hook).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

#[cfg(target_arch = "x86_64")]
fn active() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && x86_64::detected()
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn active() -> bool {
    false
}

#[cfg(target_arch = "aarch64")]
fn active() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed)
}

/// The name of the kernel that the batch functions use now.
pub(crate) fn kernel_name() -> &'static str {
    if !active() {
        return "scalar";
    }
    if cfg!(target_arch = "aarch64") {
        "neon"
    } else {
        "avx2"
    }
}

/// Runs the vector kernel for `pade_eval_batch`. Returns `false` when it did nothing.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn evaluate<T: Float>(
    num: &[T],
    den: &[T],
    x: &[T],
    out: &mut [Result<T, Error>],
) -> bool {
    if !active() {
        return false;
    }
    match size_of::<T>() {
        8 => arch::lanes_f64::evaluate(num, den, x, out),
        4 => arch::lanes_f32::evaluate(num, den, x, out),
        _ => return false,
    }
    true
}

/// Runs the vector kernel for `series_reciprocal_batch`. Returns `false` when it did nothing.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn reciprocal<T: Float>(
    f: &[&[T]],
    out: &mut [&mut [T]],
    results: &mut [Result<(), Error>],
) -> bool {
    if !active() {
        return false;
    }
    match size_of::<T>() {
        8 => arch::lanes_f64::reciprocal(f, out, results),
        4 => arch::lanes_f32::reciprocal(f, out, results),
        _ => return false,
    }
    true
}

/// No vector kernel exists for this target.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub(crate) fn evaluate<T: Float>(
    _num: &[T],
    _den: &[T],
    _x: &[T],
    _out: &mut [Result<T, Error>],
) -> bool {
    false
}

/// No vector kernel exists for this target.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub(crate) fn reciprocal<T: Float>(
    _f: &[&[T]],
    _out: &mut [&mut [T]],
    _results: &mut [Result<(), Error>],
) -> bool {
    false
}
