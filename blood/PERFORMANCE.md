# Blood performance and benchmark report

Developer notes for benchmarking, profiling, and optimizing `ricemath_expmath` under `blood/`.
All before-and-after measurements below were taken on the same computer and measurement work copy (`target/blood/work`), comparing the unchanged baseline (`before`) against the optimized library (`after`).

## Environment

- Compiler: `blood 0.0.25 (store vintage #e480e909)`
- Operating system: Linux 7.0.0-44-generic (`Ubuntu 26.04.1 LTS`, GNU/Linux)
- Processor architecture: `x86_64`
- Line samples (`blood profile --lines`): not available on this computer because the kernel setting `perf_event_paranoid` is `4` and cannot be changed. Hotspot analysis uses repeated `blood bench` runs (three runs before and three runs after), `blood profile --alloc`, and code reading.

## Verified coverage

- Replay comparison: `196287` compared lines (`examples/blood_table.rs` vs `blood/check/`, exact bit-for-bit match, unchanged from baseline)
- Blood unit tests: `145` declared, `145` executed, `145` passed (`0` failed, `0` skipped, `0` refused; unchanged from baseline)
- `Not in this language` entries in `blood/README.md`: `11` (`batch_kernel`, `pade_eval_batch`, `pade_eval_batch_ratio`, `series_reciprocal_batch`, `cf_terms_ratio`, `best_rational_ratio`, `rational_within_ratio`, `pade_eval_ratio`, `find_poly_ratio`, `identify_linear_ratio`, `pslq_ratio`; no new entry added)
- Benchmarks in `blood/bench/bench.blood`: `40` public computational functions (fixed inputs taken from `examples/blood_table.rs`)
- Public Blood signatures changed: none (all public names, parameter lists, return types, error behavior, and floating-point arithmetic order are preserved)

## How to run benchmarks

Run benchmarks in a temporary work copy under `target/blood/work` so `.blood/` build and baseline artifacts stay out of git. Every `blood` invocation uses `BLOOD_TOOLCHAIN_AUTO=0`, `BLOOD_OFFLINE=1`, `ulimit -v 8388608`, and `nice -n 10`:

```sh
python3 -I - <<'PY'
import shutil
from pathlib import Path
work = Path('target/blood/work')
if work.exists():
    shutil.rmtree(work)
shutil.copytree('blood', work, ignore=shutil.ignore_patterns('.blood'))
for source in Path('blood/expmath').glob('math_*.blood'):
    (work / 'check' / source.name).write_text(
        source.read_text().replace('namespace ricemath_expmath', 'namespace check'))
PY
(
    cd target/blood/work
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood bench --save before
    nice -n 10 blood bench
    nice -n 10 blood bench
)
```

After updating `target/blood/work/expmath/` in the same work copy (keeping `.blood/bench/before.jsonl`), compare against the saved baseline and save the new measurements (never commit `.blood/bench/*.jsonl`):

```sh
(
    cd target/blood/work
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood bench --compare before
    nice -n 10 blood bench --save after
    nice -n 10 blood bench --compare before
)
```

Note on `blood bench --compare before`: each benchmark accumulates its per-iteration output into a `u64` across the adaptive `b.step()` loop. When an optimization changes speed enough for `blood bench` to scale the iteration count (for example 4x more iterations), `blood bench --compare` reports `CHECKSUM_MISMATCH` proportional to the iteration count change. Bit-exactness of every function is independently verified by the 196,287-line Rust replay in `tools/gate.d/50-blood.sh`.

The Blood gate step (`tools/gate.d/50-blood.sh`) compiles `blood/bench/` with `blood check` and lints it with `blood lint`. It never executes `blood bench` and imposes no timing threshold.

## Before-and-after measurements

Measured across three consecutive `blood bench` runs on the unchanged baseline (`before`) and three consecutive runs on the optimized library (`after`) in the same `target/blood/work` copy (`-O3`, peak RSS `2.1–2.3 MiB`). Ranges (`min–max` across the three runs) are reported so run-to-run variance above 10 % is shown explicitly. Speedup is `median(before) / median(after)` (`> 1.0x` is faster; `< 1.0x` is slower).

