//! Scalar lane kernels. Chunk storage is bounded independently of the lane count.
use crate::{Error, Float};

pub(super) fn evaluate<T: Float>(num: &[T], den: &[T], x: &[T], out: &mut [Result<T, Error>]) {
    #[cfg(feature = "simd")]
    if crate::simd::evaluate(num, den, x, out) {
        return;
    }
    for (points, target) in x.chunks(64).zip(out.chunks_mut(64)) {
        for (&point, slot) in points.iter().zip(target) {
            *slot = crate::pade_eval(num, den, point);
        }
    }
}

pub(super) fn reciprocal<T: Float>(
    f: &[&[T]],
    out: &mut [&mut [T]],
    results: &mut [Result<(), Error>],
) {
    #[cfg(feature = "simd")]
    if crate::simd::reciprocal(f, out, results) {
        return;
    }
    for ((inputs, outputs), target) in f
        .chunks(64)
        .zip(out.chunks_mut(64))
        .zip(results.chunks_mut(64))
    {
        for ((input, output), slot) in inputs.iter().zip(outputs).zip(target) {
            *slot = crate::pade::series_reciprocal(input, output);
        }
    }
}
