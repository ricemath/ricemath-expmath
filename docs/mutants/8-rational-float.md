Mutants not caught before this row: 27; killed by this row: 2; listed as equivalent: 25.

# Mutants of `src/rational.rs`, `src/float.rs`, `src/quadratic.rs`, `src/pslq.rs`, `src/contfrac.rs` and `src/identify.rs`

Source: cargo-mutants 27.1.0. Line and column numbers are those of the mutant list of the row
(they match the code of this row). The tests are in
[`tests/mutants_8_rational_float.rs`](../../tests/mutants_8_rational_float.rs).

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/rational.rs:231:49` (`best_rational`) | `<` to `<=` | `best_rational_breaks_exact_ties_toward_the_smaller_denominator` |
| `src/rational.rs:231:49` (`best_rational`) | `<` to `==` | `best_rational_breaks_exact_ties_toward_the_smaller_denominator` |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `src/contfrac.rs:28:15` (`binary_fraction`) | `^` to `\|` | `frac` is masked to the low 52 bits, so bit 52 is clear and XOR and OR set it the same way. |
| `src/float.rs:187:13` (`f64_to_f32`) | `\|` to `^` | `0x7f80_0000` holds bits 23 to 30 and the NaN payload `fraction >> 29 \| 0x0040_0000` holds only bits 0 to 22, so the operands share no bit. |
| `src/float.rs:197:73` (`f64_to_f32`) | `\|` to `^` | `fraction` is masked to bits 0 to 51 and `1 << 52` is bit 52, so the operands share no bit. |
| `src/float.rs:200:46` (`f64_to_f32`) | `\|` to `^` | `fraction` is masked to bits 0 to 51 and `1 << 52` is bit 52, so the operands share no bit. |
| `src/float.rs:204:25` (`f64_to_f32`) | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000` (a rounding carry from exponent 1150 reaches infinity, not bit 31), so the operands share no bit. |
| `src/float.rs:224:25` (`i64_to_f32`) | `\|` to `^` | `sign` is only bit 31 and the magnitude of an `i64` has an exponent field of at most `63 + 127`, below bit 31, so the operands share no bit. |
| `src/float.rs:229:25` (`i64_to_f64`) | `\|` to `^` | `sign` is only bit 63 and the magnitude of an `i64` has an exponent field of at most `63 + 1023`, below bit 63, so the operands share no bit. |
| `src/float.rs:238:56` (`integral_to_i64`) | `\|` to `^` | the significand is masked to bits 0 to 51 and `1 << 52` is bit 52, so the operands share no bit. |
| `src/identify.rs:84:28` (`positive_last`) | `<` to `<=` | the `find` before it keeps only `c != 0`, so `c <= 0` and `c < 0` agree on every value that reaches the closure. |
| `src/pslq.rs:197:20` (`State<T>::step`) | `+` to `*` | with `r * 1` the loop also reduces row `r` against columns `j < r`, but those entries are the entries of the former row `r + 1`, which the reduction of the step before already brought to quotient zero, so `reduce` returns at `q == 0`; for `r == 0` the extra pass has an empty `j` range. |
| `src/pslq.rs:238:38` (`State<T>::relation`) | `*` to `/` | `sign` is the `signum` of a nonzero coefficient (a relation column of `B` is never all zero because `B` is unimodular), so it is `1` or `-1` and `x * sign == x / sign`. |
| `src/quadratic.rs:114:24` (`quadratic_cf`) | `>` to `>=` | the only extra value `>=` rejects is `d == 2^40 == (2^20)^2`, which the test `s * s == d` on the same line already rejects. |
| `src/quadratic.rs:159:42` (`quadratic_step`) | `<` to `<=` | `q` is never zero: `quadratic_cf` rejects `q == 0` and each next `q` is `(d - p*p) / q` with `d` nonsquare, so `d - p*p != 0`. |
| `src/quadratic.rs:160:18` (`quadratic_step`) | `>` to `>=` | `q` is never zero, for the reason in the row above. |
| `src/quadratic.rs:274:49` (`pell_general`) | `>` to `>=` | `pp == nqq` with `pp.abs_diff(nqq) == magnitude` needs `magnitude == 0`, and line 255 rejects `c == 0`. |
| `src/quadratic.rs:274:62` (`pell_general`) | `>` to `>=` | line 255 rejects `c == 0`, so `c >= 0` and `c > 0` agree on every value that reaches line 274. |
| `src/rational.rs:156:32` (`bezout_left`) | `-` to `+` | the line updates `old_t` and `t`, and `old_t` is never read after the loop: only `old_r` and `old_s` give the result. |
| `src/rational.rs:156:36` (`bezout_left`) | `*` to `+` | the line updates `old_t` and `t`, and `old_t` is never read after the loop: only `old_r` and `old_s` give the result. |
| `src/rational.rs:158:25` (`bezout_left`) | `<` to `<=` | `r` starts at `q > 0` and each later `r` is a `rem_euclid`, so the final `old_r` (the gcd) is positive. |
| `src/rational.rs:158:25` (`bezout_left`) | `<` to `==` | the final `old_r` is the positive gcd, so `old_r == 0` and `old_r < 0` are both false. |
| `src/rational.rs:158:31` (`bezout_left`) | delete `-` | the final `old_r` is positive, so the `-1` branch is never taken. |
| `src/rational.rs:159:20` (`bezout_left`) | `*` to `/` | `sign` is always `1` (see line 158), and `x * 1 == x / 1`. |
| `src/rational.rs:343:32` (`simplest_between_cf`) | `<` to `<=` | `hi > 0` here (line 334 recurses on `hi <= 0`), so `last_integer >= 0`, and `last_integer == 0` gives `first_integer <= 0`, which the branch before takes. |
| `src/rational.rs:343:32` (`simplest_between_cf`) | `<` to `==` | `last_integer >= 0` here, and `last_integer == 0` is taken by the branch before, so the branch is never reached in either form. |
| `src/float.rs:241:28` (`integral_to_i64`) | `<` to `<=` | the line is `exponent < 1075`, and at `exponent == 1075` both branches give `significand` (a shift by zero). |

## Mutants with a test run over 120 seconds

The row changes no code; the loops below have no iteration limit, and each mutation can make
them run with no end. These are reported in the answer of the row.

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/quadratic.rs:38:19` (`sqrt_cf`) | `*` to `+` | none: the `loop` stops only at the test `a == 2 * root`; with `a == 2 + root` the test is false for each term when `root != 2` (every term is at most `2 * root`, and the terms of one period other than the last are below `root + 2` only by chance), so the loop runs with no end. |
| `src/quadratic.rs:130:16` (`quadratic_cf`) | `!=` to `==` | none: the Floyd loops have no counter; the first loop exits at once with `slow != fast`, and the preperiod loop at line 136 then steps both by one, so they never meet. |
| `src/quadratic.rs:136:16` (`quadratic_cf`) | `!=` to `==` | none: the loop exits at once, and the period loop at line 143 then counts until a meet of points not on a common cycle phase, which may never come. |
| `src/quadratic.rs:143:16` (`quadratic_cf`) | `!=` to `==` | none: for period 1, `fast == slow` stays true and the loop runs with no end. |
| `src/rational.rs:312:21` (`simplest`) | `<` to `>` | none: the `loop` stops only at a terminal term; with the changed test the descent can leave the interval and a terminal term may never come. |
