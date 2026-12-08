Previously not caught: 1; killed by this row: 0; equivalent: 1.

Locations are the line numbers of `src/lll.rs` at the commit of the mutation run; this row
changes no line of `src/`. The regression tests are in `tests/mutants_9_lll.rs`.

## Equivalent mutations

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/lll.rs:375:23` (`hermite_normal_form`) | `pv < 0` to `pv <= 0` | `pv` is the entry of the row that `min_in_col` returns, and `min_in_col` returns only a row whose entry has `v != 0` (line 316), so `pv == 0` never reaches line 375. |

## Mutations with a test run over 120 seconds

None of the three loops has an iteration limit: `lll_reduce` uses `while k < n` (line 198),
`hermite_normal_form` uses `while let Some(p) = min_in_col(..)` (line 364) and
`smith_normal_form` uses `while let Some((r, c)) = min_block(..)` (line 488). Each loop stops
only because a quantity of the real code decreases (the LLL potential with `delta = 3/4`, or the
smallest nonzero `|entry|` under Euclid steps). Each mutation below removes that decrease, so the
loop can run with no limit; the timeout is the expected result and no test can finish on it.

| Location | Mutation | Iteration limit? | What stops the decrease |
|---|---|---|---|
| 135:5 `swap_rows` | body to `Ok(())` | no | the swap test stays true and `k` steps back with the basis unchanged |
| 206:29 `lll_reduce` | `k - 1` to `k + 1` | no | `bp` is read from the wrong vector (or is 0), so the Lovasz test is not the one that bounds the swaps |
| 207:15 `lll_reduce` | `<` to `>` | no | vectors are swapped when the Lovasz condition holds, so the potential does not decrease |
| 207:23 `lll_reduce` | `-` to `+` | no | the factor `0.75 + mu^2` can exceed 1, so a swap can be undone by the next one |
| 207:32 `lll_reduce` | `*` to `+` | no | the factor `0.75 - (m + m)` is not the Lovasz bound, so swaps are not bounded |
| 220:15 `lll_reduce` | `+=` to `*=` | no | `k *= 1` never advances `k` |
| 232:5 `rd` | to `Ok(-1)` / `Ok(1)` | no | every entry reads as nonzero, so the `clean` flag is never true |
| 237:5 `sub_mul` | to `Ok(())` | no | no Euclid step changes an entry, so the column never becomes clean |
| 244:5 `row_sub` | to `Ok(())` | no | no row reduction, so the column never becomes clean |
| 251:5 `col_sub` | to `Ok(())` | no | no column reduction in `clear_cross`, so the row of the pivot never becomes clean |
| 251:25 `col_sub` | `/` to `%` | no | `a.len() % cols == 0` rows are visited, so nothing is reduced |
| 273:5 `swap_col_pair` | to `Ok(())` | no | the smallest entry is not moved to the pivot place, so the pivot is not the smallest entry |
| 273:25 `swap_col_pair` | `/` to `%` | no | zero rows are visited, the same effect as no swap |
| 316:49 `min_in_col` | `<` to `>` | no | the largest entry is the pivot, so every quotient is 0 and nothing changes |
| 372:51 `hermite_normal_form` | `==` to `!=` | no | the `clean` flag is false for a clean column |
| 399:56 `min_block` | `<` to `>` | no | the largest entry is the pivot, so every quotient is 0 and nothing changes |
| 409:5 `clear_cross` | to `Ok(false)` | no | `smith_normal_form` always takes `continue` |
| 416:41 `clear_cross` | `==` to `!=` | no | the `clean` flag is false for a clean column |
| 423:15 `clear_cross` | `&=` to `\|=` | no | the flag is always true, so an unclean cross goes to `bad_row` and the same row step repeats |
| 423:41 `clear_cross` | `==` to `!=` | no | the `clean` flag is false for a clean row |
| 491:16 `smith_normal_form` | delete `!` | no | a clean cross takes `continue`, so the pivot step repeats |
