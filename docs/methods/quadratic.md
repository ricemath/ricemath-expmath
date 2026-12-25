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
2. Run the complete-quotient recurrence in exact integers and store each term.
3. Detect the repeat of a complete quotient to find the pre-period and the period.

**Valid range and errors.** `InvalidInput` `"d"`, `"q"`, `"p"`.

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
3. Multiply by the unit `k - 1` times in checked integers: `x' = x x_1 + n y y_1`, `y' = x y_1 + y x_1`.

**Valid range and errors.** `InvalidInput` `"n"`, `"k"`; `NoValue` when a value is outside `u64`.

**Source.** No source was read for this method. The steps above come from the code.

## pell_general

**What it calculates.** The primitive positive solutions of `x^2 - n y^2 = c` up to the fundamental Pell denominator.

**Steps in the code.**

1. Check `n` and `c`.
2. Find the fundamental Pell solution.
3. Search the candidate `y` values within the bound that the fundamental solution gives and keep the primitive pairs (`gcd(x, y) = 1`) with `x^2 - n y^2 = c`.
4. Write at most `out.len()` pairs; return the count.

**Valid range and errors.** `InvalidInput` `"n"`, `"c"`; `NoValue` when the fundamental solution is outside `u64`.

**Source.** No source was read for this method. The steps above come from the code.

## pell_general_next

**What it calculates.** The next solution of the same class: `(x + y sqrt(n))` times the fundamental unit.

**Steps in the code.**

1. Check `n >= 2` is not a square and `y > 0`.
2. Find the fundamental solution `(x_1, y_1)` with `pell`.
3. `x' = x x_1 + n y y_1`, `y' = x y_1 + y x_1` in checked integers.

**Valid range and errors.** `InvalidInput` `"n"`, `"y"`; `NoValue` when a value is outside `u64`.

**Source.** No source was read for this method. The steps above come from the code.
