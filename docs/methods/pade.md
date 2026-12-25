# Methods of `pade`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## pade

**What it calculates.** The Pade approximant `P_L / Q_M` with `Q_M(0) = 1` and `Q_M c - P_L = O(x^(L+M+1))`.

**Steps in the code.**

1. Check `num`, `den` not empty, `c` has `L+M+1` finite values, `work` has `M (M+1)` entries.
2. Build the `M x (M+1)` augmented system: row `i` is `c(L+i-j)` for `j = 0..M` and `-c(L+i+1)` on the right, with `c(k) = 0` for `k < 0`.
3. Gauss elimination with partial pivoting (first row of largest magnitude); a zero pivot gives `NoValue`.
4. Back substitution gives `den = [1, b_0, ..., b_(M-1)]`.
5. For `i = 0..=L`: `num[i] = c[i] + sum over j = 1..min(i, M) of c[i-j] den[j]`.

**Valid range and errors.** `InvalidInput` `"num"`, `"den"`, `"c"`, `"work"`; `NoValue` for a singular system or nonfinite coefficients.

**Source.** No source was read for this method. The steps above come from the code.

## pade_eval

**What it calculates.** The value `P(x) / Q(x)`.

**Steps in the code.**

1. Check `num`, `den` and `x` are finite and the slices are not empty.
2. Horner's rule from the last coefficient for `P` and for `Q`.
3. Divide; a zero `Q` or a nonfinite quotient gives `NoValue`.

**Valid range and errors.** `InvalidInput` `"num"`, `"den"`, `"x"`; `NoValue` for zero denominator or nonfinite result.

**Source.** No source was read for this method. The steps above come from the code.

## series_reciprocal

**What it calculates.** The first `out.len()` coefficients of `1 / f` for a power series `f`.

**Steps in the code.**

1. Check `out.len()` is 1 to 32, `f` has enough finite values, and `f[0] != 0`.
2. `g[0] = 1 / f[0]`.
3. For `i >= 1`: `g[i] = -(sum over k = 1..i of f[k] g[i-k]) / f[0]`, which follows from `f g = 1`.

**Valid range and errors.** `InvalidInput` `"out"` or `"f"`; `NoValue` for a nonfinite output (the output may be partly written).

**Source.** No source was read for this method. The steps above come from the code.

## series_exp

**What it calculates.** The first `out.len()` coefficients of `exp(f)`.

**Steps in the code.**

1. Check `out.len()` is 1 to 32 and `f` has enough finite values.
2. `g[0] = exp(f[0])`.
3. For `i >= 1`: `g[i] = (1/i) * sum over k = 1..i of (k f[k]) g[i-k]`, which follows from `g' = f' g`.

**Valid range and errors.** `InvalidInput` `"out"` or `"f"`; `NoValue` for a nonfinite output (the output may be partly written).

**Source.** No source was read for this method. The steps above come from the code.

## series_log

**What it calculates.** The first `out.len()` coefficients of `log(f)`.

**Steps in the code.**

1. Check `out.len()` is 1 to 32, `f` has enough finite values, and `f[0] > 0`.
2. `g[0] = ln f[0]`.
3. For `i >= 1`: `g[i] = (f[i] - (1/i) * sum over k = 1..i-1 of (k g[k]) f[i-k]) / f[0]`, which follows from `f g' = f'`.

**Valid range and errors.** `InvalidInput` `"out"` or `"f"`; `NoValue` for a nonfinite output (the output may be partly written).

**Source.** No source was read for this method. The steps above come from the code.
