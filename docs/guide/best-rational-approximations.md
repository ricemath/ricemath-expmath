# Find rational approximations with a denominator bound or tolerance

Find a rational approximation `p/q` to a dimensionless `f32` or `f64` with
`best_rational` for the nearest fraction under a denominator bound, or
`rational_within` for the smallest denominator within an absolute tolerance.
Both methods use continued fractions of the exact stored float.

## Approximate a value and print the fractions

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_expmath::{Float, best_rational, rational_within};
use std::io::Write as _;

let x = core::f64::consts::PI; // Dimensionless input.
let max_den = 1000_u32; // Denominator bound, not a physical unit.
let tol = 0.001_f64; // Absolute, dimensionless tolerance.
let (p, q) = best_rational(x, max_den)?;
let (r, s) = rational_within(x, tol)?;
assert!((1..=max_den).contains(&q));
assert!((f64::from_i64(r) / f64::from(s) - x).abs() <= tol);
writeln!(
    std::io::stdout(),
    "nearest={p}/{q}, within tolerance={r}/{s}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose inputs

| Input | Unit | Valid range | Outside it |
|---|---|---|---|
| `x` | Dimensionless | Finite; zero or `2^-30 ≤ abs(x) < 2^30` | Nonfinite: `InvalidInput`; range: `NoValue` |
| `max_den` | Dimensionless integer bound | `1..=2^31` | `InvalidInput` |
| `tol` | Dimensionless absolute error | Finite; `2^-30 ≤ tol ≤ 2^30` | `InvalidInput` |

The numerator is `i64` and the positive denominator is `u32`. The
[spec](../../spec/rational.yaml) defines ties: `best_rational` prefers the smaller
denominator, then the smaller numerator. `rational_within` uses the closed interval
`[x - tol, x + tol]`; when denominator 1 works, it picks the nearest integer,
with ties going to the smaller integer.

## Handle errors

Use `?` to return errors to the caller, or match `Error::InvalidInput { .. }`
and correct the bound, tolerance or nonfinite value. `Error::NoValue { .. }`
means `x` is outside the exact arithmetic range. Rescale a physical ratio only
if the transformed approximation answers your original question. Include a
fallback match arm because `Error` is non-exhaustive.

## Check accuracy and avoid pitfalls

Both functions return exact integer fractions of the supplied float's problem.
The [validation report](../validation-report.json) records `worst = 0` for both
functions under both labels: 37 rows for `best_rational` and 31 for
`rational_within`, including 5 and 7 error rows respectively. This validates
those cases, rather than giving an error bound for every approximated real number.

An `f32` rounds `x` and `tol` before the call; use `f64` when that rounding matters.
Tolerance is absolute, not relative or a percentage. For measurements with units,
form a dimensionless ratio first and convert the tolerance consistently.
Zero is accepted even though other magnitudes below `2^-30` are rejected.

## Related

- [Expand continued fractions and compute convergents](continued-fractions-and-convergents.md).
- [`cf_value` and the public function index](../../README.md#find-a-function).
