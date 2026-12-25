# Methods of `identify`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## find_poly

**What it calculates.** An integer polynomial `c_0 + c_1 x + ... + c_d x^d` that has `x` as a root to the precision of the type.

**Steps in the code.**

1. Check `x` finite, `2 <= coeffs.len() <= 8`, `max_coeff >= 1`.
2. Build the vector `v = [1, x, x^2, ..., x^d]` by repeated products `p = p * x`.
3. Call `pslq(&v, max_coeff, max_iter, coeffs)`.
4. Negate all coefficients when the last nonzero one is negative.

**Valid range and errors.** `InvalidInput` for the inputs above or a power that overflows; `NoValue` when PSLQ finds no relation. A result is a candidate, not a proof.

**Source.** No source was read for this method. The steps above come from the code.

## identify_linear

**What it calculates.** Integers `c_0, ..., c_k` with `c_0 x + c_1 b_1 + ... + c_k b_k = 0` and `c_0 > 0`.

**Steps in the code.**

1. Check `x` finite, `1 <= basis.len() <= 7` with finite values, `coeffs.len() == basis.len() + 1`, `max_coeff >= 1`.
2. Call `pslq` on `[x, basis[0], ..., basis[k-1]]`.
3. Return `NoValue` when `coeffs[0] == 0` (the relation does not involve `x`).

**Valid range and errors.** Errors of `pslq` pass through unchanged. A result is a candidate, not a proof.

**Source.** No source was read for this method. The steps above come from the code.
