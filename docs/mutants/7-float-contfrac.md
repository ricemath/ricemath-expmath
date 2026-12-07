Mutants not caught before this row: 18; killed by this row: 3; listed as equivalent: 15.

# Mutants of `src/float.rs`, `src/contfrac.rs`, `src/lll.rs` and `src/identify.rs`

Source: cargo-mutants 27.1.0. Line numbers are those of the mutant list of the row; where the
code moved, the function and the operator identify the place. The tests are in
`tests/mutants_7_float_contfrac.rs`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/float.rs` 190 col 35 (`f64_to_f32`) | `>>` to `<<` | `nan_payload_high_bits_are_kept`, `signalling_nan_is_quieted` |
| `src/float.rs` 190 col 42 (`f64_to_f32`) | `\|` to `^` | `quiet_nan_narrows_to_quiet_nan` |
| `src/contfrac.rs` 254 col 12 (`exact_dyadic_value`) | `-` to `/` | `wide_dyadic_f64_uses_rounded_terms`, `wide_dyadic_f32_uses_rounded_terms` |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/float.rs` 187 col 13 (`f64_to_f32`) | `\|` to `^` | The NaN payload `low_word(fraction >> 29) \| 0x0040_0000` is below `2^23`, so it shares no bit with `0x7f80_0000`. |
| `src/float.rs` 197 col 73 (`f64_to_f32`) | `\|` to `^` | `fraction` is masked to the low 52 bits, so it shares no bit with `1 << 52`. |
| `src/float.rs` 200 col 46 (`f64_to_f32`) | `\|` to `^` | `fraction` is masked to the low 52 bits, so it shares no bit with `1 << 52`. |
| `src/float.rs` 204 col 25 (`f64_to_f32`) | `\|` to `^` | `magnitude` is at most `0x7f80_0000`, so it has no bit 31, the only bit of `sign`. |
| `src/float.rs` 224 col 25 (`i64_to_f32`) | `\|` to `^` | `integer_magnitude_bits(.., 23, 127)` of a value at most `2^63` is at most `(63 + 127) << 23`, below `2^31`, so it has no sign bit. |
| `src/float.rs` 229 col 25 (`i64_to_f64`) | `\|` to `^` | `integer_magnitude_bits(.., 52, 1023)` of a value at most `2^63` is at most `(63 + 1023) << 52`, below `2^63`, so it has no sign bit. |
| `src/float.rs` 238 col 56 (`integral_to_i64`) | `\|` to `^` | The significand is masked to the low 52 bits, so it shares no bit with `1 << 52`. |
| `src/float.rs` 241 col 28 (`integral_to_i64`) | `<` to `<=` | At `exponent == 1075` both branches shift by 0 (`>> 0` and `<< 0`), so the magnitude is the same. |
| `src/contfrac.rs` 26 col 16 (`binary_fraction`) | delete `-` | A subnormal has `s = 1074 - tz > 126` (as `tz < 52`), so the real code gives `None`; with `+1074` the shift is above 126, which also gives `None`. |
| `src/contfrac.rs` 28 col 15 (`binary_fraction`) | `\|` to `^` | `frac` is masked to the low 52 bits, so it shares no bit with `1 << 52`. |
| `src/contfrac.rs` 36 col 23 (`binary_fraction`) | `<` to `<=` | `v == 0.0` (both signs) has `m == 0` and returns `Some((0, 0))` before the sign test. |
| `src/identify.rs` 84 col 28 (`positive_last`) | `<` to `<=` | The closure gets only the value of `find(\|c\| *c != 0)`, which is never 0 (also in `docs/mutants/6-identify.md`). |
| `src/lll.rs` 375 col 23 (`hermite_normal_form`) | `<` to `<=` | `pv` is the entry chosen by `min_in_col`, which picks only nonzero entries, so `pv == 0` does not occur. |
| `src/lll.rs` 498 col 36 (`smith_normal_form`) | delete `-` | Adding or subtracting the bad row `r` to row `t` both leave an entry not divisible by the pivot in row `t`, and the loop reruns to the same unique Smith form; `diag` takes `checked_abs` and the rank counts the same nonzero invariant factors. |
| `src/lll.rs` 514 col 49 (`check_system`) | `>` to `>=` | With `cols == MAXN` (8) and `rows >= 1`, the later test `rows > MAXN - cols` (that is `rows > 0`) already rejects the input with the same error. |

## Timeouts (test run over 120 seconds)

None of these loops has an iteration limit. Each loop stops only because the real code makes a
measure decrease; the mutant removes that decrease, and then the loop runs with no limit.

| Location | Mutation | Loop | Iteration limit |
|---|---|---|---|
| `src/lll.rs` 135 (`swap_rows`) | body to `Ok(())` | `while k < n` in `lll_reduce` | none: no swap, so the Lovasz test fails again and `k` goes back |
| `src/lll.rs` 206 (`lll_reduce`) | `-` to `+` | `while k < n` in `lll_reduce` | none |
| `src/lll.rs` 207 (`lll_reduce`) | `<` to `>`; `-` to `+`; `*` to `+` | `while k < n` in `lll_reduce` | none |
| `src/lll.rs` 220 (`lll_reduce`) | `+=` to `*=` | `while k < n` in `lll_reduce` | none: `k = 1` stays 1 |
| `src/lll.rs` 232 (`rd`) | to `Ok(-1)`; to `Ok(1)` | `while let` in `hermite_normal_form` and `smith_normal_form` | none: the pivot search always finds a nonzero entry |
| `src/lll.rs` 237 (`sub_mul`) | body to `Ok(())` | `while let` in `hermite_normal_form` and `smith_normal_form` | none: the entries never get smaller |
| `src/lll.rs` 244 (`row_sub`) | body to `Ok(())` | `while let` in `hermite_normal_form` and `smith_normal_form` | none |
| `src/lll.rs` 251 (`col_sub`) | body to `Ok(())`; `/` to `%` | `while let` in `smith_normal_form` | none |
| `src/lll.rs` 273 (`swap_col_pair`) | body to `Ok(())`; `/` to `%` | `while let` in `smith_normal_form` | none |
| `src/lll.rs` 316 (`min_in_col`) | `<` to `>` | `while let` in `hermite_normal_form` | none: the largest entry is the pivot and the remainders do not reach 0 |
| `src/lll.rs` 372 (`hermite_normal_form`) | `==` to `!=` | `while let` in `hermite_normal_form` | none: a clean column is seen as not clean |
| `src/lll.rs` 399 (`min_block`) | `<` to `>` | `while let` in `smith_normal_form` | none |
| `src/lll.rs` 409 (`clear_cross`) | body to `Ok(false)` | `while let` in `smith_normal_form` | none: `continue` always |
| `src/lll.rs` 416 (`clear_cross`) | `==` to `!=` | `while let` in `smith_normal_form` | none |
| `src/lll.rs` 423 (`clear_cross`) | `&=` to `\|=`; `==` to `!=` | `while let` in `smith_normal_form` | none |
| `src/lll.rs` 491 (`smith_normal_form`) | delete `!` | `while let` in `smith_normal_form` | none |
