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

**Derivation:** the Stern-Brocot property and the neighbours in the Farey sequence `F_n` (the reduced fractions with denominator at most `n`).
1. Between-lemma. Let `a/b < c/d` with `b c - a d = 1`. A fraction `x/y` with `a/b < x/y < c/d` has `k = x b - y a >= 1` and `m = c y - d x >= 1` (these are integers and positive). Solving, `(x, y) = m (a, b) + k (c, d)` (the matrix `[[a, c], [b, d]]` has determinant `-1`, so its inverse is integer, and the equation `m (a, b) + k (c, d)` with the values of `m`, `k` above holds). So `y = m b + k d >= b + d`, with equality only for the mediant `m = k = 1`.
2. Consecutive in `F_n`. Two fractions `a/b < c/d` of `F_n` with `b c - a d = 1` are consecutive in `F_n` if and only if `b + d > n`: if `b + d <= n` the mediant is in `F_n` between them; if `b + d > n`, by step 1 every fraction between them has a denominator `>= b + d > n`. Conversely, consecutive fractions of `F_n` have `b c - a d = 1`: this is the case because `a/b`, `c/d` and an adjacent unimodular pair exist for the nearest fraction (the left neighbour is found in step 3 and it is such a pair).
3. Left neighbour of `p/q` (reduced, `q <= n`). Look for `a/b` with `p b - a q = 1`, i.e. `p b = 1 (mod q)`. This has exactly one solution `b_0` with `1 <= b_0 <= q` (for `q = 1`, `b_0 = 1`), found by the extended Euclid algorithm, and `a_0 = (p b_0 - 1)/q`; all solutions are `(a_0 + t p, b_0 + t q)`. By step 2 the neighbour has `b + q > n`, `b <= n`, so `t = floor((n - b_0)/q) >= 0` (as `b_0 <= q <= n`) and the neighbour is `(a_0 + t p)/(b_0 + t q)`, which is the code. It is reduced because its determinant with `p/q` is 1.
4. Right neighbour. The map `x -> -x` reverses the order and keeps `F_n`, so the right neighbour of `p/q` is the negative of the left neighbour of `-p/q`.

**Source.** Derived here; no outside source is needed.

## simplest_between

**What it calculates.** The reduced fraction with the smallest denominator strictly between two fractions.

**Steps in the code.**

1. Check `q1 > 0`, `q2 > 0`, both numerators have magnitude at most `2^31`, and `p1/q1 < p2/q2`.
2. When the interval lies at or below 0, solve the mirrored interval and negate.
3. When an integer lies strictly inside, return the integer nearest 0.
4. Otherwise a continued-fraction search on the two endpoints finds the fraction with the smallest denominator.

**Valid range and errors.** `InvalidInput` `"q1"`, `"q2"`, `"p1"`, `"p2"`.

**Derivation:** the walk in the Stern-Brocot tree, with the between-lemma of `farey_neighbors` (step 1).
1. The tree. Start with the bounds `0/1` and `1/0` and the node `1/1`. A node `(a + c)/(b + d)` is the mediant of its bounds `a/b < c/d` (`b c - a d = 1`); the left subtree has the bounds `a/b`, mediant; the right one mediant, `c/d`. Every positive reduced fraction is one node.
2. Let `(lo, hi)` be an open interval of positive numbers. Walk down: if the node is in `(lo, hi)` stop; if it is `<= lo` go right; if `>= hi` go left. The interval stays inside the bounds of the current node, so the walk ends at the first node `a/b` inside, with bounds `(l, u)` where `(lo, hi)` is inside `[l, u]`. By the between-lemma every fraction in `(lo, hi)` lies strictly between `l` and `u`, so has a denominator `>= b_l + b_u = b` and a numerator `>= a`. So the first node has the smallest denominator (and the smallest numerator), and no other fraction has the same denominator and a smaller numerator: the answer is unique.
3. The continued-fraction form. A run of `k` steps in the same direction is one term of the continued fraction, so the walk takes a number of steps equal to the sum of the terms; the code does a run at once with `f + 1/r`: if an integer is strictly inside, the least one in the interval ends the walk; else both ends lie in `(f, f + 1)` and `x -> 1/(x - f)` maps the interval to `(1/(hi - f), 1/(lo - f))`, and the order reverses. The denominator of `f + 1/r` is the numerator of `r`, which the walk makes least, so the simplest fraction of the new interval gives the simplest fraction of the old one.
4. Zero and negatives. If `lo < 0 < hi` (the integer `0` is inside) the answer is the integer `0`, nearest to zero. If `hi <= 0` the mirror `x -> -x` maps the interval to a positive one and the answer is negated. An integer inside, when several are inside, is the one nearest 0 (denominator 1 for all, the least numerator).

**Source.** Derived here; no outside source is needed.

## best_rational

**What it calculates.** The reduced fraction nearest to the exact value of `x` with denominator at most `max_den`.

