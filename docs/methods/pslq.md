# Methods of `pslq`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## pslq

**What it calculates.** An integer vector `m` with `sum(m_i x_i)` close to zero, by PSLQ.

**Steps in the code.**

1. Check 2 to 8 finite inputs, `rel.len() == x.len()`, `max_coeff >= 1`; a zero input gives its unit vector in 0 iterations.
2. Set up: tail norms `s_k`, `y = x / |x|`, the lower-trapezoidal matrix `H` and the integer matrix `B = I`; reduce `H` by `q = round(H[i][j] / H[j][j])`.
3. Each iteration: pick `r` with the largest `gamma^(j+1) |H[j][j]|` (`gamma = sqrt(4/3)`), swap `y[r]`, `y[r+1]`, rows of `H` and columns of `B`, correct `H` by a rotation, reduce again.
4. Stop when the smallest `|y[m]|` is at most `2^-39` (`f64`) or `2^-17` (`f32`): the relation is column `m` of `B`, with its first nonzero entry positive.
5. Stop with `NoValue` when `1 / max|H[j][j]|` exceeds `max_coeff * sqrt(n)` or when `max_iter` is used up.

**Valid range and errors.** `InvalidInput` `"x"`, `"rel"`, `"max_coeff"`; `NoValue` for an unrepresentable norm, overflow, a relation outside the bound or no result in `max_iter` iterations.

**Source.** No source was read for this method. The steps above come from the code.
