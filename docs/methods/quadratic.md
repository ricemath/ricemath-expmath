# Methods of `quadratic`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## sqrt_cf

**What it calculates.** The period of the continued fraction of `sqrt(n)` (without the integer part `a0`).

**Steps in the code.**

1. `a0 = isqrt(n)`; a perfect square returns `(a0, 0)`.
2. Start `m = 0`, `d = 1`, `a = a0`.
3. Repeat: `m = d a - m`, `d = (n - m^2) / d`, `a = (a0 + m) / d`; store `a`; stop when `a = 2 a0`.

**Valid range and errors.** No error. Terms beyond the length of `terms` are counted but not stored.

**Source.** No source was read for this method. The steps above come from the code.

## pell

**What it calculates.** The smallest positive `(x, y)` with `x^2 - n y^2 = 1`.

**Steps in the code.**

1. Reject a perfect square (`InvalidInput` `"n"`).
2. Find the period `r` of `sqrt_cf`; use `r` terms when `r` is even, else `2 r`.
3. Build the convergent of that many terms with checked `u128` arithmetic.

**Valid range and errors.** `InvalidInput` `"n"`; `NoValue` when a value is outside `u64`.

**Source.** No source was read for this method. The steps above come from the code.

## quadratic_cf

**What it calculates.** The continued fraction of `(p + sqrt(d)) / q`: terms, pre-period and period.

**Steps in the code.**

1. Check `d` is not a square and `d <= 2^40`, `0 < |q| <= 2^20`, `|p| <= 2^20`, and `q` divides `d - p^2`.
2. Each step maps the state `(P, Q)` to the term `a = floor((P + sqrt(d)) / Q)` and the next state `(a Q - P, (d - (a Q - P)^2) / Q)`, in exact `i128` integers (a negative `Q` uses the floor of the irrational part).
3. Find the pre-period and the period with Floyd's cycle detection on the states.
4. Write the first `preperiod + period` terms (at most `terms.len()`); return `(preperiod, period)`.

**Valid range and errors.** `InvalidInput` `"d"`, `"q"`, `"p"`; `NoValue` when a term is outside `i64`.

**Source.** No source was read for this method. The steps above come from the code.

## pell_negative

**What it calculates.** The smallest positive `(x, y)` with `x^2 - n y^2 = -1`.

**Steps in the code.**

1. Reject a perfect square.
2. Find the period of `sqrt_cf`; an even period gives `NoValue` (no solution).
3. Take the convergent after one period (`period` terms).

**Valid range and errors.** `InvalidInput` `"n"`; `NoValue` for an even period or a value outside `u64`.

**Source.** No source was read for this method. The steps above come from the code.

## pell_nth

**What it calculates.** The `k`-th positive solution `(x_k, y_k)` with `x_k + y_k sqrt(n) = (x_1 + y_1 sqrt(n))^k`.

**Steps in the code.**

1. Check `n` is not a square and `k >= 1`.
2. Find `(x_1, y_1)` with `pell`.
3. Start from `(x, y) = (1, 0)` and repeat `k` times: `x' = x_1 x + n y_1 y`, `y' = x_1 y + y_1 x` in checked `u128`, each result checked to fit `u64`.

**Valid range and errors.** `InvalidInput` `"n"`, `"k"`; `NoValue` when a value is outside `u64`.

**Source.** No source was read for this method. The steps above come from the code.

## pell_general

**What it calculates.** The primitive positive solutions of `x^2 - n y^2 = c` up to the fundamental Pell denominator.

**Steps in the code.**

1. Check `n` is nonsquare and at least 2, and `0 < c^2 < n`.
2. Find the fundamental Pell solution with `pell`.
3. Run the convergents `p / q` of `sqrt(n)` (checked `u128`) until the pair equals the fundamental solution.
4. Count each convergent with `|p^2 - n q^2| = |c|` and the sign of `c`; store the first `out.len()` of them in `out`; return the count.

**Valid range and errors.** `InvalidInput` `"n"`, `"c"` (needs `0 < c*c < n`); `NoValue` when the fundamental solution or a residual is outside range.

**Source.** No source was read for this method. The steps above come from the code.

## pell_general_next

**What it calculates.** The next solution of the same class: `(x + y sqrt(n))` times the fundamental unit.

**Steps in the code.**

1. Check `n >= 2` is not a square and `y > 0`.
2. Find the fundamental solution `(x_1, y_1)` with `pell`.
3. `x' = x x_1 + n y y_1`, `y' = x y_1 + y x_1` in checked `u128`; each must fit `u64`.

**Valid range and errors.** `InvalidInput` `"n"`, `"y"`; `NoValue` when a value is outside `u64`.

**Source.** No source was read for this method. The steps above come from the code.