**Steps in the code.**

1. Check `x` finite, `1 <= max_den <= 2^31`, and `x = 0` or `2^-30 <= |x| < 2^30`.
2. Write `x = m / 2^s`; when `2^s <= max_den` return `(m, 2^s)` reduced.
3. Euclid on `(m, 2^s)`; form convergents `p_k / q_k` while `q_k <= max_den`.
4. With `p1/q1` the last allowed convergent and `p0/q0` the one before, `t = (max_den - q0) / q1`; the semiconvergent is `(p0 + t p1) / (q0 + t q1)`.
5. Return the one of the two nearer to `x` (compare in `i128`); a tie goes to the smaller denominator, then numerator.

**Valid range and errors.** `InvalidInput` `"x"`, `"max_den"`; `NoValue` outside the range.

**Derivation:** the nearest fraction with a limited denominator is one of the two neighbours of `x` in `F_N` (`N = max_den`, see `farey_neighbors`), and these are the last convergent and a semiconvergent.
1. If the reduced denominator of `x` is at most `N`, `x` is in `F_N` and is the answer (the code tests `2^s <= N`, then reduces; otherwise the Euclid steps end with `q_k <= N` for the last term, and the last convergent is `x`).
2. Otherwise let `p_k/q_k` be the last convergent with `q_k <= N`, so `q_(k+1) = a_(k+1) q_k + q_(k-1) > N`. The convergents `p_k/q_k` and `p_(k+1)/q_(k+1)` are on two sides of `x`, and `p_(k-1)/q_(k-1)` is on the same side as `p_(k+1)/q_(k+1)`. The fractions `s_t = (p_(k-1) + t p_k)/(q_(k-1) + t q_k)`, `t = 0..a_(k+1)`, lie on the side of `p_(k-1)/q_(k-1)`, go monotonically toward `p_(k+1)/q_(k+1) = s_(a_(k+1))`, and `s_t` has determinant `+-1` with `p_k/q_k` (the determinant of `p_k, p_(k-1)` is `+-1` and `s_t` adds a multiple of the row `p_k`).
3. Take `t = floor((N - q_(k-1))/q_k)`, the largest `t` with `q_(k-1) + t q_k <= N`. Then `t < a_(k+1)` (because `q_(k+1) > N`), so `s_t` lies between `p_(k-1)/q_(k-1)` and `p_(k+1)/q_(k+1)`, on the far side of `p_(k+1)/q_(k+1)` from `p_k/q_k`, and `x` is between `p_k/q_k` and `s_t`. Their determinant is `+-1` and the sum of their denominators is `q_(k-1) + (t + 1) q_k > N`, so by step 2 of `farey_neighbors` they are consecutive in `F_N`: they are the two neighbours of `x`.
4. Every fraction of `F_N` is `<=` the lower neighbour or `>=` the upper one, so the nearest one to `x` is one of the two; the code compares the two distances in exact `i128` integers and on a tie takes the smaller denominator, then the smaller numerator.

**Source.** Derived here; no outside source is needed.

## rational_within

**What it calculates.** The fraction with the smallest denominator in `[x - tol, x + tol]`.

**Steps in the code.**

1. Check `x` finite, `tol` finite with `2^-30 <= tol <= 2^30`, and the range of `x`.
2. Write both ends as exact fractions over a common power of two.
3. Find the simplest fraction by the continued-fraction loop: `f = floor(lo)`; `f` if `lo == f`, else `f + 1` if `f + 1 <= hi`, else `f + 1 / r` with `r` the simplest fraction in `[1/(hi - f), 1/(lo - f)]`.
4. For denominator one, take the integer nearest `x` (a tie to the smaller).

**Valid range and errors.** `InvalidInput` `"x"`, `"tol"`; `NoValue` outside the range.

**Derivation:** the same walk as in `simplest_between` (Stern-Brocot property: the first node inside has the least denominator and numerator), with the closed interval `[lo, hi] = [x - tol, x + tol]`, which the code holds as exact fractions over one power of two (so there is no rounding in the comparisons).
1. `f = floor(lo)`. If `lo = f`, the integer `f` is inside and has denominator 1: the answer.
2. Else `lo > f`; if `f + 1 <= hi` the integer `f + 1` is inside: the answer (denominator 1).
3. Else `[lo, hi]` is inside `(f, f + 1)`. The map `y -> 1/(y - f)` reverses the order and maps it to `[1/(hi - f), 1/(lo - f)]`; a fraction `f + 1/r` in the old interval has the denominator equal to the numerator of `r`, so by the property of the walk the simplest `r` of the new interval gives the simplest fraction `f + 1/r`; the recursion ends because the denominators of the interval ends fall (Euclid).
4. When several integers are inside, any has denominator 1; the code takes the one nearest `x` (a tie to the smaller), which is the choice for the answer of denominator one.

**Source.** Derived here; no outside source is needed.
