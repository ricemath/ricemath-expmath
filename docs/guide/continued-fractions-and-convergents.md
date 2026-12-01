# Expand continued fractions and compute convergents

Compute the simple continued fraction and rational convergents of a dimensionless
`f32` or `f64` with `cf_terms` and `convergents`. The Euclid algorithm expands the
exact stored binary value. Use `cf_value` to evaluate a list of terms.

## Expand a value and print its convergents

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_expmath::{cf_terms, cf_value, convergents};
use std::io::Write as _;

let x = -2.75_f64; // Dimensionless; exactly representable in binary.
let mut terms = [0_i64; 2];
let (count, complete) = cf_terms(x, &mut terms)?;
assert_eq!((count, complete), (2, true));
assert_eq!(terms, [-3, 4]);
let (mut p, mut q) = ([0_i64; 2], [0_i64; 2]);
convergents(&terms, &mut p, &mut q)?;
assert_eq!((p, q), ([-3, -11], [1, 4]));
let value = cf_value::<f64>(&terms)?;
assert_eq!(value.to_bits(), x.to_bits());
writeln!(
    std::io::stdout(),
    "terms={terms:?}, p={p:?}, q={q:?}, value={value}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose inputs and buffers

| Input | Unit | Valid range | Outside it |
|---|---|---|---|
| `x` for `cf_terms` | Dimensionless | Finite; zero or `2^-62 ≤ abs(x) < 2^62` | Nonfinite: `InvalidInput`; range: `NoValue` |
| `terms` output | Count of slots | Nonempty `i64` slice | Empty: `InvalidInput`; short: prefix, `complete = false` |
| `terms` for `convergents`, `cf_value` | Dimensionless integers | Nonempty; first term any `i64`, later terms ≥ 1 | `InvalidInput` |
| `p`, `q` outputs | Count of slots | Each length equals input term count | `InvalidInput` |

## Handle errors and incomplete output

Propagate errors with `?`, as above, or match `Error::InvalidInput { .. }` to
correct an argument and `Error::NoValue { .. }` for an unrepresentable result.
Include a fallback arm because `Error` is non-exhaustive. Integer overflow gives
`NoValue`; earlier terms or convergents may already be written. A nonfinite
`cf_value` result also gives `NoValue`.

## Check accuracy and avoid pitfalls

The [spec](../../spec/contfrac.yaml) defines exact integer terms and convergents.
The [validation report](../validation-report.json) records `worst = 0` for both
under both labels. For `cf_value`, `worst` is 0 in f64 and 0.3886 in f32,
in units of `eps * scale`; fixture bounds are row-specific `k * eps * scale`
([validation plan](../../PLAN.md#design-points)). These are measured fixture results.

An `f32` input expands its rounded value, which can differ from an `f64` input.
A float approximation to an irrational has a finite expansion. For a negative
input, the first term is its floor. Use only the written prefix, and pass output
slices of that same length to `convergents`; unused buffer slots are not terms.
All quantities are dimensionless: convert physical measurements to a ratio first.

## Related

- [Find a rational approximation with a bound](best-rational-approximations.md).
- [Compute square-root periods and solve Pell equations](square-root-periods-and-pell-equation.md).
- [Browse the public function index](../../README.md#find-a-function).
