//! Scalar batches with caller-owned outputs and independent lane errors.
//!
//! Lengths are checked before writes. Empty batches succeed; chunks have at most 64 lanes.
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
        let Self {
            name,
            expected,
            actual,
        } = self;
        write!(f, "{name}: expected {expected} lanes, got {actual}")
    }
}

impl core::error::Error for BatchError {}

fn length(name: &'static str, expected: usize, actual: usize) -> Result<(), BatchError> {
    if expected == actual {
        Ok(())
    } else {
        Err(BatchError {
            name,
            expected,
            actual,
        })
    }
}

/// Reports the active batch implementation.
/// # Usage
/// Returns `"scalar"` on every target.
/// # Examples
/// ```
/// assert_eq!(ricemath_expmath::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`pade_eval_batch`], [`series_reciprocal_batch`].
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Evaluates shared rational polynomial coefficients at each input point.
/// # Usage
/// Coefficients are in increasing powers; `out.len()` must equal `x.len()`.
/// # Errors
/// Returns [`BatchError`] before writes for a wrong `out` length. Scalar errors
/// are stored per lane. Empty batches do not check shared coefficients.
/// # Examples
/// ```
/// use ricemath_expmath::pade_eval_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// pade_eval_batch(&[1.0], &[1.0, -1.0], &[0.0, 1.0], &mut out)?;
/// assert_eq!(out[0].unwrap().to_bits(), 1.0_f64.to_bits());
/// assert!(out[1].is_err());
/// # Ok::<(), ricemath_expmath::BatchError>(())
/// ```
/// # See also
/// [`crate::pade_eval`], [`series_reciprocal_batch`].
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

/// Computes the reciprocal series for each input series.
/// # Usage
/// `out` and `results` each have one entry per input series in `f`. Scalar
/// length rules and partial writes apply per lane; other lanes still run.
/// # Errors
/// Checks outer `out`, then `results` lengths before writes; returns [`BatchError`]
/// on mismatch. Scalar errors, including inner length errors, go in `results`.
/// # Examples
/// ```
/// use ricemath_expmath::series_reciprocal_batch;
/// let mut coefficients = [0.0_f32; 2];
/// let mut results = [Ok(())];
/// series_reciprocal_batch(&[&[1.0, -1.0]], &mut [&mut coefficients], &mut results)?;
/// assert_eq!(results, [Ok(())]);
/// assert_eq!(coefficients.map(f32::to_bits), [1.0_f32.to_bits(); 2]);
/// # Ok::<(), ricemath_expmath::BatchError>(())
/// ```
/// # See also
/// [`crate::pade::series_reciprocal`], [`pade_eval_batch`].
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
