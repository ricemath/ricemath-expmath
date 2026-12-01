# Reduce small lattice bases with LLL

Reduce a dimensionless integer lattice basis with `lll_reduce`, the
Lenstra–Lenstra–Lovász (LLL) algorithm with `delta = 3/4`. It overwrites the basis
with a reduced basis spanning the same lattice and returns a swap count.

## Reduce row vectors and print the basis

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_expmath::lll_reduce;
use std::io::Write as _;

let mut basis = [1_i64, 0, 5, 1]; // Rows (1, 0) and (5, 1), dimensionless.
let swaps = lll_reduce(&mut basis, 2)?; // Each vector has two coordinates.
assert_eq!(basis, [1, 0, 0, 1]);
assert_eq!(swaps, 0); // Size reduction can change a basis without swapping.
assert_eq!(lll_reduce(&mut basis, 2)?, 0);
let mut dependent = [1_i64, 0, 2, 0];
assert!(lll_reduce(&mut dependent, 2).is_err());
writeln!(std::io::stdout(), "basis={basis:?}, swaps={swaps}")?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose inputs and layout

| Input | Unit | Valid range | Outside it |
|---|---|---|---|
| `dim` | Coordinate count per vector | 1–8 | `InvalidInput` |
| `basis` | Dimensionless `i64` coordinates | Row-major; 1–8 vectors; length divisible by `dim` | `InvalidInput` |
| Each input entry | Dimensionless integer | Magnitude at most `2^20` | `InvalidInput` |

Vectors must be independent. The [spec](../../spec/lll.yaml) cites Lenstra,
Lenstra and Lovász (1982) with `read: none` and `locator: missing`.

## Handle errors

Use `?` to return errors, or match `Error::InvalidInput { .. }` to correct
layout, dimensions or magnitudes. `Error::NoValue { .. }` covers dependent or
numerically dependent vectors, including a zero vector, and checked integer
overflow. Include a fallback arm for the non-exhaustive enum. Copy the input
first if you need to retain it: reduction is in place.

## Check accuracy and avoid pitfalls

Integer updates are checked `i64` arithmetic. Gram–Schmidt decisions use `f64`,
recomputed after each change. There is no float type parameter. The
[validation report](../validation-report.json) records 212 rows per label,
including 8 error rows, with `worst = 0`. Both labels replay the same integer
cases. The [plan](../../PLAN.md#design-points) states that fixture decisions
are separated from ties by at least `1e-9`; this is not a guarantee for all bases.

`dim` is the length of each row, not the number of vectors. LLL reduction does
not promise a shortest vector. Zero swaps does not mean the basis was unchanged.
For physical coordinates, choose a consistent integer representation before
reduction; changing coordinate scales can change the lattice problem.

## Related

- [Find integer relations among floats with PSLQ](pslq-integer-relations.md).
- [Choose a function](index.md#which-function-do-i-need).