| Benchmark | Before (ns/iter, 3 runs) | After (ns/iter, 3 runs) | Speedup (median) |
| --- | --- | --- | ---: |
| `bench_lll_reduce` | `5195.8–12034` | `2224.8–2516.2` | 2.64x |
| `bench_cf_terms` | `5765.2–6892.4` | `359.1–456.8` | 17.54x |
| `bench_farey_neighbors` | `6135.3–6327.1` | `1193.0–1316.1` | 4.77x |
| `bench_rational_within` | `3353.1–4797.2` | `747.5–829.5` | 4.95x |
| `bench_rational_within_f32` | `2265.3–4273.6` | `720.2–747.3` | 5.07x |
| `bench_simplest_between` | `2864.4–3876.3` | `617.3–658.0` | 6.06x |
| `bench_cf_terms_f32` | `3224.0–3491.6` | `160.5–175.5` | 20.42x |
| `bench_pell_general` | `2319.5–3968.1` | `1089.6–1647.5` | 2.24x |
| `bench_best_rational_f32` | `2927.8–3027.5` | `865.8–882.9` | 3.45x |
| `bench_best_rational` | `2902.0–2994.3` | `740.0–931.1` | 3.27x |
| `bench_pell` | `1149.0–1893.1` | `506.4–609.6` | 2.31x |
| `bench_find_poly` | `841.5–1725.7` | `785.9–786.8` | 1.51x |
| `bench_find_poly_f32` | `745.2–1354.4` | `749.2–780.9` | 1.58x |
| `bench_integer_kernel` | `694.8–1327.4` | `533.3–594.8` | 2.19x |
| `bench_identify_linear_f32` | `794.9–1302.9` | `736.2–851.8` | 1.23x |
| `bench_pell_general_next` | `822.3–1778.2` | `250.5–257.3` | 3.40x |
| `bench_pell_nth` | `901.6–1112.5` | `243.2–254.3` | 3.93x |
| `bench_hermite_normal_form` | `852.6–1246.2` | `341.1–383.1` | 2.53x |
| `bench_pell_negative` | `837.4–1286.9` | `507.3–519.9` | 1.62x |
| `bench_pslq` | `807.7–954.1` | `512.9–551.6` | 1.54x |
| `bench_solve_integer` | `584.4–1083.3` | `308.7–321.6` | 2.68x |
| `bench_identify_linear` | `614.1–1159.9` | `844.9–866.2` | 0.89x |
| `bench_pslq_f32` | `645.9–812.2` | `448.8–630.5` | 1.58x |
| `bench_convergents` | `400.5–444.3` | `12.04–14.57` | 33.42x |
| `bench_sqrt_cf` | `329.9–511.5` | `253.1–264.7` | 1.39x |
| `bench_smith_normal_form` | `280.5–352.5` | `130.6–135.9` | 2.67x |
| `bench_cf_value` | `266.4–281.5` | `62.67–74.21` | 4.23x |
| `bench_cf_value_f32` | `223.2–293.0` | `54.10–61.76` | 4.70x |
| `bench_quadratic_cf` | `96.70–104.6` | `31.23–33.55` | 3.15x |
| `bench_series_exp` | `7.76–100.6` | `72.69–80.58` | 1.06x |
| `bench_series_log` | `55.70–80.92` | `73.72–79.87` | 0.98x |
| `bench_series_reciprocal` | `60.64–73.23` | `62.98–65.84` | 0.95x |
| `bench_pade_f32` | `8.50–17.25` | `33.21–35.46` | 0.45x |
| `bench_pade` | `7.87–14.08` | `35.68–39.57` | 0.28x |
| `bench_constant_dd_f32` | `3.93–4.50` | `4.01–5.27` | 0.86x |
| `bench_constant_f32` | `3.71–4.51` | `3.58–4.60` | 1.03x |
| `bench_constant` | `3.51–4.96` | `3.49–3.66` | 1.04x |
| `bench_constant_dd` | `3.37–3.63` | `3.52–3.81` | 0.96x |
| `bench_pade_eval_f32` | `2.41–4.43` | `23.49–34.89` | 0.07x |
| `bench_pade_eval` | `2.39–4.52` | `16.47–25.29` | 0.13x |

## Changes and measured gains

1. **Hardware-intrinsic 128-bit arithmetic and fast-path division (`blood/expmath/wide.blood`)**:
   - Replaced manual 32-bit half-word multiplication, carry/borrow branches, 64-iteration `w_bitlen`/`w_tz` loops, and 128-iteration bitwise `w_divmod` with Blood stdlib intrinsics (`mul_hi`, `wrapping_mul`, `carrying_add`, `borrowing_sub`, `leading_zeros`, `trailing_zeros`, `std.u64.div_rem_wide`) and a shift-normalized 128-bit division loop, with `@inline` on the small helpers.
   - Measured gains: `cf_terms` **17.54x** (`5765.2–6892.4` -> `359.1–456.8 ns`), `cf_terms_f32` **20.42x** (`3224.0–3491.6` -> `160.5–175.5 ns`), `cf_value` **4.23x**, `cf_value_f32` **4.70x**, `simplest_between` **6.06x**, `rational_within` **4.95x**, `rational_within_f32` **5.07x**, `best_rational` **3.27x**, `best_rational_f32` **3.45x**.

