# Batch measurements

The two batch functions use the scalar function as their definition.
Each result has the same bits as the scalar result for that element.
The optional `simd` feature selects AVX2 on supported x86-64 processors.
It selects NEON on ARM64. It is off by default.
Other targets use the scalar kernel.

## Measured results

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Measurement date: 2026-12-15. Profile: release. Active kernel: `avx2`.
No extra target or compiler flags were set for this run.

Each value is microseconds per complete batch, including output writes.
The scalar loop calls the public scalar function once per element.
The scalar batch uses the batch API with the scalar kernel forced on.
The SIMD batch uses the same API with normal dispatch.
All three paths use the same inputs and output storage.
The program checks output bits against the scalar loop after each batch path.

| Function | Type | Elements | Scalar loop (us) | Scalar batch (us) | SIMD batch (us) |
|---|---|---|---|---|---|
| `pade_eval_batch` | f32 | 64 | 1.971 | 1.788 | 0.681 |
| `pade_eval_batch` | f64 | 64 | 2.010 | 2.070 | 0.839 |
| `series_reciprocal_batch` | f32 | 64 | 10.662 | 10.513 | 5.672 |
| `series_reciprocal_batch` | f64 | 64 | 11.147 | 13.524 | 7.831 |
| `pade_eval_batch` | f32 | 1000 | 32.164 | 30.896 | 11.924 |
| `pade_eval_batch` | f64 | 1000 | 34.079 | 32.428 | 12.905 |
| `series_reciprocal_batch` | f32 | 1000 | 170.141 | 167.016 | 86.289 |
| `series_reciprocal_batch` | f64 | 1000 | 162.375 | 171.563 | 120.946 |
| `pade_eval_batch` | f32 | 100000 | 3280.160 | 3131.569 | 1320.047 |
| `pade_eval_batch` | f64 | 100000 | 3319.529 | 3241.248 | 1291.904 |
| `series_reciprocal_batch` | f32 | 100000 | 17114.669 | 18891.113 | 9172.119 |
| `series_reciprocal_batch` | f64 | 100000 | 17151.949 | 16833.266 | 12643.500 |

The measured gain over the scalar loop is about 2.5 to 2.9 times for Pade.
For reciprocal series it is about 1.3 to 2.0 times.
The f64 reciprocal gain is smaller than the four-lane width might suggest.
Batch checks, data movement and scalar work limit the gain.
These values describe this input set. They do not promise a speed increase.
NEON speed was not measured in this run.

## Repeat the run

Run from the repository root on a processor with AVX2 or NEON:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch -- --ignored --nocapture
```

The program uses the standard Rust test harness. It needs no new dependency.
It reports the active kernel and rejects a scalar-only processor for this run.
Each path gets one warmup call and five timed samples.
Each sample repeats full batches for at least 20 milliseconds.
The table shows the median time per batch across those five samples.
Input creation, allocation, bit checks and kernel selection are outside the timer.
The program uses `black_box` to keep inputs and output writes in the timed work.
Clock reads and loop control are included. Large batches can have few repeats.
Processor load and frequency changes can change the results.

Pade uses numerator `[1, -0.5, 0.25, 0.125]` and denominator `[1, 0.25, 0.125]`.
Input point `i` is `(i % 1024) / 1024 - 0.5`.
Each reciprocal series has eight input and eight output coefficients.
Its input is `[1 + (i % 16) / 16, -0.5, 0.25, 0, 0.125, 0, 0, 0]`.
Inputs are converted to the measured float type before timing.
These are finite inputs with no scalar errors.
Error cases and other polynomial or series lengths can have different speeds.

## Document checks

`benches/batch.rs::documented_measurements_cover_each_batch_and_size` checks
that each function, type and size has exactly one row with three positive times.
`benches/batch.rs::readme_explains_simd_and_equal_bits` checks the README instructions.
The gate runs these checks. It does not run the timing test.
