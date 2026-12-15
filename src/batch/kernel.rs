//! Scalar lane kernels. Chunk storage is bounded independently of the lane count.
use crate::{Error, Float};

pub(super) fn evaluate<T: Float>(num: &[T], den: &[T], x: &[T], out: &mut [Result<T, Error>]) {
    for (points, target) in x.chunks(64).zip(out.chunks_mut(64)) {
        let mut lanes = [Ok(T::ZERO); 64];
        for (&point, lane) in points.iter().zip(&mut lanes) {
            *lane = crate::pade_eval(num, den, point);
        }
        for (slot, value) in target.iter_mut().zip(lanes) {
            *slot = value;
        }
    }
}

pub(super) fn reciprocal<T: Float>(
    f: &[&[T]],
    out: &mut [&mut [T]],
    results: &mut [Result<(), Error>],
) {
    for ((inputs, outputs), target) in f
        .chunks(64)
        .zip(out.chunks_mut(64))
        .zip(results.chunks_mut(64))
    {
        let mut lanes = [Ok(()); 64];
        for ((input, output), lane) in inputs.iter().zip(outputs).zip(&mut lanes) {
            *lane = crate::pade::series_reciprocal(input, output);
        }
        for (slot, value) in target.iter_mut().zip(lanes) {
            *slot = value;
        }
    }
}
