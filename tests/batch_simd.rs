//! The SIMD kernels give the bits of the scalar functions, and the forced scalar kernel passes.
#![cfg(feature = "simd")]

use ricemath_expmath::batch::hook::force_scalar_kernel;
use ricemath_expmath::pade::series_reciprocal;
use ricemath_expmath::{Float, batch_kernel, pade_eval, pade_eval_batch, series_reciprocal_batch};

fn points<T: Float>(n: usize) -> Vec<T> {
    let mut v: Vec<T> = (0_u32..)
        .take(n)
        .map(|i| T::from_f64(f64::from(i) * 0.37 - 5.1))
        .collect();
    // A pole, a non-finite point and a huge one go through the scalar fallback.
    for (i, special) in [(1, 1.0), (3, f64::NAN), (5, 1e300)] {
        if let Some(p) = v.get_mut(i) {
            *p = T::from_f64(special);
        }
    }
    v
}

fn check_eval<T: Float>() {
    let num = [1.0, -0.5, 0.25, 0.125].map(T::from_f64);
    let den = [1.0, 0.0, -1.0].map(T::from_f64);
    for n in [0, 1, 3, 4, 7, 8, 9, 63, 64, 65, 200] {
        let x = points::<T>(n);
        let mut out = vec![Ok(T::ZERO); n];
        pade_eval_batch(&num, &den, &x, &mut out).unwrap();
        for (&p, got) in x.iter().zip(&out) {
            let want = pade_eval(&num, &den, p);
            assert_eq!(
                got.map(|v| v.to_f64().to_bits()),
                want.map(|v| v.to_f64().to_bits())
            );
        }
    }
    let mut out = vec![Ok(T::ZERO); 9];
    pade_eval_batch(&[], &den, &points::<T>(9), &mut out).unwrap();
    assert!(out.iter().all(Result::is_err));
}

fn check_reciprocal<T: Float>() {
    for (count, len) in [
        (1_usize, 3_usize),
        (4, 5),
        (8, 32),
        (9, 7),
        (17, 1),
        (16, 33),
    ] {
        let series: Vec<Vec<T>> = (0_u32..)
            .take(count)
            .map(|s| {
                let mut f: Vec<T> = (0_u32..40)
                    .map(|k| T::from_f64(1.0 / (1.0 + f64::from(k + s))))
                    .collect();
                if s == 2 {
                    f[0] = T::ZERO; // scalar error
                }
                if s == 5 {
                    f[1] = T::from_f64(f64::NAN); // scalar error
                }
                f
            })
            .collect();
        let inputs: Vec<&[T]> = series.iter().map(Vec::as_slice).collect();
        let mut got = vec![vec![T::ZERO; len]; count];
        let mut want = got.clone();
        let mut results = vec![Ok(()); count];
        let mut outs: Vec<&mut [T]> = got.iter_mut().map(Vec::as_mut_slice).collect();
        series_reciprocal_batch(&inputs, &mut outs, &mut results).unwrap();
        for ((f, w), r) in inputs.iter().zip(&mut want).zip(&results) {
            assert_eq!(series_reciprocal(f, w), *r);
        }
        let bits = |m: &[Vec<T>]| {
            m.iter()
                .flatten()
                .map(|v| v.to_f64().to_bits())
                .collect::<Vec<_>>()
        };
        assert_eq!(bits(&got), bits(&want));
    }
}

#[test]
fn simd_and_forced_scalar_kernels_have_scalar_bits() {
    // Given the feature, when the batch runs with each kernel, then every result has scalar bits.
    force_scalar_kernel(false);
    let natural = batch_kernel();
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    assert_eq!(natural == "avx2", is_x86_feature_detected!("avx2"));
    #[cfg(target_arch = "aarch64")]
    assert_eq!(natural, "neon");
    assert!(["scalar", "avx2", "neon"].contains(&natural));
    check_eval::<f64>();
    check_eval::<f32>();
    check_reciprocal::<f64>();
    check_reciprocal::<f32>();
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    check_eval::<f64>();
    check_eval::<f32>();
    check_reciprocal::<f64>();
    check_reciprocal::<f32>();
    force_scalar_kernel(false);
    assert_eq!(batch_kernel(), natural);
}
