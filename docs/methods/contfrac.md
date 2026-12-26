# Methods of `contfrac`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## cf_terms

**What it calculates.** The simple continued fraction `[a0; a1, ...]` of the exact value of a float.

**Steps in the code.**

1. Check that `x` is finite and `terms` is not empty; `x` must be 0 or satisfy `2^-62 <= |x| < 2^62`.
2. Write `x = p / 2^s` exactly (`p` in `i128`).
3. Euclid steps: `t = floor(p / q)`, store `t`, then `(p, q) = (q, p - t q)`, starting with `q = 2^s`.
4. Stop when `q == 0` (complete) or when `terms` is full (incomplete).

**Valid range and errors.** `InvalidInput` for nonfinite `x` or empty `terms`; `NoValue` outside the range or when a term is outside `i64`. Returns `(count, complete)`.

**Derivation:** Euclid's algorithm on the exact fraction of the float.
1. A finite binary float is `x = m 2^e` with `m` an integer, so `x = p/q` exactly, with `q = 2^s` (or `1`). Let `r_0 = p/q`.
2. Put `a_k = floor(r_k)`. Then `r_k = a_k + f_k` with `0 <= f_k < 1`. When `f_k = 0` the value is `a_k` and the fraction ends. Otherwise `r_(k+1) = 1/f_k = 1/(r_k - a_k) > 1`, so `a_(k+1) >= 1`, and `r_k = a_k + 1/r_(k+1)`. By induction `x = [a_0; a_1, ..., a_k + 1/r_(k+1)]`.
3. The code keeps the pair `(p, q)` with `r_k = p/q`. The step `(p, q) -> (q, p - a_k q)` gives `r_(k+1) = q/(p - a_k q) = 1/(r_k - a_k)`, which is the recursion of step 2 without any division of floats, so every `a_k` is exact.
4. The pair `(p, q)` is the pair of Euclid's gcd algorithm: the second member falls strictly (`0 <= p - a_k q < q`). So `q` reaches 0 after at most `O(log q)` steps, and `x` has a finite fraction. The last term `a_n >= 2` when `n >= 1` (because `r_n > 1` and `r_n` is an integer), so the list is the canonical form.
5. Truncation. The first `terms.len()` terms are stored; if `q` is not yet 0 the result is flagged incomplete, and the stored terms are still the first terms of the true fraction.

**Source.** Derived here; no outside source is needed.

## convergents

**What it calculates.** The fractions `p_k / q_k` of a list of terms.

**Steps in the code.**

1. Check that `terms` is not empty, each term after the first is at least 1, and `p`, `q` have one entry per term.
2. Start with `p_(-2) = 0`, `q_(-2) = 1`, `p_(-1) = 1`, `q_(-1) = 0`.
3. For each term: `p_k = a_k p_(k-1) + p_(k-2)` and `q_k = a_k q_(k-1) + q_(k-2)` in checked `i64`.

**Valid range and errors.** `InvalidInput` for bad `terms`, `p` or `q`; `NoValue` when a value leaves `i64` (earlier entries stay written).

**Derivation:** the recurrence of the convergents.
1. Define `p_k/q_k = [a_0; a_1, ..., a_k]` for `k >= 0`, with `p_(-1) = 1`, `q_(-1) = 0`, `p_(-2) = 0`, `q_(-2) = 1`.
2. Claim: for a real `t > 0`, `[a_0; ..., a_k, t] = (p_k t + p_(k-1)) / (q_k t + q_(k-1))`. For `k = 0`: `a_0 + 1/t = (a_0 t + 1)/t`, and `p_0 = a_0 p_(-1) + p_(-2) = a_0`, `q_0 = 1`, `p_(-1) = 1`, `q_(-1) = 0`; this agrees. Step `k -> k+1`: replace `t` by `a_(k+1) + 1/t'`. Then `(p_k (a_(k+1) + 1/t') + p_(k-1)) / (q_k (a_(k+1) + 1/t') + q_(k-1))`, multiplied above and below by `t'`, is `((a_(k+1) p_k + p_(k-1)) t' + p_k) / ((a_(k+1) q_k + q_(k-1)) t' + q_k)`. This is the claim for `k+1` with `p_(k+1) = a_(k+1) p_k + p_(k-1)` and the same for `q`. With `t = a_k` the recurrence follows, which is what the code computes in checked `i64`.
3. Determinant: let `D_k = p_k q_(k-1) - p_(k-1) q_k`. Then `D_(-1) = p_(-1) q_(-2) - p_(-2) q_(-1) = 1 * 1 - 0 * 0 = 1` and `D_0 = p_0 q_(-1) - p_(-1) q_0 = a_0 * 0 - 1 * 1 = -1`. For `k >= 1`: `D_k = (a_k p_(k-1) + p_(k-2)) q_(k-1) - p_(k-1) (a_k q_(k-1) + q_(k-2)) = -(p_(k-1) q_(k-2) - p_(k-2) q_(k-1)) = -D_(k-1)`. So `D_k = (-1)^(k+1)`, i.e. `p_k q_(k-1) - p_(k-1) q_k = (-1)^(k-1)`, thus `gcd(p_k, q_k) = 1`.
4. Because `a_k >= 1` for `k >= 1`, the `q_k` grow at least like Fibonacci numbers, and the overflow check in `i64` is the only error that can arise.

**Source.** Derived here; no outside source is needed.

## cf_value

**What it calculates.** The value in `f32` or `f64` of a list of continued-fraction terms.

**Steps in the code.**

1. Check the terms as in `convergents`.
2. Rebuild the exact fraction backward in checked `i128`; when its denominator is a power of two and its numerator fits the significand, return that exact value.
3. Otherwise (also on overflow) evaluate `v = a_n`, then `v = a_k + 1 / v` for `k = n-1` down to 0, converting each term once with `Float::from_i64`.
4. Return `NoValue` when `v` is not finite.

**Valid range and errors.** `InvalidInput` `"terms"` for empty terms or a term after the first below 1; `NoValue` for a nonfinite value.

**Derivation:** backward evaluation and the exact path.
1. By the definition `[a_0; ..., a_n] = a_0 + 1/[a_1; ..., a_n]`. With `v_n = a_n` and `v_k = a_k + 1/v_(k+1)` for `k = n-1, ..., 0`, `v_0` is the value. Every `v_k >= 1` for `k >= 1` since `a_k >= 1`, so no division by zero can happen when the terms satisfy the check of step 1.
2. Exact path: the same value is `p_n/q_n` of `convergents` (see that section, the claim with `t = a_n`). The code builds `(p, q)` from the back: from `v_(k+1) = p/q` follows `v_k = (a_k p + q)/p`, so the pair becomes `(a_k p + q, p)`. The result is an exact fraction in `i128`; when `q` is a power of two and `p` fits the significand, `p/q` is a float without rounding.
3. Otherwise the float evaluation of step 1 is used, with one rounding for each division and addition; the result is only as exact as that, and `NoValue` is returned when it is not finite.

**Source.** Derived here; no outside source is needed.
