# Find integer relations with PSLQ

Find a candidate integer relation among dimensionless floating values with `pslq`, the Ferguson–Bailey–Arno PSLQ algorithm. It writes integers `m_i` such that `sum(m_i * x_i)` is approximately zero at the input precision.

## Find a relation and print its coefficients

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_expmath::{Float, pslq};
use std::io::Write as _;

let x = [
    <f64 as Float>::ln(2.0),
    <f64 as Float>::ln(3.0),
    <f64 as Float>::ln(6.0),
];
let mut rel = [0_i64; 3]; // One output coefficient per dimensionless value.
let iterations = pslq(&x, 100, 1000, &mut rel)?;
assert_eq!(rel, [1, 1, -1]); // ln(2) + ln(3) - ln(6) = 0.
assert!(pslq(&x, 100, 0, &mut rel).is_err());
writeln!(
    std::io::stdout(),
    "relation={rel:?}, iterations={iterations}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose inputs and search bounds

| Input | Unit | Valid range | Outside it |
|---|---|---|---|
| `x` | Dimensionless values | 2–8 finite entries | `InvalidInput` |
| `rel` | Count of coefficient slots | Same length as `x` | `InvalidInput` |
| `max_coeff` | Dimensionless integer bound | Positive `i64` | `InvalidInput` |
| `max_iter` | Iteration count | Any `u32` | Exhaustion: `NoValue` |

The relation is primitive and its first nonzero coefficient is positive. Every coefficient has magnitude at most `max_coeff`. A zero input gives the unit vector at the first zero, in zero iterations, even when `max_iter` is zero. The [spec](../../spec/pslq.yaml) records the method and its citations with `read: none` and `locator: missing`.

## Handle errors

Propagate errors with `?`, or match `Error::InvalidInput { .. }` to correct lengths, nonfinite values or the coefficient bound. `Error::NoValue { .. }` covers exhausted bounds, an unrepresentable norm, integer overflow or an unusable numerical state. Include a fallback arm for the non-exhaustive error enum. Increasing the bounds can allow further search; it cannot restore input digits.

## Check accuracy and avoid pitfalls

The relation tolerance is about `2^-39` for `f64` and `2^-17` for `f32`, relative to the input norm ([plan](../../PLAN.md#design-points)). Use `f64` when input rounding matters. Results are candidates, not proofs of exact identities.

The [validation report](../validation-report.json) records 41 f64 rows and 29 f32 rows, including 8 error rows per label, with `worst = 0`: the tested integer coefficients match. This does not guarantee recognition of arbitrary inputs. Use dimensionless values; taking logarithms of physical quantities requires a consistent reference ratio first. Check candidate identities independently.

## Related

- [Recognize polynomial and linear relations](recognize-constants-with-pslq.md).
- [Reduce integer lattice bases](lll-lattice-basis-reduction.md).
- [Choose a function](index.md#which-function-do-i-need).