2. **Stack-allocated scratch buffers and zero-copy Gram-Schmidt (`blood/expmath/lll.blood`)**:
   - Replaced all heap `Vec.filled` scratch buffers in `lll_gram_schmidt`, `lll_sub_row`, `lll_reduce`, `lll_system_form`, `integer_kernel`, and `solve_integer` with fixed-size stack arrays (`[f64; 8]`, `[f64; 64]`, `[i64; 8]`, `[i64; 64]`) and removed the per-inner-iteration `vj` copy in `lll_gram_schmidt` (eliminating the baseline's `6000x` + `4000x` + `700x` heap allocations per 100 calls).
   - Measured gains: `lll_reduce` **2.64x** (`5195.8–12034` -> `2224.8–2516.2 ns`), `smith_normal_form` **2.67x**, `solve_integer` **2.68x**, `hermite_normal_form` **2.53x**, `integer_kernel` **2.19x**.

3. **Stack-allocated scratch buffers in PSLQ and identify (`blood/expmath/pslq.blood`, `blood/expmath/identify.blood`)**:
   - Replaced per-call heap `Vec.filled` buffers (`s`, `y`, `h`, `b`, and `v`) with fixed-size stack arrays (`[f64; 8]`, `[f64; 56]`, `[i64; 64]`, `[f32; 8]`, `[f32; 56]`) sliced to `[0..n]`, eliminating heap allocations per call.
   - Measured gains: `pslq` **1.54x** (`807.7–954.1` -> `512.9–551.6 ns`), `pslq_f32` **1.58x**, `find_poly` **1.51x**, `find_poly_f32` **1.58x**.

4. **Early-exit GCD and single-pass Pell/square-root CF (`blood/expmath/rational.blood`, `blood/expmath/quadratic.blood`)**:
   - Replaced the fixed 130-iteration `rat_gcd` loop with `while y != 0` and eliminated redundant `w_pow2` calls in `best_rational_core`.
   - Replaced the 33-iteration `isqrt_u64` loop with `std.u64.isqrt`, added `sqrt_cf_period` (zero-allocation period finder) and `pell_with_root` to avoid recomputing `isqrt_u64` and `sqrt_cf` twice, removed a dead `quadratic_step` call in `quadratic_cf`, and converted `check_general_n` to return `u64 fails { Error }`.
   - Measured gains: `farey_neighbors` **4.77x** (`6135.3–6327.1` -> `1193.0–1316.1 ns`), `pell_nth` **3.93x**, `pell_general_next` **3.40x**, `quadratic_cf` **3.15x**, `pell` **2.31x**, `pell_general` **2.24x**, `pell_negative` **1.62x**, `sqrt_cf` **1.39x**.

5. **Checked-arithmetic idioms and typed series dispatch (`blood/expmath/error.blood`, `blood/expmath/error_tests.blood`, `blood/expmath/pade.blood`)**:
   - Replaced manual overflow checking in `mul_add_i64` with `@inline` and `checked_mul`/`checked_add` inside `try`/`catch` (`fails { Error }`), marked cold error constructors `@cold`, and converted `check_finite`/`check_finite_f32` to `fails { Error }`.
   - Replaced `u8` magic numbers (`0`, `1`, `2`) in `pade.blood` with a typed `priv enum SeriesMethod { Reciprocal, Exp, Log }`.
   - Measured gains: `convergents` **33.42x** (`400.5–444.3` -> `12.04–14.57 ns`, driven by `@inline` `mul_add_i64` using hardware `checked_mul`/`checked_add`).

## Tried changes with no gain and clarity-related slowdowns

- **`@inline` on `check_finite` and `check_finite_f32` (`blood/expmath/error.blood`)**: tried adding `@inline` to `check_finite` and `check_finite_f32`, which gave no gain and bloated validation call sites (`bench_pade_eval` 22.98–23.77 ns, `bench_pade` 36.82–39.77 ns). Removed `@inline` from both helpers while keeping the idiomatic `fails { Error }` signature.
- **Clarity-related slowdown on `pade`, `pade_f32`, `pade_eval`, `pade_eval_f32`**: converting `check_finite`/`check_finite_f32` from `Result<(), Error>` to `() fails { Error }` and `series_core` to the `SeriesMethod` enum (both kept for idiomatic Blood clarity) shifted LLVM codegen/inlining in the full 40-benchmark binary:
  - `bench_pade`: `7.87–14.08` -> `35.68–39.57 ns` (isolated `blood bench -k pade`: `11.34 ns`)
  - `bench_pade_f32`: `8.50–17.25` -> `33.21–35.46 ns` (isolated `-k pade`: `10.78 ns`)
  - `bench_pade_eval`: `2.39–4.52` -> `16.47–25.29 ns` (isolated `-k pade`: `2.56 ns`)
  - `bench_pade_eval_f32`: `2.41–4.43` -> `23.49–34.89 ns` (isolated `-k pade`: `2.53 ns`)
- **Functions with no measurable speedup (within noise)**:
  - `constant` (`3.51–4.96` -> `3.49–3.66 ns`), `constant_f32` (`3.71–4.51` -> `3.58–4.60 ns`), `constant_dd` (`3.37–3.63` -> `3.52–3.81 ns`), `constant_dd_f32` (`3.93–4.50` -> `4.01–5.27 ns`): static constant tables; no change made.
  - `series_reciprocal` (`60.64–73.23` -> `62.98–65.84 ns`), `series_exp` (`7.76–100.6` -> `72.69–80.58 ns`), `series_log` (`55.70–80.92` -> `73.72–79.87 ns`): `SeriesMethod` enum is a clarity change; timings are within run-to-run variance.
  - `identify_linear` (`614.1–1159.9` -> `844.9–866.2 ns`) and `identify_linear_f32` (`794.9–1302.9` -> `736.2–851.8 ns`): after ranges sit inside the wide baseline ranges on the small 2-term basis; stack-array allocation removal reduced variance rather than producing a large median shift.

## Modules left unchanged

- `blood/expmath/constants.blood`: pure constant table lookups (`3–5 ns`); no optimization opportunity above measurement noise.
- `blood/expmath/contfrac.blood`: calls `wide.blood` and `mul_add_i64` in `error.blood`, which already delivered 4.2x–33.4x speedups on `cf_terms`, `cf_terms_f32`, `cf_value`, `cf_value_f32`, and `convergents` without altering `contfrac.blood`.
- `blood/expmath/float.blood` and all `blood/expmath/math_*.blood` kernels: left unchanged to preserve bit-identical IEEE 754 operation order matching Rust `libm` across all 196,287 replay rows.

## Exclusions

`blood/expmath/` defines 53 public functions (excluding `*_tests.blood` and `math_*.blood`).
The 40 benchmarks cover all 29 computational base functions listed in the `blood/README.md` table plus the 11 `_f32` variants whose base functions have dedicated plain-words sections in `blood/README.md` (`constant_f32`, `constant_dd_f32`, `cf_terms_f32`, `cf_value_f32`, `find_poly_f32`, `identify_linear_f32`, `pade_f32`, `pade_eval_f32`, `pslq_f32`, `best_rational_f32`, `rational_within_f32`).

The remaining 13 public functions are excluded:

- Excluded by the 40-function usage ranking (3 `_f32` variants with no dedicated plain-words section in `blood/README.md`; their `f64` forms are benchmarked): `series_reciprocal_f32`, `series_exp_f32`, `series_log_f32`.
- Non-computational or static-table functions (2): `constant_all` (returns a fixed 12-element enum array), `Error.display` (error text formatting).
- Low-level `Float`-trait compatibility helpers not listed in the user-page API table (8): `float_abs`, `float_abs_f32`, `float_exp`, `float_exp_f32`, `float_ln`, `float_ln_f32`, `float_from_u16`, `float_from_u16_f32`.

## Baseline profile findings that guided the changes

Baseline `blood profile --alloc` runs (on both `check.main` over 196,287 replay lines and a 100-call library-only driver) isolated the heap-allocation and trap hotspots that motivated the changes above:

- `blood/expmath/lll.blood`: `lll_gram_schmidt` allocated `vj` (`6000x`, `421.9 KiB`) and `v` (`4000x`, `281.3 KiB`) inside nested loops, and `lll_sub_row` allocated `src` (`700x`, `49.2 KiB`) per row subtraction; `lll_reduce`, `lll_system_form`, `integer_kernel`, and `solve_integer` allocated fixed-size scratch `Vec`s per call. All replaced by fixed-size stack arrays.
- `blood/expmath/pslq.blood` and `blood/expmath/identify.blood`: allocated 4–5 small scratch `Vec`s (`1.1 KiB`) per call. All replaced by fixed-size stack arrays.
- `blood/expmath/wide.blood`, `rational.blood`, and `quadratic.blood`: fixed-iteration bit-scanning (`w_bitlen`, `w_tz`), bitwise 128-bit division (`w_divmod`), fixed 130-step `rat_gcd`, fixed 33-step `isqrt_u64`, and duplicate `sqrt_cf` passes in `pell`. All replaced by hardware intrinsics, early-exit loops, or single-pass helpers.
