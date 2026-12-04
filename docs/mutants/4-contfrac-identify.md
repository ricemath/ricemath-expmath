Previously not caught: 4; killed by this row: 0; equivalent: 4.

All four reported mutations preserve behavior; the boundary tests accompany
the code arguments below and do not claim to kill equivalent mutations.

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/contfrac.rs`, `binary_fraction`, subnormal exponent `-1074_i32` | Delete unary `-` | A nonzero subnormal has at most 51 trailing zeros, so the original denominator exponent is at least 1023 and the mutated numerator shift is at least 1074, both exceeding the helper's limit of 126 and returning `None`, while zero returns before either limit check. |
| `src/contfrac.rs`, `binary_fraction`, `frac \| (1_u64 << 52)` | Replace `\|` with `^` | The mask defining `frac` clears bit 52, so its bits never overlap the inserted bit and OR equals XOR. |
| `src/contfrac.rs`, `binary_fraction`, `v < 0.0` | Replace `<` with `<=` | Both signed zeros return at `m == 0` before this comparison, and every other floating-point value has the same result for these comparisons, including NaN for which both are false. |
| `src/identify.rs`, `positive_last`, `c < 0` | Replace `<` with `<=` | The preceding `find` excludes every zero coefficient, so any coefficient reaching this comparison is nonzero and both comparisons agree. |

Boundary checks:

- `src/contfrac.rs::tests::subnormal_fractions_are_outside_the_exact_range`
  checks the smallest and largest subnormals and a subnormal power of two,
  each with both signs.
- `tests/mutants_4_contfrac_identify.rs::signed_zero_has_the_same_complete_continued_fraction`
  checks completion, count, output, and the untouched buffer tail for both float types.
- `tests/mutants_4_contfrac_identify.rs::zero_root_has_a_positive_last_nonzero_coefficient`
  checks the exact polynomial `x` with trailing zero coefficients for both float types.
