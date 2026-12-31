//! Caller-owned scalar batches. Lengths are checked before writes; chunks have at most 64 lanes.
use crate::{Error, Float};

mod kernel;

/// An outer slice length mismatch. No output is changed on this error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchError {
    /// The output argument with the wrong length.
    pub name: &'static str,
    /// The number of input lanes.
    pub expected: usize,
    /// The supplied output length.
    pub actual: usize,
}

impl core::fmt::Display for BatchError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (name, expected, actual) = (self.name, self.expected, self.actual);
        write!(f, "{name}: expected {expected} lanes, got {actual}")
    }
}

impl core::error::Error for BatchError {}

fn length(name: &'static str, expected: usize, actual: usize) -> Result<(), BatchError> {
    (expected == actual).then_some(()).ok_or(BatchError {
        name,
        expected,
        actual,
    })
}

/// Reports the active batch implementation.
/// # Usage
/// Returns `"scalar"`, or with `simd`, `"avx2"` on supported x86-64 processors and `"neon"` on ARM64.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_expmath::batch_kernel()));
/// ```
/// # How it fits
/// It reports on [`pade_eval_batch`] and [`series_reciprocal_batch`]. It never changes a result.
/// # See also
/// [`pade_eval_batch`], [`series_reciprocal_batch`].
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/batch.md#batch_kernel`
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    {
        crate::simd::kernel_name()
    }
    #[cfg(not(feature = "simd"))]
    {
        "scalar"
    }
}

/// Test hook for the kernel choice.
#[cfg(feature = "simd")]
#[doc(hidden)]
pub mod hook {
    /// Forces the scalar kernel when `on` is true.
    /// # Usage
    /// Call it from tests only; the batch results keep the same bits.
    /// # Examples
    /// ```
    /// ricemath_expmath::batch::hook::force_scalar_kernel(true);
    /// assert_eq!(ricemath_expmath::batch_kernel(), "scalar");
    /// ricemath_expmath::batch::hook::force_scalar_kernel(false);
    /// ```
    /// # See also
    /// [`crate::batch_kernel`].
    ///
    /// # References
    ///
    /// - No source has been read for this method yet.
    /// - Method steps: `docs/methods/batch.md#force_scalar_kernel`
    pub fn force_scalar_kernel(on: bool) {
        crate::simd::force_scalar(on);
    }
}

/// Evaluates a rational polynomial at many points in one call. Pass shared numerator and
/// denominator coefficients, input points, and one result slot per point. Each slot has the same
/// value bits or error as `pade_eval`. A wrong output length returns `BatchError` before writes.
///
/// Evaluates shared rational polynomial coefficients at each input point.
/// # Usage
/// Coefficients are in increasing powers; `out.len()` must equal `x.len()`.
/// # Errors
/// Returns [`BatchError`] before writes for a wrong `out` length; scalar errors go per lane.
/// Empty batches do not check shared coefficients.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64)];
/// ricemath_expmath::pade_eval_batch(&[1.0], &[1.0], &[0.0], &mut out)?;
/// assert_eq!(out[0].unwrap().to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_expmath::BatchError>(())
/// ```
/// # How it fits
/// Build the shared coefficients with [`pade`](crate::pade::pade). Use
/// [`pade_eval`](crate::pade::pade_eval) for one point.
/// # See also
/// [`crate::pade_eval`], [`series_reciprocal_batch`].
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/batch.md#pade_eval_batch`
pub fn pade_eval_batch<T: Float>(
    num: &[T],
    den: &[T],
    x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("out", x.len(), out.len())?;
    kernel::evaluate(num, den, x, out);
    Ok(())
}

/// Computes the reciprocal of each input power series in one call. Pass input series, mutable
/// output series, and one result slot per series. Each lane follows `pade::series_reciprocal`,
/// including partial writes on overflow. Wrong outer lengths return `BatchError` before writes.
/// Output series contain 1 to 32 coefficients.
///
/// Computes the reciprocal series for each input series.
/// # Usage
/// `out` and `results` have one entry per input series; scalar length and partial write rules apply.
/// # Errors
/// Checks outer `out`, then `results` lengths before writes; returns [`BatchError`]
/// on mismatch. Scalar errors, including inner length errors, go in `results`.
/// # Examples
/// ```
/// let (mut coefficients, mut results) = ([0.0_f32; 2], [Ok(())]);
/// ricemath_expmath::series_reciprocal_batch(&[&[1.0, -1.0]], &mut [&mut coefficients], &mut results)?;
/// assert_eq!(results, [Ok(())]);
/// assert_eq!(coefficients.map(f32::to_bits), [1.0_f32.to_bits(); 2]);
/// # Ok::<(), ricemath_expmath::BatchError>(())
/// ```
/// # How it fits
/// Use [`series_reciprocal`](crate::pade::series_reciprocal) for one series. The input series can
/// come from [`series_exp`](crate::pade::series_exp) or [`series_log`](crate::pade::series_log),
/// and the output goes to [`pade`](crate::pade::pade).
/// # See also
/// [`crate::pade::series_reciprocal`], [`pade_eval_batch`].
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/batch.md#series_reciprocal_batch`
pub fn series_reciprocal_batch<T: Float>(
    f: &[&[T]],
    out: &mut [&mut [T]],
    results: &mut [Result<(), Error>],
) -> Result<(), BatchError> {
    length("out", f.len(), out.len())?;
    length("results", f.len(), results.len())?;
    kernel::reciprocal(f, out, results);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
