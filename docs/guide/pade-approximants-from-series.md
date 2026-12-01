# Build and evaluate Padé approximants from Taylor series

Build a Padé (Pade) rational approximant `P_L(x)/Q_M(x)` from dimensionless Taylor
coefficients with `pade`, then evaluate it with `pade_eval`. The defining linear
system uses Gaussian elimination with partial pivoting; the
[spec](../../spec/pade.yaml) cites Baker and Graves-Morris, *Padé Approximants*,
with `read: none` and `locator: missing`.

## Build a rational function and print its value

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_expmath::{pade, pade_eval};
use std::io::Write as _;

let c = [1.0_f64, 1.0]; // Dimensionless series 1 + x + ... .
let (mut num, mut den) = ([0.0_f64; 1], [0.0_f64; 2]); // L = 0, M = 1.
let mut work = [0.0_f64; 2]; // M * (M + 1) workspace entries.
pade(&c, &mut num, &mut den, &mut work)?;
let x = 0.5_f64; // Dimensionless evaluation point.
let value = pade_eval(&num, &den, x)?;
assert_eq!(value.to_bits(), 2.0_f64.to_bits());
assert!(pade_eval(&num, &den, 1.0_f64).is_err()); // Pole of 1 / (1 - x).
writeln!(
    std::io::stdout(),
    "num={num:?}, den={den:?}, value at {x}={value}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose inputs and workspace

| Input | Unit | Valid range | Outside it |
|---|---|---|---|
| `num`, `den` for `pade` | Count of slots | Nonempty; lengths `L + 1`, `M + 1` | `InvalidInput` |
| `c` | Dimensionless coefficients | At least `L + M + 1` finite entries | `InvalidInput`; extra entries ignored |
| `work` | Count of slots | At least `M * (M + 1)` entries | `InvalidInput` |
| `num`, `den` for `pade_eval` | Dimensionless coefficients | Nonempty, all finite | `InvalidInput` |
| `x` for `pade_eval` | Dimensionless | Any finite float | Nonfinite: `InvalidInput` |

Coefficients are in increasing powers. `den[0]` is 1 after construction.
Use dimensionless variables and coefficients; nondimensionalize physical inputs
before forming the series. `M = 0` returns the Taylor polynomial.

## Handle errors

Propagate errors with `?`, or match `Error::InvalidInput { .. }` to correct
lengths and nonfinite inputs. `Error::NoValue { .. }` covers a singular system,
nonfinite output, or a zero evaluation denominator. Include a fallback match
arm for the non-exhaustive enum. Choose different degrees for a singular system;
reject poles before using a result in a downstream calculation.

## Check accuracy and avoid pitfalls

In the [validation report](../validation-report.json), `pade` has 89 rows per
label, including 4 error rows; `worst` is 1.399e3 for f64 and 1.585e2 for f32.
`pade_eval` has 12 rows per label, including 4 error rows; `worst` is 0.6065
and 0.9426 respectively. These measure error in units of `eps * scale`;
fixture bounds are row-specific `k * eps * scale` ([plan](../../PLAN.md#design-points)).
They do not bound the approximation error to the original function away from zero.

Supply Taylor coefficients, not derivatives without factorial division. The crate
does not derive the series from a function. Near a pole, even a finite answer can
be sensitive to rounding. Choosing f32 changes both the coefficients and the solve.

## Related

- [Find rational approximations to a single number](best-rational-approximations.md).
- [`pade`, `pade_eval` and the public function index](../../README.md#find-a-function).
