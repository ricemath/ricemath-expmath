Mutants not caught before this row: 37; killed by this row: not measured (cargo-mutants could not be run in this session); listed as equivalent: 3.

Status: the tests are in `tests/mutants_1_pslq_quadratic.rs` and in the `#[cfg(test)]` module of `src/contfrac.rs`. The re-run of `cargo mutants` was refused by the session, so the kill count is not measured; it must be taken from a run of the command of the row. Reference values of the pslq and lll tests are the outputs of the real code on inputs with exactly known relations (a characterisation of step counts), not fixture values.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/contfrac.rs` `binary_fraction`, subnormal branch | delete `-` in `-1074_i32` | A subnormal has `m < 2^52`, so `e + tz` stays below -1022 and the result is `None` by `s > 126`; with `+1074` it is `None` by `shift > 126`. |
| `src/contfrac.rs` `binary_fraction`, `frac \| (1 << 52)` | `\|` to `^` | `frac` is masked to 52 bits, so bit 52 is never set in it and `\|` and `^` give the same value. |
| `src/contfrac.rs` `binary_fraction`, `v < 0.0` | `<` to `<=` | `v == 0.0` (also `-0.0`) returns at `m == 0` before this line. |

## Timeouts (loops without an iteration limit)

| Location | Mutation | Loop limit? |
|---|---|---|
| `src/lll.rs` `swap_rows` | body replaced by `Ok(())` | No limit: `while k < n` in `lll_reduce` has no step cap. The only stop is the `swaps` counter overflow at 2^32 (error `overflow`), which takes hours. |
| `src/lll.rs` `lll_reduce`, index `k - 1` of `bp` | `-` to `+` | Same loop, same: no limit. |
| `src/lll.rs` `lll_reduce`, Lovasz test `bk < (0.75 - m*m) * bp` | `<` to `>`, `-` to `+`, `*` to `+` | Same loop: no limit. |
| `src/lll.rs` `lll_reduce`, `k += 1` | `+=` to `*=` | `k` stays 1, so the loop never ends: no limit. |
| `src/quadratic.rs` `sqrt_cf`, `m = d * a - m` | `*` to `+`, `*` to `/` | `loop` ends only when `a == 2 * root`; there is no counter. A wrong recurrence may never reach it: no limit. |

The tests `lll_reductions_with_swaps`, `lll_lovasz_equality_does_not_swap` and `sqrt_cf_terms_and_period` run the call on a helper thread with a 3 second limit, so a hang shows as a failed test. The code was not changed: the missing limit in `lll_reduce` (`while k < n`) and in `sqrt_cf` (`loop`) is reported to the owner as a possible follow-up row.
