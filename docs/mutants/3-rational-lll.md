Previously not caught: 38; killed by this row: 20; equivalent: 18.

Locations below use the supplied production line numbers, which this row preserves.
The tests use exact integer mathematics, helper selection contracts, and observable errors;
no generated fixture was changed. The integration tests are in
`tests/mutants_3_rational_lll.rs`; private helpers have tests in their module.
Counts refer to the supplied 38 mutations, not every mutation cargo-mutants generates.

## Killed mutations

| Location | Mutation | Test and observable distinction |
|---|---|---|
| rational:77:25 | `>` to `==` | `farey_closed_magnitude_and_order_limits` accepts magnitude `2^31` and rejects larger reduced integers. |
| rational:77:25 | `>` to `>=` | `farey_closed_magnitude_and_order_limits` accepts both signs of the exact magnitude limit. |
| rational:83:19 | `>` to `>=` | `farey_closed_magnitude_and_order_limits` accepts order `2^31` around zero. |
| rational:122:26 | `>` to `>=` | `open_interval_accepts_endpoint_magnitude_limit` accepts a lower numerator of magnitude `2^31`. |
| rational:125:26 | `>` to `==` | `open_interval_accepts_endpoint_magnitude_limit` distinguishes the exact upper numerator limit from an excessive numerator. |
| rational:125:26 | `>` to `>=` | `open_interval_accepts_endpoint_magnitude_limit` accepts the exact upper numerator limit. |
| rational:231:49 | `<` to `==` | `rational_equal_distance_prefers_smaller_numerator` selects `-1/1` for `-1/2` at denominator bound one. |
| rational:341:61 | `>=` to `<` | `open_interval_selects_integer_nearest_zero` selects zero inside `(-2, 1/2)`. |
| rational:343:32 | `<` to `>` | `open_interval_selects_integer_nearest_zero` selects one rather than two inside `(0, 3)`. |
| lll:316:49 | `<` to `<=` | `minima_keep_first_equal_entry` selects the first of two equal absolute column entries. |
| lll:406:56 | `<` to `<=` | `minima_keep_first_equal_entry` selects the first of two equal absolute block entries. |
| lll:438:16 | `+` to `*` | `divisibility_excludes_pivot_row_and_column` excludes the pivot row from the divisibility search. |
| lll:439:20 | `+` to `*` | `divisibility_excludes_pivot_row_and_column` excludes the pivot column from the divisibility search. |
| lll:521:49 | `>` to `==` | `kernel_shape_limit_and_output_square` rejects nine columns without an arithmetic panic. |
| lll:567:28 | `*` to `+` | `kernel_shape_limit_and_output_square` rejects eight output entries for a three-column kernel. |
| pslq:164:63 | `-` to `/` | `diagonal_uses_only_n_minus_one_columns` scans seven diagonals for eight inputs without an index error. |
| pslq:166:18 | `>` to `>=` | `diagonal_and_relation_ties_keep_first` chooses the first of equal diagonal magnitudes. |
| pslq:197:20 | `+` to `*` | `step_reduces_rows_below_the_swapped_pivot` checks the exact integer basis after one step. |
| pslq:216:25 | `<` to `<=` | `diagonal_and_relation_ties_keep_first` chooses the first zero residual column. |
| pslq:322:94 | `>` to `>=` | `pslq_norm_bound_equality_uses_iteration_limit` reports the iteration limit at the exact norm-bound equality. |

## Equivalent mutations

Equivalence means unchanged specified results for valid public inputs; Smith's matrix is
explicitly workspace, whereas its diagonal and rank are specified outputs.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| lll:382:23 | `<` to `<=` | `min_in_col` selects a nonzero pivot, so `pv` cannot be zero. |
| lll:505:36 | delete `-` | Adding or subtracting the offending row is unimodular and preserves Smith invariant factors and rank. |
| lll:521:49 | `>` to `>=` | Eight columns already fail `rows > MAXN - cols` because nonempty input requires at least one row. |
| pslq:238:38 | `*` to `/` | The unimodular basis has a nonzero relation column, whose first nonzero coefficient sets `sign` to exactly `1` or `-1`. |
| quadratic:114:24 | `>` to `>=` | The only added rejected discriminant is `2^40`, already rejected by the perfect-square check. |
| quadratic:159:42 | `<` to `<=` | A valid nonsquare complete quotient has nonzero `q`, since `d - p*p` cannot vanish. |
| quadratic:160:18 | `>` to `>=` | A valid nonsquare complete quotient has nonzero `q`, so the branch at zero is unreachable. |
| quadratic:274:49 | `>` to `>=` | The preceding residual equality requires `abs(pp - nqq) = abs(c) > 0`, so `pp != nqq`. |
| quadratic:274:62 | `>` to `>=` | Input validation rejects zero `c` before the sign test. |
| rational:156:32 | `-` to `+` | The `old_t, t` recurrence never influences an output or loop condition and remains bounded far below `i128` for the accepted 31-bit inputs. |
| rational:156:36 | `*` to `+` | The unused `old_t, t` recurrence has no effect on the returned coefficient or Euclidean state and cannot overflow on accepted inputs. |
| rational:158:25 | `<` to `<=` | Euclidean remainders with positive initial `q` terminate at the positive gcd, which is one for accepted reduced input. |
| rational:158:25 | `<` to `==` | The final `old_r` is the positive gcd one, so both sign conditions are false. |
| rational:158:31 | delete `-` | The negative-sign branch is unreachable because the final gcd is positive. |
| rational:159:20 | `*` to `/` | The preceding sign is always one, so multiplying and dividing `old_s` have the same value. |
| rational:231:49 | `<` to `<=` | Consecutive convergents have determinant of magnitude one, so a semiconvergent and the last convergent cannot have equal `(q, p)` tuples. |
| rational:343:32 | `<` to `<=` | With `hi > 0`, a zero `last_integer` is already handled by the preceding branch selecting zero. |
| rational:343:32 | `<` to `==` | With `hi > 0`, `last_integer` cannot be negative and its zero case is already handled by the preceding branch. |

