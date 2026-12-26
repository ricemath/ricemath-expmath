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

**Derivation:** the norm of the convergents, using the states of `sqrt_cf` (`P_k`, `Q_k`) and the convergents of `convergents` (`p_k`, `q_k`, with `p_k q_(k-1) - p_(k-1) q_k = (-1)^(k+1)`).
1. The value. By the claim of `convergents` with `t = x_(k+1) = (P + sqrt(n))/Q`, where `P = P_(k+1)` and `Q = Q_(k+1)`: `sqrt(n) = (p_k x_(k+1) + p_(k-1)) / (q_k x_(k+1) + q_(k-1))`. Multiply out: `sqrt(n) (q_k (P + sqrt(n)) + q_(k-1) Q) = p_k (P + sqrt(n)) + p_(k-1) Q`. As `sqrt(n)` is irrational, the rational parts and the parts with `sqrt(n)` are equal: `n q_k = p_k P + p_(k-1) Q` and `p_k = q_k P + q_(k-1) Q`.
2. Hence `p_k^2 - n q_k^2 = p_k (q_k P + q_(k-1) Q) - q_k (p_k P + p_(k-1) Q) = Q (p_k q_(k-1) - p_(k-1) q_k) = (-1)^(k+1) Q_(k+1)`.
3. So `p_k^2 - n q_k^2 = +-1` exactly when `Q_(k+1) = 1`. By step 6 of `sqrt_cf`, `Q_j = 1` (`j >= 1`) exactly when `P_j = a0`, i.e. `a_j = 2 a0`, i.e. `j` is a multiple of the period `r` (and `Q_0 = 1`). So the solutions of `x^2 - n y^2 = +-1` among the convergents are `k = m r - 1` (`m >= 1`), with the sign `(-1)^(m r)`.
4. Every positive solution of `x^2 - n y^2 = +-1` is a convergent. This is Legendre's theorem as used here: if `|x/y - sqrt(n)| < 1/(2 y^2)`, then `x/y` is a convergent of `sqrt(n)`. For a solution, `|x/y - sqrt(n)| = 1/(y (x + y sqrt(n))) < 1/(2 y^2)` because `x + y sqrt(n) > 2 y` (for `n >= 4` as `x > 0`; for `n = 2, 3` by the residual `x^2 = n y^2 -+ 1`).
5. The least solution of `+1`: the convergent index `k = m r - 1` with the least `m` such that `(-1)^(m r) = 1`: `m = 1` for even `r`, `m = 2` for odd `r`. The code takes `count = r` or `2 r` terms, which is the convergent of index `count - 1`; the convergents grow with `k`, so it is the least.
6. All solutions are powers of the least one `e = x_1 + y_1 sqrt(n)`: let `s = x + y sqrt(n)` with `x, y > 0` be a solution of norm 1 and `m` with `e^m <= s < e^(m+1)`. The number `s e^(-m) = s (x_1 - y_1 sqrt(n))^m` is again `x' + y' sqrt(n)` with integers, and it has norm 1 because the norm is multiplicative (`(a + b sqrt(n))(c + d sqrt(n))` has norm `N N'`: expand `(ac + n b d)^2 - n (ad + bc)^2 = (a^2 - n b^2)(c^2 - n d^2)`). Also `1 <= s e^(-m) < e`, so `x' - y' sqrt(n) = 1/(x' + y' sqrt(n)) in (0, 1]`, so `x' > 0`, `y' >= 0`. If `y' > 0` this is a positive solution smaller than `e`; this contradicts the choice of `e`. So `y' = 0`, `x' = 1`, and `s = e^m`.

**Source.** Derived here; no outside source is needed.

## quadratic_cf

**What it calculates.** The continued fraction of `(p + sqrt(d)) / q`: terms, pre-period and period.

**Steps in the code.**

