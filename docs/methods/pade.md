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

**Derivation:** let `c(x) = sum c_k x^k`, `P(x) = sum_(i=0..L) p_i x^i`, `Q(x) = 1 + sum_(j=1..M) q_j x^j` (the code stores `den = [1, q_1, ..., q_M]` and `num = [p_0, ..., p_L]`). The condition is `Q c - P = O(x^(L+M+1))`.
1. Coefficient of `x^n` of `Q c - P` is `sum_(j=0..M) q_j c_(n-j) - p_n` (with `q_0 = 1`, `c_k = 0` for `k < 0`, `p_n = 0` for `n > L`).
2. For `n = L+1, ..., L+M` the `p_n` term is zero. Setting these `M` coefficients to zero gives `sum_(j=1..M) q_j c_(n-j) = -c_n`. With `n = L + i + 1` and the unknown `b_(j-1) = q_j`, row `i = 0..M-1` reads `sum_(j'=0..M-1) c_(L+i-j') b_(j') = -c_(L+i+1)`, which is the row built by the code. This is an `M x M` linear system for `q_1..q_M`; it is solved by Gauss elimination with partial pivoting. A zero pivot means that the system is singular: `NoValue`.
3. For `n = 0, ..., L` setting the coefficient to zero gives `p_n = sum_(j=0..min(n, M)) q_j c_(n-j) = c_n + sum_(j=1..min(n, M)) q_j c_(n-j)`, which is the formula for `num[i]` in the code. These `L + 1` equations only define `P` after `Q` is known.
4. With all `L + M + 1` coefficients of orders `0..L+M` equal to zero, `Q c - P = O(x^(L+M+1))`. The input `c` has exactly the `L + M + 1` coefficients `c_0..c_(L+M)` that are used, so nothing else is needed. When the system is regular the solution is unique, so the approximant is the one of the definition.

**Source.** Derived here; no outside source is needed.

## pade_eval

**What it calculates.** The value `P(x) / Q(x)`.

**Steps in the code.**

1. Check `num`, `den` and `x` are finite and the slices are not empty.
2. Horner's rule from the last coefficient for `P` and for `Q`.
3. Divide; a zero `Q` or a nonfinite quotient gives `NoValue`.

**Valid range and errors.** `InvalidInput` `"num"`, `"den"`, `"x"`; `NoValue` for zero denominator or nonfinite result.

**Derivation:** for a polynomial `P(x) = sum_(i=0..L) p_i x^i`, Horner's rule `h_L = p_L`, `h_i = p_i + x h_(i+1)` for `i = L-1, ..., 0` gives `h_0 = P(x)`: by induction `h_i = sum_(j=i..L) p_j x^(j-i)`, which is true for `i = L`, and `p_i + x h_(i+1) = p_i + sum_(j=i+1..L) p_j x^(j-i) = h_i`. The same holds for `Q`. The value of the rational function is `P(x)/Q(x)` when `Q(x) != 0`; for `Q(x) = 0` it is not defined, and the code returns `NoValue`, as it does for a quotient that is not finite.

**Source.** Derived here; no outside source is needed.

## series_reciprocal

**What it calculates.** The first `out.len()` coefficients of `1 / f` for a power series `f`.

**Steps in the code.**

1. Check `out.len()` is 1 to 32, `f` has enough finite values, and `f[0] != 0`.
2. `g[0] = 1 / f[0]`.
3. For `i >= 1`: `g[i] = -(sum over k = 1..i of f[k] g[i-k]) / f[0]`, which follows from `f g = 1`.

**Valid range and errors.** `InvalidInput` `"out"` or `"f"`; `NoValue` for a nonfinite output (the output may be partly written).

**Derivation:** let `g = 1/f` as a power series, so `f g = 1`. The coefficient of `x^0` of the product is `f_0 g_0 = 1`, so `g_0 = 1/f_0` (needs `f_0 != 0`). For `n >= 1` the coefficient of `x^n` is `sum_(k=0..n) f_k g_(n-k) = 0`, i.e. `f_0 g_n = -sum_(k=1..n) f_k g_(n-k)`, so `g_n = -(1/f_0) sum_(k=1..n) f_k g_(n-k)`. Each `g_n` needs only `g_0..g_(n-1)`, so the recurrence defines the series in order and it is unique.

**Source.** Derived here; no outside source is needed.

## series_exp

**What it calculates.** The first `out.len()` coefficients of `exp(f)`.

**Steps in the code.**

1. Check `out.len()` is 1 to 32 and `f` has enough finite values.
2. `g[0] = exp(f[0])`.
3. For `i >= 1`: `g[i] = (1/i) * sum over k = 1..i of (k f[k]) g[i-k]`, which follows from `g' = f' g`.

**Valid range and errors.** `InvalidInput` `"out"` or `"f"`; `NoValue` for a nonfinite output (the output may be partly written).

**Derivation:** let `E = exp(f)` as a formal series. Then `E' = f' E` (chain rule for the formal series, from `exp(f)' = f' exp(f)`), and `E_0 = exp(f_0)`. The coefficient of `x^(n-1)` on both sides, with `E'` having coefficient `n E_n` at `x^(n-1)` and `f'` having `k f_k` at `x^(k-1)`, gives `n E_n = sum_(k=1..n) k f_k E_(n-k)`. Divide by `n`: `E_n = (1/n) sum_(k=1..n) k f_k E_(n-k)`. Each `E_n` needs only `E_0..E_(n-1)`, so the recurrence is complete and unique. The constant term `f_0` enters only through `E_0`.

**Source.** Derived here; no outside source is needed.

## series_log

**What it calculates.** The first `out.len()` coefficients of `log(f)`.

**Steps in the code.**

1. Check `out.len()` is 1 to 32, `f` has enough finite values, and `f[0] > 0`.
2. `g[0] = ln f[0]`.
3. For `i >= 1`: `g[i] = (f[i] - (1/i) * sum over k = 1..i-1 of (k g[k]) f[i-k]) / f[0]`, which follows from `f g' = f'`.

**Valid range and errors.** `InvalidInput` `"out"` or `"f"`; `NoValue` for a nonfinite output (the output may be partly written).

**Derivation:** let `L = ln f` with `f_0 > 0`. Then `L_0 = ln f_0` and `f L' = f'` (`d/dx ln f = f'/f`). The coefficient of `x^(n-1)` on both sides is `sum_(k=1..n) k L_k f_(n-k) = n f_n`. The term `k = n` is `n L_n f_0`, so `n L_n f_0 = n f_n - sum_(k=1..n-1) k L_k f_(n-k)` and `L_n = (f_n - (1/n) sum_(k=1..n-1) k L_k f_(n-k)) / f_0`, which is the code. For `n = 1` the sum is empty: `L_1 = f_1/f_0`.

**Source.** Derived here; no outside source is needed.
