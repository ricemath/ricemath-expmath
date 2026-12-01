# Recognize polynomial and linear relations with PSLQ

Find a candidate integer polynomial for a dimensionless number with `find_poly`, or express it as a rational combination of supplied constants with `identify_linear`. Both use the Ferguson–Bailey–Arno PSLQ algorithm.

## Recognize a square root and a combination of constants

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_expmath::{Constant, constant, find_poly, identify_linear};
use std::io::Write as _;

let mut polynomial = [0_i64; 3]; // Constant, linear, quadratic coefficients.
find_poly(constant::<f64>(Constant::Sqrt2), 100, 1000, &mut polynomial)?;
assert_eq!(polynomial, [-2, 0, 1]); // x^2 - 2 = 0.
let pi = constant::<f64>(Constant::Pi);
let x = 0.5 + 2.0 * pi; // Dimensionless value to recognize.
let mut linear = [0_i64; 3];
identify_linear(x, &[1.0, pi], 100, 1000, &mut linear)?;
assert_eq!(linear, [2, -1, -4]); // 2*x - 1 - 4*pi = 0.
assert!(find_poly(x, 100, 0, &mut polynomial).is_err());
writeln!(
    std::io::stdout(),
    "polynomial={polynomial:?}, linear={linear:?}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose inputs and coefficient order

| Input | Unit | Valid range | Outside it |
|---|---|---|---|
| `x` | Dimensionless | Finite float; polynomial powers must remain finite | `InvalidInput` |
| Polynomial `coeffs` | Count of slots | 2–8 entries, for degree 1–7 | `InvalidInput` |
| Linear `basis` | Dimensionless constants | 1–7 finite values | `InvalidInput` |
| Linear `coeffs` | Count of slots | `basis.len() + 1` | `InvalidInput` |
| `max_coeff` | Dimensionless integer bound | Positive `i64` | `InvalidInput` |
| `max_iter` | Iteration count | Any `u32` | Exhaustion: `NoValue` |

Polynomial coefficients use increasing powers: `c_0 + c_1*x + ... + c_d*x^d`. The last nonzero coefficient is positive. Linear coefficients satisfy `c_0*x + sum(c_i*basis[i-1]) = 0`, with `c_0 > 0`, hence `x = -sum(c_i*basis[i-1]) / c_0`. Include `1` in the basis for a rational offset.

## Handle errors

Propagate errors with `?`, or match `Error::InvalidInput { .. }` to correct lengths, bounds or nonfinite values. Overflow of a polynomial power also gives `InvalidInput`. `Error::NoValue { .. }` includes PSLQ failures and a linear relation with `c_0 = 0`, which does not involve `x`. Include a fallback arm for the non-exhaustive enum. Independent basis constants can avoid that last case.

## Check accuracy and avoid pitfalls

The [spec](../../spec/identify.yaml) defines recognition through PSLQ, with relative tolerance about `2^-39` in `f64` and `2^-17` in `f32`. The [validation report](../validation-report.json) records `worst = 0` for both functions: tested integer coefficients match. `find_poly` has 30 f64 and 21 f32 rows; `identify_linear` has 21 and 17, including 6 error rows per function and label.

A candidate is not proof of an identity or of a minimal polynomial. `f32` rounding can hide or create apparent relations. Verify results independently. The caller supplies constants; automatic searches over formula families and an inverse symbolic calculator are [later work](../../PLAN.md#scope-of-release-01).

## Related

- [Find general integer relations with PSLQ](pslq-integer-relations.md).
- [Retrieve named constants](mathematical-constants-double-double.md).
- [Choose a function](index.md#which-function-do-i-need).
