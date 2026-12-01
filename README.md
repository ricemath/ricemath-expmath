# ricemath-expmath

An experimental-mathematics toolkit in Rust for `f32` and `f64`, with exact integer parts: the
continued fraction of the exact value of a float, convergents and values; best rational approximations;
the periodic continued fraction of `sqrt(n)` and the Pell equation; Pade approximants; integer relations
by PSLQ; LLL reduction of small integer lattices; mathematical constants in `f32`, `f64` and
double-double; constant recognition (minimal polynomials, rational combinations of given constants).
`no_std`, no allocation (the caller gives the output slices), no unsafe code, results bit-identical on
every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 functions are implemented and validated. Release 0.1.0 is ready for the owner;
nothing is on crates.io yet. The crate keeps `publish = false`. See the
[owner release checklist](docs/release-checklist-0.1.md).

The precision is that of the type: a relation that PSLQ finds in `f64` is a candidate to about 12
digits, not a proof. Arbitrary precision (big integers, big floats) is later work.

Every function is checked against exact integer arithmetic or an mpmath oracle at 60 digits, a second
independent route (brute force, mpmath at high precision, `mpmath.pslq`, `mpmath.pade`, other series),
numpy, scipy or the Python standard library in float64, and by properties. Each float tolerance comes
from a float model of the stated operation order (`PLAN.md`, design point E12).

```rust
use ricemath_expmath::{cf_terms, convergents};

let mut t = [0_i64; 5];
assert_eq!(cf_terms(core::f64::consts::PI, &mut t), Ok((5, false)));
assert_eq!(t, [3, 7, 15, 1, 292]);
let (mut p, mut q) = ([0_i64; 5], [0_i64; 5]);
convergents(&t, &mut p, &mut q).unwrap();
assert_eq!((p[3], q[3]), (355, 113)); // the convergent 355/113
```

## Functions

The summaries and ranges below follow `spec/`. Errors are the largest float-row errors in
units of `eps * scale` from [the validation report](docs/validation-report.json), not relative
errors or units of the full fixture tolerance `k * eps * scale`. `exact` means the function
has only exact integer rows. Zero float error means agreement on these fixtures, not an
exactness guarantee for every input. The two report labels for `constant_dd` replay the same
f64 pair; that function always returns `(f64, f64)`.

| Function | What it gives | Stated range (short form) | f64 worst | f32 worst |
|---|---|---|---|---|
| `cf_terms` | Simple continued fraction of the exact float value | Finite x = 0 or 2^-62 ≤ abs(x) < 2^62; nonempty output; i64 terms | exact | exact |
| `convergents` | Convergents of continued-fraction terms | Nonempty terms; later terms ≥ 1; matching outputs; i64 results | exact | exact |
| `cf_value` | Value of continued-fraction terms | Nonempty terms; later terms ≥ 1 | 0.000e+00 | 3.886e-01 |
| `best_rational` | Nearest fraction with denominator at most max_den | Finite x = 0 or 2^-30 ≤ abs(x) < 2^30; 1 ≤ max_den ≤ 2^31 | exact | exact |
| `rational_within` | Fraction with smallest denominator within tol of x | Same x range; finite 2^-30 ≤ tol ≤ 2^30 | exact | exact |
| `sqrt_cf` | Periodic continued fraction of sqrt(n) | Every u64 n; caller supplies period buffer | exact | exact |
| `pell` | Fundamental solution of x² − n y² = 1 | Nonsquare u64 n; x and y must fit u64 | exact | exact |
| `pade` | Pade approximant [L/M] of a Taylor series | Nonempty outputs; L + M + 1 finite coefficients; M(M + 1) workspace; nonsingular system | 1.399e+03 | 1.585e+02 |
| `pade_eval` | Value of a Pade approximant at a point | Nonempty numerator and denominator; no pole or nonfinite result | 6.065e-01 | 9.426e-01 |
| `pslq` | Integer relation among input values by PSLQ | 2–8 finite values; matching output; max_coeff ≥ 1; bounded iterations | exact | exact |
| `lll_reduce` | LLL reduction (delta = 3/4) in place and swap count | 1–8 vectors of dimension 1–8; abs(entry) ≤ 2^20; independent vectors; no i64 overflow | exact | exact |
| `constant` | 12 named constants rounded to f32 or f64 | No input can fail | 0.000e+00 | 0.000e+00 |
| `constant_dd` | 12 named constants as double-double (hi, lo) | No input can fail | 0.000e+00 | 0.000e+00 |
| `find_poly` | Integer polynomial of degree d with root x, by PSLQ | Finite x; 1 ≤ d ≤ 7; matching coefficients; max_coeff ≥ 1; relation required | exact | exact |
| `identify_linear` | Rational combination of given constants, by PSLQ | Finite x and 1–7 finite basis values; matching coefficients; max_coeff ≥ 1; relation must include x | exact | exact |

PSLQ can recover a candidate relation between logarithms:

```rust
use ricemath_expmath::{Float, pslq};

let x = [<f64 as Float>::ln(2.0), <f64 as Float>::ln(3.0), <f64 as Float>::ln(6.0)];
let mut relation = [0_i64; 3];
pslq(&x, 10, 100, &mut relation).unwrap();
assert_eq!(relation, [1, 1, -1]); // ln(2) + ln(3) = ln(6)
```

A float relation is a candidate at the precision of the inputs, not a proof.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