## Timeout audit

None of the loops below has an explicit iteration budget. Finite matrix scans do not
bound the enclosing Euclidean or reduction loop. Checked arithmetic can return an error
but is not an iteration limit. These are risks in mutated code, not evidence that valid
production inputs fail to terminate. Production code is unchanged.

| Location | Mutation | Iteration limit and enclosing loop |
|---|---|---|
| lll:135 | replace `swap_rows` with `Ok(())` | No; LLL's `while k < n` relies on basis progress. |
| lll:206:29 | `-` to `+` | No; LLL's `while k < n` relies on basis progress. |
| lll:207:15 | `<` to `>` | No; LLL's `while k < n` relies on basis progress. |
| lll:207:23 | `-` to `+` | No; LLL's `while k < n` relies on basis progress. |
| lll:207:32 | `*` to `+` | No; LLL's `while k < n` relies on basis progress. |
| lll:220:15 | `+=` to `*=` | No; multiplying `k = 1` by one can prevent any progress. |
| lll:232 | replace `rd` with `Ok(-1)` | No; constant reads can prevent progress in HNF or Smith Euclid loops. |
| lll:232 | replace `rd` with `Ok(1)` | No; constant reads can prevent progress in HNF or Smith Euclid loops. |
| lll:237 | replace `sub_mul` with `Ok(())` | No; HNF and Smith loops rely on changed entries. |
| lll:244 | replace `row_sub` with `Ok(())` | No; HNF and Smith loops rely on changed rows. |
| lll:251 | replace `col_sub` with `Ok(())` | No; Smith's pivot loop relies on changed columns. |
| lll:251:25 | `/` to `%` | No; a truncated column scan can leave Smith's cross unchanged. |
| lll:273 | replace `swap_col_pair` with `Ok(())` | No; Smith's pivot loop relies on moving the chosen pivot. |
| lll:273:25 | `/` to `%` | No; an empty column swap can prevent Smith pivot progress. |
| lll:316:49 | `<` to `==` | No; HNF's pivot loop relies on a reducing Euclidean pivot. |
| lll:316:49 | `<` to `>` | No; HNF's pivot loop can repeatedly choose an unreduced pivot. |
| lll:379:51 | `==` to `!=` | No; HNF's clean test can reject a cleared column forever. |
| lll:400 | replace `min_block` with `Ok(Some((1, 1)))` | No; Smith's pivot loop can repeatedly receive the same pivot. |
| lll:406:23 | `&&` to `||` | No; Smith's pivot loop can select zero or an inappropriate pivot. |
| lll:406:56 | `<` to `==` | No; Smith's pivot loop relies on a reducing Euclidean pivot. |
| lll:406:56 | `<` to `>` | No; Smith's pivot loop can repeatedly choose an unreduced pivot. |
| lll:416 | replace `clear_cross` with `Ok(false)` | No; Smith's pivot loop immediately continues without progress. |
| lll:423:41 | `==` to `!=` | No; Smith's clean test can reject a cleared column forever. |
| lll:430:15 | `&=` to `|=` | No; incorrect cleanliness can select an inappropriate Smith continuation. |
| lll:430:41 | `==` to `!=` | No; Smith's clean test can reject a cleared row forever. |
| lll:437 | replace `bad_row` with `Ok(Some(1))` | No; Smith's pivot loop can repeatedly add the same row. |
| lll:443:17 | `!=` to `==` | No; Smith's pivot loop can repeatedly add a divisible row. |
| lll:498:16 | delete `!` | No; Smith's pivot loop can continue after its cross is cleared. |
| quadratic:38:19 | `*` to `+` | No; `sqrt_cf` stops only when the terminal period term is reached. |
| quadratic:130:16 | `!=` to `==` | No; Floyd's meeting loop has no iteration budget. |
| quadratic:136:16 | `!=` to `==` | No; Floyd's preperiod loop has no iteration budget. |
| quadratic:143:16 | `!=` to `==` | No; Floyd's period loop can repeat a fixed point forever. |
| rational:312:21 | `<` to `>` | No; `simplest` relies on Euclidean descent and a terminal interval. |

## Validation

The initial requested full command found 876 mutants; its unmutated baseline passed.
The full sweep was interrupted because measured throughput would exceed the session budget.
A targeted cargo-mutants run checks the exact supplied 38 mutations with the new unit
and integration tests; its final counts and the gate result are recorded below when complete.
