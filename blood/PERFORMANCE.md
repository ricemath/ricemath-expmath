# Blood performance and benchmark baseline

Developer notes for benchmarking and profiling `ricemath_expmath` under `blood/`.
All measurements below are from the unchanged library before optimization work.

## Environment

- Compiler: `blood 0.0.25 (store vintage #e480e909)`
- Operating system: Linux 7.0.0 (`#44-Ubuntu SMP PREEMPT_DYNAMIC`, GNU/Linux)
- Processor architecture: `x86_64` (Intel Xeon E5-2699 v4 @ 2.20 GHz, 1.2–3.6 GHz scaling)
- Line samples (`blood profile --lines`): not available in this environment because the kernel setting `perf_event_paranoid` is `4` and cannot be changed. Baseline hotspot analysis uses three `blood bench` runs, `blood profile --alloc` (on both the replay program `check.main` and a library-only driver), and code reading.

## Baseline coverage

- Replay comparison: `196287` compared lines (`examples/blood_table.rs` vs `blood/check/`)
- Blood unit tests: `145` declared, `145` executed, `145` passed (`0` failed, `0` skipped, `0` refused)
- `Not in this language` entries in `blood/README.md`: `11` (`batch_kernel`, `pade_eval_batch`, `pade_eval_batch_ratio`, `series_reciprocal_batch`, `cf_terms_ratio`, `best_rational_ratio`, `rational_within_ratio`, `pade_eval_ratio`, `find_poly_ratio`, `identify_linear_ratio`, `pslq_ratio`)
- Benchmarks in `blood/bench/bench.blood`: `40` public computational functions (fixed inputs taken from `examples/blood_table.rs`)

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
)
```

For dependent optimization work on the same machine, compare against the saved baseline and save the new measurements in the same work copy (never commit `.blood/bench/*.jsonl`):

```sh
(
    cd target/blood/work
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood bench --compare before
    nice -n 10 blood bench --save after
)
```

The Blood gate step (`tools/gate.d/50-blood.sh`) compiles `blood/bench/` with `blood check` and lints it with `blood lint`. It never executes `blood bench` and imposes no timing threshold.

## Baseline (`before`) measurements

Measured on the unchanged library across three consecutive `blood bench` runs (`-O3`, peak RSS `2.1–2.3 MiB`). Because CPU frequency scaling and shared host load introduce run-to-run variance above 10 % on most benchmarks, entries whose runs differ by more than 10 % report the `min–max` range instead of a single number.

| Benchmark | Reported baseline (ns/iter) | Run 1 | Run 2 | Run 3 |
| --- | --- | ---: | ---: | ---: |
| `bench_farey_neighbors` | `4716.6–7046.5` | 6541.0 | 7046.5 | 4716.6 |
| `bench_lll_reduce` | `4084.9–6347.8` | 4084.9 | 6347.8 | 6339.4 |
| `bench_cf_terms` | `3137.0–6210.4` | 3137.0 | 6210.4 | 4009.2 |
| `bench_rational_within_f32` | `3191.8–5010.0` | 3191.8 | 5010.0 | 3252.4 |
| `bench_rational_within` | `2941.9–4024.1` | 2965.5 | 4024.1 | 2941.9 |
| `bench_pell_general` | `1718.9–3412.3` | 1718.9 | 3412.3 | 3263.6 |
| `bench_best_rational_f32` | `2574.6` | 2574.6 | 2599.2 | 2573.2 |
| `bench_cf_terms_f32` | `1848.8–2582.8` | 1848.8 | 2582.8 | 2054.4 |
| `bench_best_rational` | `1631.4–2486.7` | 1631.4 | 2486.7 | 2040.8 |
| `bench_simplest_between` | `1582.2–2295.3` | 2295.3 | 1582.2 | 2285.5 |
| `bench_pell_nth` | `780.3–1501.0` | 1501.0 | 780.3 | 1221.1 |
| `bench_pell` | `893.2–1291.8` | 1291.8 | 893.2 | 943.8 |
| `bench_identify_linear` | `569.5–1194.4` | 569.5 | 747.3 | 1194.4 |
| `bench_pell_negative` | `685.1–1171.7` | 1171.7 | 685.1 | 871.4 |
| `bench_identify_linear_f32` | `546.9–1121.7` | 546.9 | 564.1 | 1121.7 |
| `bench_find_poly` | `618.5–1040.9` | 624.9 | 618.5 | 1040.9 |
| `bench_hermite_normal_form` | `471.6–906.1` | 471.6 | 906.1 | 681.0 |
| `bench_integer_kernel` | `588.6–884.1` | 666.4 | 588.6 | 884.1 |
| `bench_find_poly_f32` | `623.8–849.0` | 623.8 | 844.5 | 849.0 |
| `bench_pell_general_next` | `609.5–767.0` | 634.5 | 609.5 | 767.0 |
| `bench_pslq_f32` | `427.4–670.8` | 670.8 | 427.4 | 530.6 |
| `bench_pslq` | `438.0–617.8` | 438.0 | 617.8 | 497.1 |
| `bench_solve_integer` | `463.2–616.1` | 463.2 | 615.6 | 616.1 |
| `bench_sqrt_cf` | `245.7–384.5` | 245.7 | 261.5 | 384.5 |
| `bench_convergents` | `253.9–360.4` | 253.9 | 254.0 | 360.4 |
| `bench_cf_value` | `123.2–332.5` | 123.2 | 193.9 | 332.5 |
| `bench_smith_normal_form` | `197.3–306.0` | 306.0 | 197.5 | 197.3 |
| `bench_cf_value_f32` | `193.8–233.4` | 193.8 | 233.4 | 196.2 |
| `bench_quadratic_cf` | `61.24–126.5` | 61.24 | 112.4 | 126.5 |
| `bench_series_log` | `41.01–62.07` | 41.01 | 62.07 | 49.95 |
| `bench_series_exp` | `13.18–53.11` | 13.18 | 43.25 | 53.11 |
| `bench_series_reciprocal` | `22.81–49.02` | 22.81 | 48.99 | 49.02 |
| `bench_pade` | `6.08–12.17` | 6.55 | 6.08 | 12.17 |
| `bench_pade_f32` | `6.46–10.95` | 6.46 | 6.72 | 10.95 |
| `bench_constant_dd_f32` | `2.48–5.28` | 2.48 | 5.28 | 5.27 |
| `bench_constant_dd` | `1.98–5.13` | 1.98 | 5.13 | 4.09 |
| `bench_pade_eval_f32` | `2.61–3.62` | 2.61 | 3.62 | 3.43 |
| `bench_pade_eval` | `3.42` | 3.42 | 3.42 | 3.41 |
| `bench_constant` | `1.85–3.37` | 1.85 | 2.77 | 3.37 |
| `bench_constant_f32` | `2.01–2.78` | 2.01 | 2.78 | 2.06 |

## Exclusions

`blood/expmath/` defines 53 public functions (excluding `*_tests.blood` and `math_*.blood`).
The 40 benchmarks cover all 29 computational base functions listed in the `blood/README.md` table plus the 11 `_f32` variants whose base functions have dedicated plain-words sections in `blood/README.md` (`constant_f32`, `constant_dd_f32`, `cf_terms_f32`, `cf_value_f32`, `find_poly_f32`, `identify_linear_f32`, `pade_f32`, `pade_eval_f32`, `pslq_f32`, `best_rational_f32`, `rational_within_f32`).

The remaining 13 public functions are excluded:

- Excluded by the 40-function usage ranking (3 `_f32` variants with no dedicated plain-words section in `blood/README.md`; their `f64` forms are benchmarked): `series_reciprocal_f32`, `series_exp_f32`, `series_log_f32`.
- Non-computational or static-table functions (2): `constant_all` (returns a fixed 12-element enum array), `Error.display` (error text formatting).
- Low-level `Float`-trait compatibility helpers not listed in the user-page API table (8): `float_abs`, `float_abs_f32`, `float_exp`, `float_exp_f32`, `float_ln`, `float_ln_f32`, `float_from_u16`, `float_from_u16_f32`.

## Profile findings and hotspots

### 1. Allocation profile (`blood profile --alloc`)

Running `blood profile check.main --alloc -- ../table.tsv` (196,287 replay lines; 131.06 ms median wall time; 402.1K total allocs, mostly TSV line splitting in `check.main`) and a library-only driver (`100` calls each to the 12 slowest computational functions; 3.70 ms median wall time; 11.9K total allocs, 1.1 MiB, 0 buffer copies) isolated the exact heap-allocation sites inside `ricemath_expmath`:

1. **`blood/expmath/lll.blood` (`lll_gram_schmidt`, `lll_sub_row`, `lll_reduce`, `lll_system_form`, `integer_kernel`, `solve_integer`)** — largest allocation hotspot in the library:
   - `lll_gram_schmidt` line 38 (`let vj: Vec<f64> = Vec.filled(8, 0.0f64)`): `6000x` (`421.9 KiB`) in 100 calls (`2341x` in replay) — allocates inside the nested `0..n` / `0..i` loop on every Gram-Schmidt recomputation.
   - `lll_gram_schmidt` line 35 (`let v: Vec<f64> = Vec.filled(8, 0.0f64)`): `4000x` (`281.3 KiB`) in 100 calls (`916x` in replay) — allocates inside the `0..n` loop.
   - `lll_sub_row` line 61 (`let src: Vec<i64> = Vec.filled(8, 0)`): `700x` (`49.2 KiB`) in 100 calls — allocates on every row subtraction.
   - `lll_reduce` lines 96–98 (`mu`, `bb`, `gv`), `lll_system_form` line 354, `integer_kernel` line 372, `solve_integer` lines 389 & 392: fixed-size scratch buffers (`<= 64` elements) allocated on the heap per call instead of fixed-size stack arrays or caller-reused buffers.
2. **`blood/expmath/pslq.blood` (`pslq`, `pslq_f32`)**:
   - `pslq` lines 142, 151, 152, 153 (`s`, `y`, `h`, `b` Vecs of 8, 8, 56, 64 elements) and the corresponding `pslq_f32` sites allocate `4` heap buffers (`1.1 KiB` total) on every call to `pslq`, `find_poly`, and `identify_linear`.

### 2. Static trap findings (`blood profile --alloc`)

- `ricemath_expmath.lll_gram_schmidt`: 22–26 `__blood_trap_bounds` loop checks, 28–49 spills, 2651–3092 B code size.
- `ricemath_expmath.lll_system_form`: 22 `__blood_trap_bounds` loop checks.
- `ricemath_expmath.smith_normal_form`: 18 `__blood_trap_bounds` loop checks.
- `ricemath_expmath.hermite_normal_form`: 15 `__blood_trap_bounds` loop checks.
- `ricemath_expmath.pell`: 16 `__blood_trap_integer_overflow` loop checks.

### 3. Code-reading hotspots (wide arithmetic and fixed-iteration loops)

- **`blood/expmath/wide.blood` (used by `farey_neighbors`, `cf_terms`, `best_rational`, `rational_within`, `simplest_between`, `pell*`)**:
  - `w_bitlen` and `w_tz` always iterate all 64 steps (`for _i in 0..64`) without early exit or intrinsic bit-count operations; `w_divmod` performs bit-by-bit 128-bit long division, dominating `farey_neighbors` (`4.7–7.0 µs`), `cf_terms` (`3.1–6.2 µs`), `rational_within` (`2.9–5.0 µs`), `best_rational` (`1.6–2.6 µs`), and `simplest_between` (`1.6–2.3 µs`).
- **`blood/expmath/rational.blood`**:
  - `rat_gcd` runs a fixed `for _i in 0..130` loop even after `y == 0` instead of stopping when `y == 0`.
- **`blood/expmath/quadratic.blood`**:
  - `isqrt_u64` runs a fixed `for _i in 0..33` loop without early exit; `pell` invokes `isqrt_u64` three times (`pell`, `sqrt_cf`, `pell_convergent`) and runs the full square-root continued-fraction expansion twice (once in `sqrt_cf` for the period length, then again in `pell_convergent`).
