# ricemath-expmath

An experimental-mathematics toolkit in Rust for `f32` and `f64`, with exact integer parts: the
continued fraction of the exact value of a float, convergents and values; best rational approximations;
the periodic continued fraction of `sqrt(n)` and the Pell equation; Pade approximants; integer relations
by PSLQ; LLL reduction of small integer lattices; mathematical constants in `f32`, `f64` and
double-double; constant recognition (minimal polynomials, rational combinations of given constants).
`no_std`, no allocation (the caller gives the output slices), no unsafe code, results bit-identical on
every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (the `Float` trait, the error type), the continued-fraction
module, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes the
other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
