# Methods of `quadratic`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## sqrt_cf

**What it calculates.** The period of the continued fraction of `sqrt(n)` (without the integer part `a0`).

**Steps in the code.**

1. `a0 = isqrt(n)`; a perfect square returns `(a0, 0)`.
2. Start `m = 0`, `d = 1`, `a = a0`.
3. Repeat: `m = d a - m`, `d = (n - m^2) / d`, `a = (a0 + m) / d`; store `a`; stop when `a = 2 a0`.

**Valid range and errors.** No error. Terms beyond the length of `terms` are counted but not stored.

**Derivation:** the state `(m, d)` is the pair `(P, Q)` of the complete quotient `x_k = (P_k + sqrt(n)) / Q_k`, with `x_0 = sqrt(n)`, `P_0 = 0`, `Q_0 = 1`. The same derivation serves `quadratic_cf` with `D` for `n`.
1. Closed form. Let `Q_k` divide `D - P_k^2` (true at the start; for `quadratic_cf` it is the check of the input), and `a_k = floor(x_k)`. Then `x_k - a_k = (sqrt(D) - P_(k+1)) / Q_k` with `P_(k+1) = a_k Q_k - P_k`. Taking the reciprocal and multiplying by `sqrt(D) + P_(k+1)`: `x_(k+1) = 1/(x_k - a_k) = Q_k (sqrt(D) + P_(k+1)) / (D - P_(k+1)^2) = (P_(k+1) + sqrt(D)) / Q_(k+1)` with `Q_(k+1) = (D - P_(k+1)^2) / Q_k`. These are the lines `m = d a - m` and `d = (n - m^2)/d` of the code.
2. Whole numbers. `D - P_(k+1)^2 = (D - P_k^2) - a_k Q_k (a_k Q_k - 2 P_k)`, and both terms are multiples of `Q_k`; so `Q_(k+1)` is an integer, and it is not 0 because `D` is not a square (`sqrt(D)` is irrational). So the state stays integer and `Q_(k+1)` again divides `D - P_(k+1)^2`.
3. The term. `a_k = floor((P_k + sqrt(D))/Q_k)`. For `Q_k > 0` and `P_k` an integer, `floor((P_k + sqrt(D))/Q_k) = floor((P_k + floor(sqrt(D)))/Q_k)` because `Q_k` is an integer and `sqrt(D)` is not: so the code can use `a = (a0 + m)/d` in integer arithmetic.
4. Bounds. Write `x'_k = (P_k - sqrt(D))/Q_k` for the conjugate. For `k >= 1`: `a_(k-1) >= 1`; for `k = 1` the conjugate of `x_0 = sqrt(n)` is `-sqrt(n) < -1`; in all cases `x'_(k-1) < 0`. From `x_(k-1) = a_(k-1) + 1/x_k` and its conjugate `x'_(k-1) = a_(k-1) + 1/x'_k` follows `1/x'_k = x'_(k-1) - a_(k-1) < -1` so `-1 < x'_k < 0`; and `x_k > 1`. Then `x_k - x'_k = 2 sqrt(D)/Q_k > 0` gives `Q_k > 0`, and `> 1` gives `Q_k < 2 sqrt(D)`; `x_k + x'_k = 2 P_k/Q_k > 0` gives `P_k > 0`; `x'_k < 0` gives `P_k < sqrt(D)`. So `0 < P_k < sqrt(D)`, `0 < Q_k < 2 sqrt(D)`: finitely many states, and a state repeats.
5. Pure period. The map `x_k -> x_(k+1)` is injective on such states: `a_k` is the only integer with `-1/x'_(k+1) - 1 < a_k < -1/x'_(k+1)` (the end points differ by 1 and are irrational), and then `x_k = a_k + 1/x_(k+1)`. So the first repeated state is the first state of the sequence from `k = 1`, and the terms `a_1, a_2, ...` are purely periodic. The period is the distance to the first equal state.
6. The end of the period for `sqrt(n)`. The state `(P, Q) = (a0, 1)`, i.e. `x = a0 + sqrt(n)`, is reduced (`-1 < a0 - sqrt(n) < 0`), and `x_0 = sqrt(n) = x - a0`, so the state after it is `1/(sqrt(n) - a0) = x_1`. So `a0 + sqrt(n)` closes the period, and its term is `2 a0`. Conversely, if `a_k = 2 a0` for `k >= 1`, then `2 a0 <= (P_k + sqrt(n))/Q_k` with `P_k <= a0` and `Q_k >= 1`; for `Q_k >= 2` the right side is below `(a0 + sqrt(n))/2 < a0 + 1 <= 2 a0` (as `a0 >= 1`), which is wrong; so `Q_k = 1`, and `P_k > 2 a0 - sqrt(n) > a0 - 1` gives `P_k = a0`. So the first term `2 a0` is exactly the end of the period, which is the stop rule of the code; a square (`n = a0^2`) gives `Q_1 = 0`, which the code handles first with the answer `(a0, 0)`.

**Source.** Derived here; no outside source is needed.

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
