# Methods of `lll`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## lll_reduce

**What it calculates.** The LLL reduction with `delta = 3/4` of up to 8 integer vectors, in place; returns the number of swaps.

**Steps in the code.**

1. Check `1 <= dim <= 8`, the vector count is 1 to 8, and every entry has magnitude at most `2^20`.
2. Gram-Schmidt in `f64`: `mu[i][j] = (b_i . v_j) / B[j]`, `B[i] = v_i . v_i`; dependent vectors (`B[i] <= 2^-40 (b_i . b_i)`) give `NoValue`.
3. `k = 1`. While `k < n`: size reduce `b_k` by `q = round(mu[k][k-1])`; if `B[k] < (3/4 - mu[k][k-1]^2) B[k-1]` swap `b_k` and `b_(k-1)` and set `k = max(k-1, 1)`; else size reduce against `b_(k-2)` down to `b_0` and set `k = k + 1`.
4. Integer updates are checked `i64`.

**Valid range and errors.** `InvalidInput` `"dim"` or `"basis"`; `NoValue` for dependent vectors or an `i64` overflow.

**Source.** No source was read for this method. The steps above come from the code.

## hermite_normal_form

**What it calculates.** The Hermite normal form `H = U A` of a small integer matrix, in place; returns the rank.

**Steps in the code.**

1. Check `cols` in 1 to 8, rows in 1 to 8 and entries of magnitude at most `2^20`.
2. For each column, apply Euclid steps on row pairs until one nonzero entry (the pivot) is left.
3. Make the pivot positive, then reduce each entry above it into `[0, pivot)` by floor division.
4. All integer steps are checked.

**Valid range and errors.** `InvalidInput` `"cols"` or `"a"`; `NoValue` on `i64` overflow.

**Source.** No source was read for this method. The steps above come from the code.

## smith_normal_form

**What it calculates.** The diagonal of the Smith normal form of a small integer matrix; returns the rank.

**Steps in the code.**

1. Check shape and entries as for `hermite_normal_form`, and `diag.len() >= min(rows, cols)`.
2. Pivot on the entry of smallest magnitude of the remaining block.
3. Reduce its row and column by Euclid steps; when an entry is not divisible by the pivot, add its row and repeat.
4. Write `d_1 | d_2 | ...` into `diag`; zeros after the rank.

**Valid range and errors.** `InvalidInput` `"cols"`, `"a"` or `"diag"`; `NoValue` on `i64` overflow.

**Source.** No source was read for this method. The steps above come from the code.

## integer_kernel

**What it calculates.** A canonical row basis of the integer kernel of a matrix; returns its size.

**Steps in the code.**

1. Check `cols >= 1`, shape (`rows + cols <= 8`) and entries, then `kernel.len() >= cols * cols`.
2. Build the `cols` rows `[column i of A | unit row i]` and run `hermite_normal_form` on them.
3. The rows whose first `rows` entries are all zero (after the rank) hold the kernel; copy their last `cols` entries into `kernel`.

**Valid range and errors.** `InvalidInput` `"cols"`, `"a"` or `"kernel"`; `NoValue` on overflow.

**Source.** No source was read for this method. The steps above come from the code.

## solve_integer

**What it calculates.** One canonical integer solution `x` of `A x = b`.

**Steps in the code.**

1. Check `cols`, the shape, the entries of `a`, `b.len() == rows` with entries at most `2^20`, and `x.len() >= cols`.
2. Build and reduce the rows `[column i of A | unit row i]` with `hermite_normal_form` (the same as in `integer_kernel`).
3. For each pivot row in order, find the coefficient `z_i` by exact division of the remaining residual of `b` by the pivot; a remainder gives `NoValue`.
4. Combine the rows with the `z_i`; check the result equals `b`; the last `cols` entries are `x`, the rest of `x` is zero.

**Valid range and errors.** `InvalidInput` `"cols"`, `"a"`, `"b"` or `"x"`; `NoValue` on overflow or with no integer solution.

**Source.** No source was read for this method. The steps above come from the code.
