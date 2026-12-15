//! NEON kernels. Each lane follows the scalar operation order.
//! Products and sums use separate instructions. Exceptional lanes use the scalar function.
use crate::Float;

/// Views a slice of `T` as a slice of `U`. Callers check that both have the same size.
fn view<T: Float, U>(s: &[T]) -> &[U] {
    // SAFETY: `Float` is sealed to `f32` and `f64`; callers pass the float type of the same size,
    // so the element layout, the alignment and the bit validity are equal.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }
}

/// Converts one float to the other name of the same type. Callers check that both have the same size.
fn conv<T: Copy, U: Copy>(v: T) -> U {
    // SAFETY: callers pass `f32` or `f64` and the float type `U` of the same size.
    unsafe { core::mem::transmute_copy::<T, U>(&v) }
}

macro_rules! kernels {
    ($m:ident, $t:ty, $n:literal, $v:ident, $set:ident, $mul:ident, $add:ident, $div:ident,
     $neg:ident, $ld:ident, $st:ident) => {
        pub(super) mod $m {
            use super::{conv, view};
            use crate::{Error, Float};
            use core::arch::aarch64::{$add, $div, $ld, $mul, $neg, $set, $st, $v};

            #[target_feature(enable = "neon")]
            fn load(a: &[$t; $n]) -> $v {
                // SAFETY: `a` holds `$n` values and the load needs no alignment.
                unsafe { $ld(a.as_ptr()) }
            }

            #[target_feature(enable = "neon")]
            fn store(v: $v) -> [$t; $n] {
                let mut a = [0.0; $n];
                // SAFETY: `a` has room for `$n` values and the store needs no alignment.
                unsafe { $st(a.as_mut_ptr(), v) };
                a
            }

            #[target_feature(enable = "neon")]
            fn horner(c: &[$t], x: $v) -> $v {
                let mut values = c.iter().rev();
                let mut s = $set(values.next().copied().unwrap_or(0.0));
                for &a in values {
                    s = $add($mul(s, x), $set(a));
                }
                s
            }

            #[target_feature(enable = "neon")]
            fn block(num: &[$t], den: &[$t], x: &[$t; $n]) -> [[$t; $n]; 3] {
                let xv = load(x);
                let (p, q) = (horner(num, xv), horner(den, xv));
                [store(p), store(q), store($div(p, q))]
            }

            #[target_feature(enable = "neon")]
            fn series(ft: &[[$t; $n]; 32], n: usize) -> [[$t; $n]; 32] {
                let zero = $set(0.0);
                let f0 = ft.first().map_or(zero, |a| load(a));
                let mut gv = [zero; 32];
                for i in 0..n {
                    let value = if i == 0 {
                        $div($set(1.0), f0)
                    } else {
                        let mut sum = zero;
                        for k in 1..=i {
                            if let (Some(fk), Some(&g)) = (ft.get(k), gv.get(i - k)) {
                                sum = $add(sum, $mul(load(fk), g));
                            }
                        }
                        $div($neg(sum), f0)
                    };
                    if let Some(slot) = gv.get_mut(i) {
                        *slot = value;
                    }
                }
                let mut g = [[0.0; $n]; 32];
                for (row, v) in g.iter_mut().zip(gv) {
                    *row = store(v);
                }
                g
            }

            pub(in crate::simd) fn evaluate<T: Float>(
                num: &[T],
                den: &[T],
                x: &[T],
                out: &mut [Result<T, Error>],
            ) {
                let valid = [num, den]
                    .iter()
                    .all(|c| !c.is_empty() && c.iter().all(|v| v.is_finite()));
                let (nv, dv, xv) = (view::<T, $t>(num), view::<T, $t>(den), view::<T, $t>(x));
                for ((points, raw), slots) in
                    xv.chunks($n).zip(x.chunks($n)).zip(out.chunks_mut($n))
                {
                    let lanes = <&[$t; $n]>::try_from(points)
                        .ok()
                        .filter(|a| valid && a.iter().all(|v| v.is_finite()));
                    // SAFETY: NEON is present on every AArch64 target.
                    let done = lanes.map(|a| unsafe { block(nv, dv, a) });
                    for (i, (slot, &point)) in slots.iter_mut().zip(raw).enumerate() {
                        let fast = done.as_ref().and_then(|[_, q, v]| {
                            let (q, v) = (q.get(i)?, v.get(i)?);
                            (q.abs() > 0.0 && v.is_finite()).then_some(*v)
                        });
                        *slot = match fast {
                            Some(v) => Ok(conv::<$t, T>(v)),
                            None => crate::pade_eval(num, den, point),
                        };
                    }
                }
            }

            /// Computes `$n` series together. Returns `false` and writes nothing when a lane needs the scalar code.
            fn group<T: Float>(fs: &[&[T]], os: &mut [&mut [T]]) -> bool {
                let n = os.first().map_or(0, |o| o.len());
                if fs.len() != $n || !(1..=32).contains(&n) || os.iter().any(|o| o.len() != n) {
                    return false;
                }
                let mut ft = [[0.0; $n]; 32];
                for (lane, f) in fs.iter().enumerate() {
                    let Some(used) = f.get(..n).map(view::<T, $t>) else {
                        return false;
                    };
                    if used.iter().any(|v| !v.is_finite())
                        || used.first().is_none_or(|v| v.abs() <= 0.0)
                    {
                        return false;
                    }
                    for (row, &v) in ft.iter_mut().zip(used) {
                        if let Some(cell) = row.get_mut(lane) {
                            *cell = v;
                        }
                    }
                }
                // SAFETY: NEON is present on every AArch64 target.
                let g = unsafe { series(&ft, n) };
                if !g
                    .iter()
                    .take(n)
                    .all(|row| row.iter().all(|v| v.is_finite()))
                {
                    return false;
                }
                for (lane, o) in os.iter_mut().enumerate() {
                    for (slot, row) in o.iter_mut().zip(&g) {
                        if let Some(&v) = row.get(lane) {
                            *slot = conv::<$t, T>(v);
                        }
                    }
                }
                true
            }

            pub(in crate::simd) fn reciprocal<T: Float>(
                f: &[&[T]],
                out: &mut [&mut [T]],
                results: &mut [Result<(), Error>],
            ) {
                for ((inputs, outputs), target) in f
                    .chunks($n)
                    .zip(out.chunks_mut($n))
                    .zip(results.chunks_mut($n))
                {
                    if group(inputs, outputs) {
                        target.fill(Ok(()));
                    } else {
                        for ((input, output), slot) in inputs.iter().zip(outputs).zip(target) {
                            *slot = crate::pade::series_reciprocal(input, output);
                        }
                    }
                }
            }
        }
    };
}

kernels!(
    lanes_f64,
    f64,
    2,
    float64x2_t,
    vdupq_n_f64,
    vmulq_f64,
    vaddq_f64,
    vdivq_f64,
    vnegq_f64,
    vld1q_f64,
    vst1q_f64
);
kernels!(
    lanes_f32,
    f32,
    4,
    float32x4_t,
    vdupq_n_f32,
    vmulq_f32,
    vaddq_f32,
    vdivq_f32,
    vnegq_f32,
    vld1q_f32,
    vst1q_f32
);
