# PLAN: ricemath-expmath

Status 2026-12-01: all rows of release 0.1 are done; release 0.1.0 is ready for the owner.
The owner publishes. Nothing is published; `publish = false` remains in place. Plan source: the owner's
`ricemathplan` directory (domains/disc-discrete-esoteric.md row DISC-2; 08-owner-decisions.md;
07-investigations.md R4-5; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate (the risk note of DISC-2)

The plan row says: "needs D1 bigint/bigfloat" (`rug` and `malachite` are LGPL: no; R4-5 open). The crate
is still worth it as the fixed-precision slice: `no_std` and no allocation (microcontrollers,
WebAssembly, C and Python bindings, now in the tree), `f32` and `f64` through one trait, exact `i64`/`i128`
integer parts (continued fractions, Pell, LLL of small lattices) that need no bigint, and generated
fixtures with a provenance record. The parts that need big numbers wait for R4-5 (see "Later").

## Scope of release 0.1

Adjustments to the plan row DISC-2 (2026-12-01, the seed's recommendation; the owner may change them):

1. **No big numbers in 0.1.** The owner rule for seeds is `libm` as the only dependency; the bigint
   choice (R4-5: `dashu` or `num-bigint`) is open. Every function works in `f32`/`f64` and in `i64`/`i128`.
   Exact parts are exact within stated ranges and give `NoValue` outside them.
2. **PSLQ in the float type, LLL in `i64` with an `f64` Gram-Schmidt.** PSLQ finds relations to about
   `2^-39` (f64) or `2^-17` (f32) of `|x|`: candidates, not proofs. LLL takes up to 8 vectors of up to 8
   entries with `|entry| <= 2^20`. Multi-precision PSLQ and exact (bigint) LLL are later (deferred D6).
3. **Constant recognition** is `find_poly` (the integer polynomial of a given degree) and
   `identify_linear` (a rational combination of caller constants), both on PSLQ. A search over formula
   families like mpmath `identify` or an inverse symbolic calculator table is later.
4. **High-precision constants** are 12 constants in `f32`, `f64` and double-double (about 106 bits). Big-float
   constants are later (D3).
5. Continued fractions, best rational approximations, `sqrt(n)` periods and Pell, and Pade approximants
   (from a caller series, in the float type) are complete in 0.1.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation (the caller gives output and work slices;
fixed stack arrays of size 8 inside PSLQ, LLL and identify); no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate; dependency `libm` only, no dev-dependency; lint
standard v1 (`tools/lint/`, section 4 of `AGENTS.md`). The data: none (no table of a third party; the
constants are computed by mpmath from their definitions).

Later, not in 0.1: big integers and big floats after R4-5 (then multi-precision PSLQ, exact LLL, BKZ,
big-float constants, generalized continued fractions of functions), an `identify` with formula families,
Pade from a function by automatic Taylor coefficients, the platform matrix of the owner decision of
2026-11-28, and the publication of any package.

Present since the first scope text (acknowledged, not deferred): the small integer matrix functions
(`hermite_normal_form`, `smith_normal_form`, `integer_kernel`, `solve_integer` in `lll`), the Pade series
helpers, the extra Pell and Farey functions, and the bindings in `capi/`, `python/`, `go/`, `wasm/`,
`excel/`, `matlab/` and `perl/`. These are in the tree; none is published (`publish = false`).

## Design points

| # | Point |
|---|---|
| E1 | A sealed trait `Float` (`src/float.rs`), for `f32` and `f64` only, with the constants, `From<u16>`, `from_f64` (rounds to the type), `to_f64`, `from_i64` (one rounding), `round_to_i64` (halfway away from 0, `None` out of range), `floor`, and the operations of `libm`. |
| E2 | Units do not occur. Integer results are `i64` (`u64` or `u32` where the sign is fixed); counts are `usize` or `u32`. |
| E3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` and `NoValue { reason }`. Inputs are checked first, in the order of each module doc; helpers `crate::error::{invalid, no_value, check_finite, mul_add_i64}`. `NoValue`: an integer result outside its type, an input outside the exact range of a method, a singular Pade system, no relation within the bounds. On an error after the checks an output slice holds an unspecified state. |
| E4 | Each function is a free function of one public module per row. Every function name is unique in the crate. The root re-exports the main functions listed in `src/lib.rs`; the matrix, series and extra Pell and Farey functions are reached through their module path. |
| E5 | `contfrac` (seed): the exact value `x = p / 2^s` of a float (`binary_fraction`, crate-internal), the Euclid algorithm in `i128`; range `x = 0` or `2^-62 <= |x| < 2^62`; terms and convergents in `i64` (`NoValue` beyond). |
| E6 | `rational`: exact `i128` arithmetic on `x = m / 2^s` for `2^-30 <= |x| < 2^30`; best approximation by the last convergent or the largest semiconvergent (tie: smaller `q`, then smaller `p`); the simplest fraction of `[x - tol, x + tol]` for `tol` in `[2^-30, 2^30]`. |
| E7 | `quadratic`: the `m, d, a` recurrence in `u128`; Pell from the convergent at the end of the period (twice when it is odd), `NoValue` above `u64`. |
| E8 | `pade`: the `M x M` system in a caller work slice, Gauss elimination with partial pivoting in a stated order; Horner evaluation. |
| E9 | `pslq`: the stated PSLQ (n <= 8) with `gamma = sqrt(4/3)`, the stated reduction, rotation, relation test and norm bound; sign rule: first nonzero entry positive; a zero input gives its unit vector. |
| E10 | `lll`: textbook LLL with `delta = 3/4`, full Gram-Schmidt in `f64` recomputed after each change, `Float::round_to_i64`; the fixtures hold only cases where each decision is at least `1e-9` from a tie, so the decisions equal those of exact arithmetic. |
| E11 | `identify`: PSLQ on `[1, x, ..., x^d]` (powers by repeated products) and on `[x, b_1, ..., b_k]`; sign rules: last nonzero coefficient positive (polynomial), `c_0 > 0` (linear; `NoValue` when `c_0 = 0`). |
| E12 | Accuracy. Integer rows are exact. A float row holds its bound `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`); the scale of a row is in the fixture header (`|o|`, or the largest `|o|` of the numerator or denominator vector of a Pade case). `k` is the smallest power of two at least 4 times the largest error of a float model of the stated operations over the case (numpy scalars with one rounding per operation), and at least 16. A row with scale 0 must give `o` with the same bits. For PSLQ, identify and LLL the float model selects the cases: each case is in the fixtures only when the model of the stated method gives the route O result. |
| E13 | Fixtures: `tests/fixtures/cases.tsv` (f64) and `cases_f32.tsv` (f32), columns `function case args index error o scale k x`; float inputs of the f32 file are f32 values. Integer functions (`convergents`, `sqrt_cf`, `pell`, `lll_reduce`, `constant_dd`) have the same rows in both files. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. The methods are written from the
mathematics. The specs cite the PSLQ paper (1999), the LLL paper (1982), the papers of Bailey and Borwein,
the Pade book of Baker and Graves-Morris and the textbooks of continued fractions, all with `read: none`
and no locator. No code of mpmath, PARI/GP, fplll or another package was read or copied
(`PROVENANCE.md`). mpmath, numpy and scipy were called for values only.

| Route | What | Where |
|---|---|---|
| O | Exact Python integers and fractions (continued fractions, convergents, rational approximations, `sqrt(n)` periods, Pell, LLL in Fractions, the constructed PSLQ relations checked at 60 digits); mpmath at 60 digits (`cf_value`, Pade by `lu_solve`, constants) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent calculation: floor and reciprocal in mpmath at 3000 or 4000 bits; backward Fraction values; brute force over all denominators and Pell `y`; `mpmath.pade`; `mpmath.pslq` at 60 digits; the LLL reduction conditions and the Gram determinant; other series for each constant. The generator stops when O and S differ | the generator only |
| X | numpy float64 (`p_n / q_n`, `polyval`), `scipy.interpolate.pade`, `Fraction.limit_denominator`; for integer rows the generator compares and the rows hold no `x` | the `x` column |
| P | Properties in the test files: round trips, determinant identities, prefixes, residuals, symmetry, scaling | the test files |

Hard cases in the fixtures: the ends of the exact ranges (`2^-62`, `2^62`, `1 + 2^-52`, `1e-18`), terms
and convergents at the edge of `i64` (Fibonacci overflow), ties of the best approximation (`0.5` with
`max_den = 1`, `-1.5`) and of the interval rule, `sqrt(2^64 - 1)` and Pell for `n = 2^62 + 1` (x =
`2^63 + 1`), Pell overflow (`n = 661`, `991`), the Pade `[6/6]` of `exp` (the largest float error, about
1400 `eps` in f64) and a singular system (`cos` `[1/1]`), PSLQ without a relation and with a zero entry,
`max_iter = 0`, an LLL basis with `2^20` entries and a dependent basis, a linear relation without `x`.

Not measured: whether PSLQ code that does NOT keep the stated order takes the same decisions on every
case (the fixtures hold the result of the stated order; a different order changes rounding and can
change the iteration path, rarely the relation). The f32 file holds only the PSLQ and identify cases
that the f32 model resolves.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tools/` or `tests/common/`. The tolerances are
set from the float model of the stated operation order, not from the code of the row. If a row cannot meet
a tolerance or a relation with the method of its stub doc, the author does not change the fixture and
writes in the commit message: the function, the fixture rows (case, index), the largest measured error in
units of the fixture bound (or the relation found), and the operation order used. The owner then decides
on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `contfrac`, oracle, fixtures, stubs, specs, gate, lint standard v1 | - |
| BEST-RATIONAL-APPROXIMATION | `rational`: 2 functions | - |
| SQRT-PERIOD-AND-PELL | `quadratic`: 2 functions | - |
| PADE-APPROXIMANTS | `pade`: 2 functions | - |
| PSLQ-INTEGER-RELATIONS | `pslq`: 1 function | - |
| LLL-LATTICE-REDUCTION | `lll`: 1 function | - |
| CONSTANTS-DOUBLE-DOUBLE | `constants`: the enum `Constant` and 2 functions | - |
| IDENTIFY-POLY-AND-LINEAR | `identify`: 2 functions on PSLQ | PSLQ-INTEGER-RELATIONS |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all seven rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for 15 functions (f64 and f32 where generic), stateless error codes, error details, generated header, C smoke test, no_std builds, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module, private JavaScript wrapper, types check, fixture replay and checked Node example in docs/wasm.md | C library rows |
| PYTHON-1 to -4 | Python package `python/` (ctypes over the C library), fixture replay with equal bits, thread test, docs/python.md with a checked example | C library rows |

Each function row edits only its own module file and spec file and creates its own test file (disjoint
files), so the six parallel rows run without conflicts. A row may call the seed modules (`contfrac`, the
helpers of `error` and `float`); only the identify row calls another row's module (`pslq`), and it
depends on that row.

## Not measured or not done in the seed

- The float tolerances come from a float model of the stated operation order; a different order gives a
  different rounding, which the factor 4 of `k` may not cover in the ill-conditioned Pade cases.
- Speed is not measured.
- No comparison with PARI/GP, fplll or another package (denied or not installed).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