1. Check `d` is not a square and `d <= 2^40`, `0 < |q| <= 2^20`, `|p| <= 2^20`, and `q` divides `d - p^2`.
2. Each step maps the state `(P, Q)` to the term `a = floor((P + sqrt(d)) / Q)` and the next state `(a Q - P, (d - (a Q - P)^2) / Q)`, in exact `i128` integers (a negative `Q` uses the floor of the irrational part).
3. Find the pre-period and the period with Floyd's cycle detection on the states.
4. Write the first `preperiod + period` terms (at most `terms.len()`); return `(preperiod, period)`.

**Valid range and errors.** `InvalidInput` `"d"`, `"q"`, `"p"`; `NoValue` when a term is outside `i64`.

**Derivation:** the state map of `sqrt_cf` (steps 1 and 2 there) applies to `x_0 = (p + sqrt(d))/q` when `q` divides `d - p^2`: then the states stay integer and the next state is `(a Q - P, (d - (a Q - P)^2)/Q)`, which is the formula in step 2 of the code. The input check `q | d - p^2` is exactly the condition of step 1 of `sqrt_cf`.
1. The state of `x_k` determines `x_k`, and `x_k` determines every later term. So when the state `s_i` equals `s_j` (`i < j`), then `a_(i+t) = a_(j+t)` for all `t >= 0`, and the sequence of terms is periodic from `i`. Conversely, equal terms from equal complete quotients have equal states, because `(P, Q)` are read from `x_k` (`x_k = (P + sqrt(d))/Q` is unique for `sqrt(d)` irrational). So the first repeat of a state gives the pre-period (the index of the first state of the cycle) and the period (the length of the cycle).
2. Existence of a repeat. For a negative `Q` the code takes the floor of the irrational part (`a = floor((P + sqrt(d))/Q)` with sign handled), and the states are in a finite set after at most one step, by the bounds of step 4 of `sqrt_cf` (for `k >= 1`, `0 < P < sqrt(d)` and `0 < Q < 2 sqrt(d)`, so the pre-period is at most 1 for a state that is not yet reduced, and the repeat comes within `2 d` states).
3. Floyd's method finds the cycle without a table. Let `s_i` be the sequence of states. Step A: move a slow pointer by one and a fast pointer by two until they are equal; both are then in the cycle. Step B: set the slow pointer to `s_0`, move both by one until equal: the meeting index is the pre-period `mu` (the distance from `s_0` to the cycle entry equals the distance from the meeting point to the entry, modulo the cycle length). Step C: move one pointer by one until it meets the other again: the count is the period `lambda`. The code then writes the first `mu + lambda` terms (at most `terms.len()`) and returns `(mu, lambda)`.

**Source.** Derived here; no outside source is needed.

## pell_negative

**What it calculates.** The smallest positive `(x, y)` with `x^2 - n y^2 = -1`.

**Steps in the code.**

1. Reject a perfect square.
2. Find the period of `sqrt_cf`; an even period gives `NoValue` (no solution).
3. Take the convergent after one period (`period` terms).

**Valid range and errors.** `InvalidInput` `"n"`; `NoValue` for an even period or a value outside `u64`.

**Derivation:** by steps 2 and 3 of `pell`, `p_k^2 - n q_k^2 = (-1)^(k+1) Q_(k+1)` and `Q_(k+1) = 1` exactly for `k + 1 = m r`, so the sign is `(-1)^(m r)`. It is `-1` for some `m` exactly when `r` is odd, and then the least solution has `m = 1` (all solutions of norm `-1` are convergents by step 4 of `pell`). The convergent of `r` terms has index `r - 1`, so the code returns it. For an even `r`, `(-1)^(m r) = +1` for all `m`, so no convergent has norm `-1`, and by step 4 of `pell` no solution exists: `NoValue`.

**Source.** Derived here; no outside source is needed.

## pell_nth

**What it calculates.** The `k`-th positive solution `(x_k, y_k)` with `x_k + y_k sqrt(n) = (x_1 + y_1 sqrt(n))^k`.

**Steps in the code.**

1. Check `n` is not a square and `k >= 1`.
2. Find `(x_1, y_1)` with `pell`.
3. Start from `(x, y) = (1, 0)` and repeat `k` times: `x' = x_1 x + n y_1 y`, `y' = x_1 y + y_1 x` in checked `u128`, each result checked to fit `u64`.

