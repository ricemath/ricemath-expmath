# ricemath-expmath

Compute continued fractions, rational approximations, Pell equation solutions, Padé approximants, PSLQ integer relations and LLL lattice reductions in Rust for engineering and scientific calculations.

A pure Go port of every function is in `go/` (package `expmath`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

A pure Perl port is in `perl/` (not on CPAN); see [docs/perl.md](docs/perl.md).

## What you can compute

- [Expand continued fractions and compute convergents](docs/guide/continued-fractions-and-convergents.md) of the exact binary float value.
- [Find rational approximations](docs/guide/best-rational-approximations.md) with a denominator bound or an absolute tolerance.
- [Compute square-root periods and solve the Pell equation](docs/guide/square-root-periods-and-pell-equation.md) with exact integer arithmetic.
- [Build and evaluate Padé approximants](docs/guide/pade-approximants-from-series.md) from Taylor coefficients.
- [Find integer relations with PSLQ](docs/guide/pslq-integer-relations.md), the Ferguson–Bailey–Arno algorithm.
- [Reduce small lattice bases with LLL](docs/guide/lll-lattice-basis-reduction.md), the Lenstra–Lenstra–Lovász algorithm.
- [Retrieve mathematical constants and double-double pairs](docs/guide/mathematical-constants-double-double.md).
- [Recognize polynomial and linear relations](docs/guide/recognize-constants-with-pslq.md) using caller-supplied values.

Use the [guide index and question map](docs/guide/index.md) to choose a function.
The [function specifications](spec/) record the implemented methods and limits.

## Install and compute continued-fraction convergents

Release 0.1.0 is ready for the owner but has not been published to crates.io.
For now, add a local checkout to your Cargo dependencies, replacing the path below:

```toml
[dependencies]
ricemath-expmath = { version = "0.1.0", path = "path/to/ricemath-expmath-rust" }
```

This example computes the first convergents of the stored `f64` value of π.
The final pair is the rational approximation 355/113. Run the block inside a function
returning `Result<(), ricemath_expmath::Error>`:

```rust
use ricemath_expmath::{Error, cf_terms, convergents};

let x = core::f64::consts::PI;
let mut terms = [0_i64; 4];
assert_eq!(cf_terms(x, &mut terms)?, (4, false));
let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
convergents(&terms, &mut p, &mut q)?;
assert_eq!(p, [3, 22, 333, 355]);
assert_eq!(q, [1, 7, 106, 113]);
Ok::<(), Error>(())
```

## Find a function

Every free function re-exported by [the crate root](src/lib.rs) is listed below.
All mathematical inputs and outputs are dimensionless; lengths, iteration counts and
swap counts are counts. Output slices are supplied by the caller.

| Function | Returns or writes (dimensionless unless a count) | Main inputs (dimensionless unless a count) | Note |
|---|---|---|---|
| `cf_terms` | `(count, complete)`; writes `i64` continued-fraction terms | Float `x`, output slice | Expands the exact float value; a short buffer gives a prefix. |
| `convergents` | `()`; writes `i64` numerator and denominator arrays | Integer terms, matching output slices | Later terms must be positive; arithmetic is checked. |
| `cf_value` | Float value of the continued fraction | Integer terms | Evaluates backward from the last term. |
| `best_rational` | `(i64 numerator, u32 denominator)` | Float `x`, denominator bound `max_den` | Nearest fraction; ties prefer smaller denominator, then numerator. |
| `rational_within` | `(i64 numerator, u32 denominator)` | Float `x`, absolute tolerance `tol` | Smallest denominator within the closed tolerance interval. |
| `sqrt_cf` | `(u64 integer_part, period_count)`; writes `u64` period terms | `u64 n`, output slice | Accepts every `u64`; squares have period zero. |
| `pell` | Fundamental positive `(u64 x, u64 y)` | Nonsquare `u64 n` | Solves `x² − n y² = 1`; reports overflow. |
| `pade` | `()`; writes float numerator and denominator coefficients | Taylor coefficients `c`, output and work slices | Increasing powers; denominator constant is 1. |
| `pade_eval` | Float rational-function value | Numerator and denominator coefficients, float `x` | Horner evaluation; a zero denominator gives an error. |
| `pslq` | Iteration count; writes primitive `i64` relation coefficients | Float vector `x`, `max_coeff`, iteration limit, output slice | First nonzero coefficient is positive; candidate relation only. |
| `lll_reduce` | Swap count; reduces the `i64` basis in place | Row-major basis, dimension count `dim` | LLL with δ = 3/4 and `f64` Gram–Schmidt. |
| `constant` | Named constant as `f32` or `f64` | `Constant` enum variant | Twelve constants; nearest value in the selected type. |
| `constant_dd` | `(f64 hi, f64 lo)` | `Constant` enum variant | Double-double pair: `hi` plus rounded residual `lo`. |
| `find_poly` | `()`; writes `i64` polynomial coefficients | Float `x`, coefficient and iteration bounds, output slice | PSLQ on powers of `x`; increasing powers, last nonzero coefficient positive. |
| `identify_linear` | `()`; writes `i64` linear-relation coefficients | Float `x`, basis constants, coefficient and iteration bounds, output slice | `c₀ x + Σ cᵢ basisᵢ = 0`, with `c₀ > 0`; candidate only. |

## Handle errors and choose a float type

Fallible functions return `Result<_, Error>`. The root `Error` enum is non-exhaustive
and implements `Display` and `core::error::Error`.
`InvalidInput { name, reason }` identifies the first invalid argument in the module's
check order. `NoValue { reason }` means valid inputs did not yield a representable result.

| Functions | `InvalidInput` | `NoValue` |
|---|---|---|
| `cf_terms`, `convergents`, `cf_value` | Nonfinite `x`, empty or mismatched slices, later terms below 1 | `cf_terms` outside its exact range; integer overflow; nonfinite evaluation |
| `best_rational`, `rational_within` | Nonfinite floats, denominator bound or tolerance outside its allowed range | `x` outside the exact range |
| `pell` | Perfect-square `n`, including zero | Solution or intermediate integer overflow |
| `pade`, `pade_eval` | Empty or nonfinite required coefficients, insufficient workspace, nonfinite evaluation point | Singular system, zero evaluation denominator, nonfinite output |
| `pslq`, `find_poly`, `identify_linear` | Invalid vector or output lengths, nonfinite inputs or powers, `max_coeff < 1` | No relation within bounds, arithmetic overflow, unusable numerical state; linear relation excludes `x` |
| `lll_reduce` | Invalid dimension, basis length or entry magnitude | Dependent basis or checked arithmetic failure |

`sqrt_cf`, `constant` and `constant_dd` return directly and have no error cases.
For `cf_terms`, `x` must be zero or satisfy `2^-62 ≤ |x| < 2^62`.
For rational approximation, `x` must be zero or satisfy `2^-30 ≤ |x| < 2^30`;
`1 ≤ max_den ≤ 2^31` and `2^-30 ≤ tol ≤ 2^30`.
PSLQ takes 2–8 values; polynomial degree is 1–7; linear recognition takes 1–7 basis values.
LLL takes 1–8 vectors of dimension 1–8 with input magnitudes at most `2^20`.
For Padé degrees `L` and `M`, supply at least `L + M + 1` series coefficients
and `M * (M + 1)` workspace entries. See [specifications](spec/) for the full input rules.

Float functions use the sealed root `Float` trait, implemented for `f32` and `f64`.
Choose the type with a typed input or a type parameter such as `constant::<f32>`.
`constant_dd` always returns two `f64` values. PSLQ and recognition results are
candidates at the input precision, not proofs or guarantees of a minimal polynomial.

To use `no_std`, set `default-features = false` on the dependency.
The crate allocates nothing and uses caller output and work slices.
Transcendental operations go through `libm` via `Float`.

## Check accuracy and validation

The [validation report](docs/validation-report.json) records 1,235 f64-labelled rows and 1,103 f32-labelled rows, including 71 error rows and 101 route X rows per label.
Rows count scalar results, not independent cases; both `constant_dd` labels replay the same f64 pairs, and integer-only functions are replayed under both labels.
Route O uses exact Python arithmetic or mpmath at 60 digits; route S checks independently by brute force, other formulas or independent calculations.
Route X compares with numpy/scipy float64 or Python fractions where applicable; route P tests identities, round trips and residuals in Rust.
Float bounds are row-specific `k * eps * scale`; report `worst` is error in units of `eps * scale`, with the largest recorded values in `pade` (1.399e3 for f64, 1.585e2 for f32).
Integer fixture results are exact; zero measured float error means agreement on those fixtures. These checks do not measure speed or arbitrary-precision behavior; see [the validation plan](PLAN.md).

## C library

The C library `capi/` exposes the 15 functions listed in [docs/c-api.md](docs/c-api.md) to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
The C library is not published.

## JavaScript and WebAssembly

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

The private JavaScript wrapper loads the local WebAssembly module and provides f64 and f32 calls from Node or a browser.
The packages are not published; see [docs/wasm.md](docs/wasm.md) for build instructions, usage rules and a checked Node example.

## Python

The package `python/pyrmexpmath/` calls the C library with `ctypes` and the Python standard library only.
It gives the same bits and error fields as the Rust core.
The PyPI package is `pyrmexpmath`: platform wheels with the C library inside (`pip install pyrmexpmath`).
See [docs/python.md](docs/python.md) for setup, the API table and a checked example.

- MATLAB/Octave functions call the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
## Citations and licence

The [specifications](spec/) record these method citations with `read: none` and
`locator: missing`; they identify the mathematics without claiming source text was read:

- Ferguson, H. R. P., Bailey, D. H. and Arno, S., *Analysis of PSLQ, an integer relation finding algorithm* (1999).
- Lenstra, A. K., Lenstra, H. W. and Lovász, L., the LLL paper (1982).
- Bailey, D. H. and Borwein, J. M., papers on experimental mathematics named by the plan; no specific locator recorded.
- Baker, G. A. and Graves-Morris, P., *Padé Approximants*.
- Number theory textbooks for continued fractions and the Pell equation, and textbook definitions of the constants; no specific titles or locators recorded.

The specs also record `read: none` for mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1
and Python fractions: packages were called for reference values, and their source was not read.
The [provenance record](PROVENANCE.md) and [notice](NOTICE) describe their roles and licences.

Licence: **MIT OR Apache-2.0**, as declared in Cargo.toml.
