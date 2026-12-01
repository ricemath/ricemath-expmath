# Compute square-root periods and solve the Pell equation

Compute the periodic continued fraction of the dimensionless integer square root
`√n` with `sqrt_cf`, or solve the Pell equation `x² - n y² = 1` with `pell`.
The latter returns the fundamental positive integer solution using exact arithmetic.

## Print a square-root period and Pell solution

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_expmath::{pell, sqrt_cf};
use std::io::Write as _;

let n = 3_u64; // Dimensionless integer, not a floating square root.
let mut terms = [0_u64; 2];
let (a0, period) = sqrt_cf(n, &mut terms);
assert_eq!((a0, period, terms), (1, 2, [1, 2]));
let (x, y) = pell(n)?;
assert_eq!((x, y), (2, 1));
assert_eq!(
    u128::from(x).pow(2) - u128::from(n) * u128::from(y).pow(2),
    1
);
writeln!(
    std::io::stdout(),
    "a0={a0}, period={period}, terms={terms:?}, x={x}, y={y}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose inputs and buffers

| Input | Unit | Valid range | Outside it |
|---|---|---|---|
| `n` for `sqrt_cf` | Dimensionless integer | Every `u64`, including zero | No error case |
| `terms` output | Count of slots | Any length, including empty | Short: writes a prefix; returns full period length |
| `n` for `pell` | Dimensionless integer | Nonsquare `u64` | Square, including zero: `InvalidInput` |

`sqrt_cf` returns the integer part separately from the repeating terms.
It writes `min(period, terms.len())` terms and leaves unused slots unchanged.
A square has period zero and writes nothing. To find the required length,
call it with an empty slice, then supply a buffer large enough for that period.

## Handle errors

`sqrt_cf` returns directly. Propagate `pell` errors with `?`, or match
`Error::InvalidInput { .. }` to reject square `n` and `Error::NoValue { .. }`
to report that the solution or an intermediate integer overflowed.
Use a fallback arm for the non-exhaustive error enum. A larger period buffer
does not fix Pell overflow: solutions must fit `u64`.

## Check accuracy and avoid pitfalls

The [spec](../../spec/quadratic.yaml) defines exact integer calculations.
The [validation report](../validation-report.json) records `worst = 0` for
`sqrt_cf` (190 rows) and `pell` (31 rows, including 7 error rows) under each
label. Both labels replay the same integer cases; there is no f32/f64 choice.

Do not compute a floating square root and expand it with `cf_terms` to obtain
an exact period. That expands a finite binary value instead. Keep integer
inputs as integers to avoid f32 rounding. A returned period can exceed the
buffer length; do not index a short buffer using the full period length.
The [plan](../../PLAN.md#sources-and-validation-routes) names Pell overflow
cases `n = 661` and `991`; a nonsquare input need not yield a representable solution.

## Related

- [Expand finite continued fractions and compute convergents](continued-fractions-and-convergents.md).
- [Find bounded rational approximations](best-rational-approximations.md).
- [Browse the public function index](../../README.md#find-a-function).