**Valid range and errors.** `InvalidInput` `"n"`, `"k"`; `NoValue` when a value is outside `u64`.

**Derivation:** step 6 of `pell` shows that every positive solution is `e^m` with `e = x_1 + y_1 sqrt(n)`, and `e^m` is a solution for each `m >= 1` because the norm is multiplicative. Write `e^k = x_k + y_k sqrt(n)`. Then `e^(k+1) = e^k e = (x_k + y_k sqrt(n))(x_1 + y_1 sqrt(n)) = (x_1 x_k + n y_1 y_k) + (x_k y_1 + x_1 y_k) sqrt(n)`. The code starts from `(1, 0)` (`e^0 = 1`) and repeats this step `k` times, so the result is `(x_k, y_k)`; since `sqrt(n)` is irrational the pair `(x_k, y_k)` is determined by the number `e^k`. The values grow strictly (`x_1 >= 2`, `y_1 >= 1`), so the `k`-th positive solution is the `k`-th power, and an overflow check is the only error.

**Source.** Derived here; no outside source is needed.

## pell_general

**What it calculates.** The primitive positive solutions of `x^2 - n y^2 = c` up to the fundamental Pell denominator.

**Steps in the code.**

1. Check `n` is nonsquare and at least 2, and `0 < c^2 < n`.
2. Find the fundamental Pell solution with `pell`.
3. Run the convergents `p / q` of `sqrt(n)` (checked `u128`) until the pair equals the fundamental solution.
4. Count each convergent with `|p^2 - n q^2| = |c|` and the sign of `c`; store the first `out.len()` of them in `out`; return the count.

**Valid range and errors.** `InvalidInput` `"n"`, `"c"` (needs `0 < c*c < n`); `NoValue` when the fundamental solution or a residual is outside range.

**Partial derivation (the function stays in the gap list).** Each listed pair `(p, q)` has the residual `p^2 - n q^2` of absolute value `|c|` and the sign of `c`, and the code tests this in `u128`, so every value that it writes is a solution. A solution `x + y sqrt(n)` with `|c| < sqrt(n)` and positive `x`, `y` is a convergent (Legendre's theorem as in step 4 of `pell`: `|x/y - sqrt(n)| = |c|/(y (x + y sqrt(n)))`). That the list up to the fundamental pair holds one member of every class (the step by one period is a multiplication by the fundamental unit) is not derived here.

**Source.** Not complete: see the gap list.

## pell_general_next

**What it calculates.** The next solution of the same class: `(x + y sqrt(n))` times the fundamental unit.

**Steps in the code.**

1. Check `n >= 2` is not a square and `y > 0`.
2. Find the fundamental solution `(x_1, y_1)` with `pell`.
3. `x' = x x_1 + n y y_1`, `y' = x y_1 + y x_1` in checked `u128`; each must fit `u64`.

**Valid range and errors.** `InvalidInput` `"n"`, `"y"`; `NoValue` when a value is outside `u64`.

**Derivation:** let `s = x + y sqrt(n)` with `x^2 - n y^2 = c`, and `e = x_1 + y_1 sqrt(n)` with norm 1. The norm is multiplicative (`(a^2 - n b^2)(c'^2 - n d^2) = (a c' + n b d)^2 - n (a d + b c')^2`, by expanding both sides), so `s e` has norm `c * 1 = c`: `(x x_1 + n y y_1)^2 - n (x y_1 + y x_1)^2 = c`. The code computes the pair `(x', y') = (x x_1 + n y y_1, x y_1 + y x_1)`. For `x >= 0`, `y > 0` and `x_1 >= 2`, `y_1 >= 1`: `y' = x y_1 + y x_1 >= 2 y > y`, so the denominator grows and the new solution is a different one of the same class. The input residual is not checked: the identity holds for any `(x, y)` and any `c`, which is why `x = 0` is accepted.

**Source.** Derived here; no outside source is needed.
