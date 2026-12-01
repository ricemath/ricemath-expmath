# Retrieve mathematical constants and double-double pairs

Retrieve dimensionless mathematical constants as `f32`, `f64`, or a double-double
pair `(hi, lo)` with `constant` and `constant_dd`. The pair represents about
106 bits when both components are retained.

## Retrieve a constant and print both components

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_expmath::{Constant, constant, constant_dd};
use std::io::Write as _;

let pi = constant::<f64>(Constant::Pi);
let pi32 = constant::<f32>(Constant::Pi);
let (hi, lo) = constant_dd(Constant::Pi);
assert_eq!(pi.to_bits(), core::f64::consts::PI.to_bits());
assert_eq!(pi32.to_bits(), core::f32::consts::PI.to_bits());
assert_eq!(hi.to_bits(), pi.to_bits());
assert!(lo.abs() <= hi.abs() * f64::EPSILON / 2.0);
assert_eq!((hi + lo).to_bits(), hi.to_bits()); // A plain sum loses the extra precision.
writeln!(std::io::stdout(), "pi32={pi32}, hi={hi}, lo={lo}")?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose a constant and representation

| Input or output | Unit | Choices or range | Errors |
|---|---|---|---|
| `Constant` | Dimensionless | Any variant; enumerate with `Constant::ALL` | None |
| `constant::<T>` | Dimensionless | `T` is `f32` or `f64`; nearest value | None |
| `constant_dd` | Dimensionless pair | Two `f64` components | None |

The twelve variants are `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`,
`GoldenRatio`, `EulerGamma` (Euler–Mascheroni), `Catalan`, `Zeta3` (Apéry),
`Khinchin`, and `Glaisher` (Glaisher–Kinkelin). The
[spec](../../spec/constants.yaml) gives the rounding definitions:
`hi = RN(c)` and `lo = RN(c - hi)`. There is no arbitrary-precision input.

## Handle return values

Both functions return directly without `Result`. Use a typed output or a type
parameter for `constant`; `constant_dd` always returns `f64` components.
Keep both components for calculations that support double-double arithmetic.
The crate supplies constant pairs, not a general double-double arithmetic type.

## Check accuracy and avoid pitfalls

The [validation report](../validation-report.json) records 12 rows per label for
`constant` and 24 for `constant_dd`, with no error rows and `worst = 0`.
The checks compare the stored component bits; both `constant_dd` labels replay
the same `f64` pairs. The [module documentation](../../src/constants.rs)
describes values generated from mpmath at 60 digits.

Adding `hi + lo` in ordinary `f64` arithmetic loses the extra precision, as the
example shows. Casting a value to a wider type does not recover lost digits.
Euler's number `E` differs from the Euler–Mascheroni constant `EulerGamma`.
All constants are dimensionless; callers supply any physical unit conversion.

## Related

- [Recognize constants with PSLQ](recognize-constants-with-pslq.md).
- [Choose a function](index.md#which-function-do-i-need).
