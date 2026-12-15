//! Scalar batches with caller-owned outputs and independent lane errors.
//!
//! Outer lengths are checked before writes. Empty batches succeed. Work is split into
//! groups of at most 64 lanes. Each lane calls the scalar function in its original order.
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
        write!(
            f,
            "{}: expected {} lanes, got {}",
            self.name, self.expected, self.actual
        )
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
///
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

/// Evaluates one rational polynomial at each input point.
///
/// # Usage
/// `num` and `den` are shared coefficients in increasing powers. `out.len()` must
/// equal `x.len()`. Each output holds the scalar value or its scalar error.
/// # Errors
/// Returns [`BatchError`] for a wrong `out` length, before any write. Scalar
/// coefficient, point and pole errors are stored in their lanes, including errors
/// shared by all lanes. An empty batch does not check the shared coefficients.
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
///
/// # Usage
/// `out` and `results` each have one entry per input series in `f`. Each output
/// series follows the scalar length rules (1 to 32 coefficients). Outputs keep
/// the scalar partial writes if a lane overflows. Other lanes still run.
/// # Errors
/// Returns [`BatchError`] for a wrong outer `out` length, then a wrong `results`
/// length, before any write. Scalar errors are stored in `results`; input and
/// output lengths within a lane are checked by [`crate::pade::series_reciprocal`].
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
