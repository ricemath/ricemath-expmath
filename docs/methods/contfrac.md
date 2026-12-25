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

**Source.** No source was read for this method. The steps above come from the code.

## convergents

**What it calculates.** The fractions `p_k / q_k` of a list of terms.

**Steps in the code.**

1. Check that `terms` is not empty, each term after the first is at least 1, and `p`, `q` have one entry per term.
2. Start with `p_(-2) = 0`, `q_(-2) = 1`, `p_(-1) = 1`, `q_(-1) = 0`.
3. For each term: `p_k = a_k p_(k-1) + p_(k-2)` and `q_k = a_k q_(k-1) + q_(k-2)` in checked `i64`.

**Valid range and errors.** `InvalidInput` for bad `terms`, `p` or `q`; `NoValue` when a value leaves `i64` (earlier entries stay written).

**Source.** No source was read for this method. The steps above come from the code.

## cf_value

**What it calculates.** The value in `f32` or `f64` of a list of continued-fraction terms.

**Steps in the code.**

1. Check the terms as in `convergents`.
2. Rebuild the exact fraction backward in checked `i128`; when its denominator is a power of two and its numerator fits the significand, return that exact value.
3. Otherwise (also on overflow) evaluate `v = a_n`, then `v = a_k + 1 / v` for `k = n-1` down to 0, converting each term once with `Float::from_i64`.
4. Return `NoValue` when `v` is not finite.

**Valid range and errors.** `InvalidInput` `"terms"` for empty terms or a term after the first below 1; `NoValue` for a nonfinite value.

**Source.** No source was read for this method. The steps above come from the code.
