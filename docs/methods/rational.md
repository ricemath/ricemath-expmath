# Methods of `rational`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## farey_neighbors

**What it calculates.** The left and right neighbours of `p / q` in the Farey sequence of order `n`.

**Steps in the code.**

1. Check `q > 0`, `p` reduced with `|p| <= 2^31`, and `q <= n <= 2^31`.
2. Left neighbour: the extended Euclid algorithm gives `(a, b)` with denominator `b` in `1..=q` and `p b - a q = 1`.
3. Move to the largest denominator not above `n`: `t = (n - b) / q`, neighbour `(a + t p) / (b + t q)`.
4. The right neighbour is the same construction applied to `-p / q`, with sign changes.

**Valid range and errors.** `InvalidInput` `"q"`, `"p"`, `"n"`; `NoValue` when a result leaves the output type.

**Source.** No source was read for this method. The steps above come from the code.

## simplest_between

**What it calculates.** The reduced fraction with the smallest denominator strictly between two fractions.

**Steps in the code.**

1. Check `q1 > 0`, `q2 > 0`, both numerators have magnitude at most `2^31`, and `p1/q1 < p2/q2`.
2. When the interval lies at or below 0, solve the mirrored interval and negate.
3. When an integer lies strictly inside, return the integer nearest 0.
4. Otherwise a continued-fraction search on the two endpoints finds the fraction with the smallest denominator.

**Valid range and errors.** `InvalidInput` `"q1"`, `"q2"`, `"p1"`, `"p2"`.

**Source.** No source was read for this method. The steps above come from the code.

## best_rational

**What it calculates.** The reduced fraction nearest to the exact value of `x` with denominator at most `max_den`.

**Steps in the code.**

1. Check `x` finite, `1 <= max_den <= 2^31`, and `x = 0` or `2^-30 <= |x| < 2^30`.
2. Write `x = m / 2^s`; when `2^s <= max_den` return `(m, 2^s)` reduced.
3. Euclid on `(m, 2^s)`; form convergents `p_k / q_k` while `q_k <= max_den`.
4. With `p1/q1` the last allowed convergent and `p0/q0` the one before, `t = (max_den - q0) / q1`; the semiconvergent is `(p0 + t p1) / (q0 + t q1)`.
5. Return the one of the two nearer to `x` (compare in `i128`); a tie goes to the smaller denominator, then numerator.

**Valid range and errors.** `InvalidInput` `"x"`, `"max_den"`; `NoValue` outside the range.

**Source.** No source was read for this method. The steps above come from the code.

## rational_within

**What it calculates.** The fraction with the smallest denominator in `[x - tol, x + tol]`.

**Steps in the code.**

1. Check `x` finite, `tol` finite with `2^-30 <= tol <= 2^30`, and the range of `x`.
2. Write both ends as exact fractions over a common power of two.
3. Find the simplest fraction by the continued-fraction loop: `f = floor(lo)`; `f` if `lo == f`, else `f + 1` if `f + 1 <= hi`, else `f + 1 / r` with `r` the simplest fraction in `[1/(hi - f), 1/(lo - f)]`.
4. For denominator one, take the integer nearest `x` (a tie to the smaller).

**Valid range and errors.** `InvalidInput` `"x"`, `"tol"`; `NoValue` outside the range.

**Source.** No source was read for this method. The steps above come from the code.
