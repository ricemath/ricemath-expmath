//! Dependency-free batch timings and checks for the published measurement table.

#[test]
fn documented_measurements_cover_each_batch_and_size() {
    // Given the document, when its table is read, then each case has three positive timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (us) | Scalar batch (us) | SIMD batch (us) |\n|---|---|---|---|---|---|"));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 12);
    for function in ["pade_eval_batch", "series_reciprocal_batch"] {
        for float in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let matches: Vec<_> = rows
                    .iter()
                    .filter(|line| {
                        let cells: Vec<_> = line.split('|').map(str::trim).collect();
                        cells.get(1) == Some(&format!("`{function}`").as_str())
                            && cells.get(2) == Some(&float)
                            && cells.get(3) == Some(&size)
                    })
                    .collect();
                assert_eq!(matches.len(), 1);
                let cells: Vec<_> = matches[0].split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for value in cells.iter().skip(4).take(3) {
                    let timing = value.parse::<f64>().unwrap();
                    assert!(timing.is_finite() && timing > 0.0);
                }
            }
        }
    }
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch -- --ignored --nocapture"));
    assert!(doc.contains("Processor family:"));
    assert!(doc.contains("Compiler:"));
}

#[test]
fn readme_explains_simd_and_equal_bits() {
    // Given the README, when SIMD instructions are read, then activation and equal bits are stated.
    let doc = std::fs::read_to_string("README.md").unwrap();
    let (_, instructions) = doc.split_once("The optional `simd` feature").unwrap();
    let (instructions, _) = instructions.split_once("Import the functions").unwrap();
    assert!(instructions.contains("features = [\"simd\"]"));
    assert!(instructions.contains("same bits"));
    assert!(instructions.contains("AVX2") && instructions.contains("NEON"));
}

#[cfg(feature = "simd")]
mod timing {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_expmath::batch::hook::force_scalar_kernel;
    use ricemath_expmath::pade::series_reciprocal;
    use ricemath_expmath::{
        Float, batch_kernel, pade_eval, pade_eval_batch, series_reciprocal_batch,
    };
    use std::io::{Write, stdout};
    use std::time::Instant;

    // Five samples after warmup; each sample runs for at least 20 ms.
    fn measure(mut run: impl FnMut()) -> f64 {
        run();
        let mut samples = [0.0_f64; 5];
        for sample in &mut samples {
            let start = Instant::now();
            let mut repeats = 0_u32;
            while start.elapsed() < Duration::from_millis(20) {
                run();
                repeats += 1;
            }
            *sample = start.elapsed().as_secs_f64() * 1e6 / f64::from(repeats);
        }
        samples.sort_by(f64::total_cmp);
        let [_, _, median, _, _] = samples;
        median
    }

    fn evaluation<T: Float>(n: usize) -> [f64; 3] {
        let num = [1.0, -0.5, 0.25, 0.125].map(T::from_f64);
        let den = [1.0, 0.25, 0.125].map(T::from_f64);
        let x: Vec<T> = (0_u32..)
            .take(n)
            .map(|i| T::from_f64(f64::from(i % 1024) / 1024.0 - 0.5))
            .collect();
        let mut out = vec![Ok(T::ZERO); n];
        let scalar = measure(|| {
            for (&point, result) in black_box(&x).iter().zip(&mut out) {
                *result = pade_eval(black_box(&num), black_box(&den), point);
            }
            black_box(&out);
        });
        let expected: Vec<_> = out
            .iter()
            .map(|r| r.map(|v| v.to_f64().to_bits()))
            .collect();
        let mut times = [scalar, 0.0, 0.0];
        for (force, time) in [true, false].into_iter().zip(times.iter_mut().skip(1)) {
            force_scalar_kernel(force);
            *time = measure(|| {
                assert!(
                    pade_eval_batch(black_box(&num), black_box(&den), black_box(&x), &mut out)
                        .is_ok()
                );
                black_box(&out);
            });
            assert_eq!(
                expected,
                out.iter()
                    .map(|r| r.map(|v| v.to_f64().to_bits()))
                    .collect::<Vec<_>>()
            );
        }
        assert!(out.iter().all(Result::is_ok));
        times
    }

    fn reciprocal<T: Float>(n: usize) -> [f64; 3] {
        let inputs: Vec<[T; 8]> = (0_u32..)
            .take(n)
            .map(|i| {
                [
                    1.0 + f64::from(i % 16) / 16.0,
                    -0.5,
                    0.25,
                    0.0,
                    0.125,
                    0.0,
                    0.0,
                    0.0,
                ]
                .map(T::from_f64)
            })
            .collect();
        let inputs: Vec<&[T]> = inputs.iter().map(<[T; 8]>::as_slice).collect();
        let mut storage = vec![[T::ZERO; 8]; n];
        let mut out: Vec<&mut [T]> = storage.iter_mut().map(<[T; 8]>::as_mut_slice).collect();
        let mut results = vec![Ok(()); n];
        let scalar = measure(|| {
            for ((input, output), result) in
                black_box(&inputs).iter().zip(&mut out).zip(&mut results)
            {
                *result = series_reciprocal(input, output);
            }
            black_box((&out, &results));
        });
        let bits = |outputs: &[&mut [T]]| {
            outputs
                .iter()
                .flat_map(|r| r.iter())
                .map(|v| v.to_f64().to_bits())
                .collect::<Vec<_>>()
        };
        let expected = bits(&out);
        let mut times = [scalar, 0.0, 0.0];
        for (force, time) in [true, false].into_iter().zip(times.iter_mut().skip(1)) {
            force_scalar_kernel(force);
            *time = measure(|| {
                assert!(
                    series_reciprocal_batch(black_box(&inputs), &mut out, &mut results).is_ok()
                );
                black_box((&out, &results));
            });
            assert_eq!(expected, bits(&out));
        }
        assert!(results.iter().all(Result::is_ok));
        times
    }

    #[test]
    #[ignore = "timing run: use the repeat command in docs/benchmarks.md"]
    fn measurements() -> Result<(), Box<dyn core::error::Error>> {
        force_scalar_kernel(false);
        let kernel = batch_kernel();
        assert_ne!(
            kernel, "scalar",
            "a SIMD processor is required to measure SIMD"
        );
        let mut output = stdout().lock();
        writeln!(output, "Kernel: {kernel}")?;
        writeln!(
            output,
            "| Function | Type | Elements | Scalar loop (us) | Scalar batch (us) | SIMD batch (us) |"
        )?;
        writeln!(output, "|---|---|---|---|---|---|")?;
        for n in [64, 1000, 100_000] {
            for (name, float, times) in [
                ("pade_eval_batch", "f32", evaluation::<f32>(n)),
                ("pade_eval_batch", "f64", evaluation::<f64>(n)),
                ("series_reciprocal_batch", "f32", reciprocal::<f32>(n)),
                ("series_reciprocal_batch", "f64", reciprocal::<f64>(n)),
            ] {
                let [scalar, batch, simd] = times;
                writeln!(
                    output,
                    "| `{name}` | {float} | {n} | {scalar:.3} | {batch:.3} | {simd:.3} |"
                )?;
            }
        }
        force_scalar_kernel(false);
        Ok(())
    }
}
