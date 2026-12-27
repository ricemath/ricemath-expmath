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

**Derivation:** use zero-based row indices as in the code. Write `b_i` for
an integer row, `v_i` for its orthogonal component, and `B[i] = v_i . v_i`.
The following proof concerns independent rows and exact projections.

1. Orthogonal decomposition. Set `v_0 = b_0`. Inductively, the preceding
   `v_j` are nonzero and mutually orthogonal. To make
   `v_i = b_i - sum_(j<i) mu[i][j] v_j` perpendicular to `v_j`, take its dot
   product with `v_j`: `0 = b_i . v_j - mu[i][j] B[j]`. Thus
   `mu[i][j] = (b_i . v_j) / B[j]`, precisely the projection computed by
   `gram_schmidt`. Subtracting these projections gives the next `v_i` and
   its squared norm `B[i]`.

2. Integer size reduction. Replacing `b_k` by `b_k - q b_j`, `j < k`, is
   invertible over the integers: add `q b_j` to undo it. Hence it preserves
   the lattice. Decomposing `b_j = v_j + sum_(l<j) mu[j][l] v_l` shows that
   the new coefficient at `j` is `mu[k][j] - q`; the coefficient at `l < j`
   is `mu[k][l] - q mu[j][l]`; coefficients at `l > j` and `v_k` are
   unchanged. Choosing the nearest integer `q`, with halfway cases rounded
   away from zero as in `round_mu`, leaves magnitude at most `1/2` at `j`.
   Descending through `j` cannot spoil coefficients already reduced at
   larger indices. Both signs of an exact half are therefore permitted
   in a reduced basis. Reapplying the function can change a row at such
   a tie; a reduced basis is not asserted to be unique or bitwise fixed.

3. The adjacent condition. Put `a = v_(k-1)`, `c = v_k`,
   `A = B[k-1]`, `C = B[k]`, and `m = mu[k][k-1]`. After projecting away
   rows before `k-1`, row `b_k` is `m a + c`. Orthogonality gives
   `|m a + c|^2 = m^2 A + C`. Requiring this norm squared to be at least
   `(3/4) A` is equivalent to `C >= (3/4 - m^2) A`. The code swaps exactly
   when the strict reverse inequality holds; equality passes. Together
   with step 2 this is the stated definition of reduction.

4. Exchange of the projections. After swapping the integer rows, let
   `S = C + m^2 A`. The new first orthogonal vector in this pair is
   `a' = m a + c`, with `B'[k-1] = S`. The projection of the old `a`
   onto `a'` has coefficient `m' = (a . a') / S = m A / S`.
   The next orthogonal vector is `c' = a - m' a'`, so
   `B'[k] = A - (m A)^2 / S = A C / S`. Also
   `mu'[k][k-1] = m A / S`. For `j < k-1`, the coefficients of the
   two swapped integer rows against the unchanged `v_j` simply exchange.
   For a later row `i > k`, write its component in the old pair's plane
   as `x a + y c`, where `x = mu[i][k-1]` and `y = mu[i][k]`.
   Its dot product with `a'` gives
   `mu'[i][k-1] = (m A x + C y) / S`. Since
   `c' = (C/S) a - (m A/S) c`, division of the dot product with `c'`
   by `A C/S` gives `mu'[i][k] = x - m y`.
   The pair spans the same plane, so subsequent orthogonal vectors and
   their squared norms are unchanged. These identities explain the
   exchange; this implementation obtains them by recomputing all
   projections rather than updating a stored pair with these formulas.

5. Termination in exact arithmetic. For the first `r` integer rows define
   `D_r` as the determinant of their Gram matrix, and `D_0 = 1`.
   The decomposition in step 1 is triangular with diagonal entries one;
   taking determinants gives `D_r = product_(j<r) B[j]`.
   A Gram matrix has integer entries, and independence makes its
   determinant positive, so each `D_r` is an integer at least one.
   An integer row subtraction by an earlier row preserves every `D_r`:
   before that row the prefix is unchanged, and afterwards the prefix
   transformation has determinant one. A swap at `k-1, k` changes only
   `D_k`; earlier prefixes are unchanged, and prefixes including both
   rows have only exchanged rows. Its ratio is `D'_k / D_k = S/A`.
   The swap condition in step 3 gives `S/A < 3/4`. Therefore the positive
   integer potential `product_(r=1..n) D_r` is multiplied by less than
   `3/4` at every swap. Infinitely many swaps would force this integer
   below one, which is impossible. Between swaps each loop has finitely
   many reductions and increments `k`, so the algorithm terminates.

6. Reduction on return. At the start of an iteration the prefix ending
   before `k` is reduced (initially it has only one row). If no swap is
   needed, descending size reduction makes row `k` size reduced; it
   preserves `B[k]`, `B[k-1]`, and the adjacent coefficient already
   tested, so the adjacent condition still holds. The prefix through
   `k` is then reduced and the code advances. On a swap, the prefix
   ending before `k-1` is unchanged, and stepping back to `max(k-1, 1)`
   rechecks the affected pair. When `k = n`, every row and adjacent pair
   has passed. Every subtraction and swap has an integer inverse, so
   the final rows span the original lattice.

**Finite arithmetic and errors.** The proof above supplies the exact
algorithm's mathematics; it does not prove that rounded projections make
exact decisions on every allowed input. The implementation recomputes
`mu`, `v` and `B` in `f64` after each change, and rejects a zero or nearly
dependent component when `B[i] <= 2^-40 (b_i . b_i)` (also a NaN norm).
Its checked integer updates and swap counter can return `NoValue`;
no rollback of already changed rows is promised. A single independent
row needs no reduction and returns zero swaps. There are no units or
sign normalization of the rows. The existing fixture contract keeps
LLL decisions away from ties; the exact proof is not an extra accuracy
guarantee beyond that contract.

**Source.** Derived here from the projection equations. Lenstra, Lenstra
and Lovasz (1982) is retained as see-also only: it has not been read for
this library and no locator is claimed.

## hermite_normal_form

**What it calculates.** The Hermite normal form `H = U A` of a small integer matrix, in place; returns the rank.

**Steps in the code.**

1. Check `cols` in 1 to 8, rows in 1 to 8 and entries of magnitude at most `2^20`.
2. For each column, apply Euclid steps on row pairs until one nonzero entry (the pivot) is left.
3. Make the pivot positive, then reduce each entry above it into `[0, pivot)` by floor division.
4. All integer steps are checked.

**Valid range and errors.** `InvalidInput` `"cols"` or `"a"`; `NoValue` on `i64` overflow.

**Derivation:** `H = U A` with `U` a product of elementary integer row operations (so `det U = +-1` and `U^(-1)` is integer).
1. The operations. Swapping two rows, negating a row, and adding an integer multiple of one row to another are integer operations with determinant `+-1`; each has an integer inverse. So `H = U A` has the same row lattice as `A` (each row of `H` is an integer combination of rows of `A` and the other way round) and the same rank.
2. Euclid in a column. Take the first column `j` that has a nonzero entry in the rows from `r` down. For two rows with entries `u, v` in that column, `v != 0`, replace row `i` by row `i - floor(u/v) * row k`: the entry becomes `u mod v`, with `|u mod v| < |v|`; then swap. Entries strictly fall in magnitude, so the process stops with one nonzero entry, equal to `gcd` of the column entries (the gcd does not change by these steps, because they are invertible on the pair `(u, v)`). That entry is the pivot; the code moves it to row `r` and the rows below have zero in column `j`.
3. Positive pivot and reduction. Negate the row if the pivot is negative. For each row `i < r` above, subtract `floor(h_(i j) / pivot)` times the pivot row: the entry becomes `h_(i j) mod pivot` in `[0, pivot)`. Rows above only change by multiples of the pivot row, which has zeros in the earlier columns, so earlier pivot columns are not disturbed.
4. Rank and shape. Do this for each column; `r` counts the pivots, and it is the rank. `H` is in echelon form with positive pivots and the entries above each pivot in `[0, pivot)`.
5. Uniqueness: two matrices in this form with the same row lattice are equal. The lattice fixes the pivot columns (the first column where a vector of the lattice of the given depth is nonzero) and the pivot values (the gcd of the entries in that column over the lattice vectors with zeros before it), and then the entries above a pivot are fixed modulo the pivot, which the reduction in step 3 makes unique. So the form is canonical, and the return value is the rank.

**Source.** Derived here; no outside source is needed.

## smith_normal_form

**What it calculates.** The diagonal of the Smith normal form of a small integer matrix; returns the rank.

**Steps in the code.**

1. Check shape and entries as for `hermite_normal_form`, and `diag.len() >= min(rows, cols)`.
2. Pivot on the entry of smallest magnitude of the remaining block.
3. Reduce its row and column by Euclid steps; when an entry is not divisible by the pivot, add its row and repeat.
4. Write `d_1 | d_2 | ...` into `diag`; zeros after the rank.

**Valid range and errors.** `InvalidInput` `"cols"`, `"a"` or `"diag"`; `NoValue` on `i64` overflow.

**Derivation:** `S = U A V` with `U`, `V` integer matrices of determinant `+-1` (row and column operations of the kind in `hermite_normal_form`, step 1), and `S` diagonal. They keep the rank, and the gcd of all `k x k` minors (by the Cauchy-Binet formula, each minor of `U A V` is an integer combination of the minors of `A`, and the same backward with `U^(-1)`, `V^(-1)`).
1. Take the entry of least nonzero magnitude in the remaining block and move it to the position `(r, r)` (a swap of rows and of columns).
2. Reduce its column and its row by Euclid steps (`hermite_normal_form`, step 2): for the entry `u` in the pivot column, `u - floor(u/s) * s` is smaller than `|s|` in magnitude, and if it is not 0 it is a smaller nonzero entry: go back to step 1. The least magnitude of the block strictly falls with each return, so this ends with zeros in the column and in the row of the pivot `s`.
3. Divisibility. If some entry `a` of the remaining block is not a multiple of `s`, add its row to the pivot row (the pivot row has a `0` in all other columns of the block, so this puts `a` in the pivot row) and go to step 2: the remainder `a mod s` is now an entry smaller than `|s|` in magnitude and nonzero, so the least magnitude falls. Since the magnitude of the pivot is a positive integer that falls each time, this ends. At the end `s` divides every entry of the remaining block.
4. Repeat with the block below and to the right of the pivot. The result is a diagonal `d_1, d_2, ...` with `d_i | d_(i+1)` (every later entry is a combination of the entries of the block, which `d_i` divides, and the later steps keep that: they only take integer combinations of those entries), and the diagonal entries are made nonnegative by negating rows. The number of nonzero entries is the rank; zeros follow. By the minors, `d_1 ... d_k = gcd` of the `k x k` minors, so the form is unique.

**Source.** Derived here; no outside source is needed.

## integer_kernel

**What it calculates.** A canonical row basis of the integer kernel of a matrix; returns its size.

**Steps in the code.**

1. Check `cols >= 1`, shape (`rows + cols <= 8`) and entries, then `kernel.len() >= cols * cols`.
2. Build the `cols` rows `[column i of A | unit row i]` and run `hermite_normal_form` on them.
3. The rows whose first `rows` entries are all zero (after the rank) hold the kernel; copy their last `cols` entries into `kernel`.

**Valid range and errors.** `InvalidInput` `"cols"`, `"a"` or `"kernel"`; `NoValue` on overflow.

**Derivation:** the kernel is `{x in Z^cols : A x = 0}`, `A` of size `rows x cols`.
1. Write the row `i` of the `cols x (rows + cols)` matrix `M = [A^T | I]` as `(column i of A, e_i)`. A row operation `U` on `M` gives `[U A^T | U]`, with `U` unimodular (`det U = +-1`, integer inverse; see `hermite_normal_form`). `hermite_normal_form` does this reduction, so `H = U A^T` is the echelon form in the first `rows` columns and the last `cols` columns hold `U`.
2. The row `u` of `U` (a vector in `Z^cols`) gives the row `u A^T` of `H`. This is zero if and only if `A u^T = 0` (transposing), i.e. exactly when `u` is in the kernel. The rows of `H` that are zero are the last ones, after the rank `r` (echelon form), so rows `r..cols` of `U` are in the kernel.
3. They are a basis of the whole kernel. `U` is unimodular, so its rows are a basis of `Z^cols`. Let `x` be in the kernel and `x = sum z_i u_i` with `z_i` integer. Then `0 = x A^T`-transposed gives `sum z_i (u_i A^T) = sum z_i H_i = 0`. The first `r` rows of `H` are independent (echelon with nonzero pivots), so `z_i = 0` for `i < r`: `x` is a combination of the last rows. The size `cols - r` is returned.
4. Canonical: `H` is unique, but `U` is not; the code returns the rows exactly as the deterministic steps of `hermite_normal_form` give them, so the output is a fixed function of `A`. The code does not claim that the rows are reduced.

**Source.** Derived here; no outside source is needed.

## solve_integer

**What it calculates.** One canonical integer solution `x` of `A x = b`.

**Steps in the code.**

1. Check `cols`, the shape, the entries of `a`, `b.len() == rows` with entries at most `2^20`, and `x.len() >= cols`.
2. Build and reduce the rows `[column i of A | unit row i]` with `hermite_normal_form` (the same as in `integer_kernel`).
3. For each pivot row in order, find the coefficient `z_i` by exact division of the remaining residual of `b` by the pivot; a remainder gives `NoValue`.
4. Combine the rows with the `z_i`; check the result equals `b`; the last `cols` entries are `x`, the rest of `x` is zero.

**Valid range and errors.** `InvalidInput` `"cols"`, `"a"`, `"b"` or `"x"`; `NoValue` on overflow or with no integer solution.

**Derivation:** use `[A^T | I] -> [H | U]`, `H = U A^T`, as in `integer_kernel`.
1. `A x = b` with `x` integer is `x^T A^T = b^T`. Any integer `x^T` is `z^T U` with `z^T = x^T U^(-1)` integer (`U` is unimodular). So `x^T A^T = z^T U A^T = z^T H`: we need an integer `z` with `z^T H = b^T`, and then `x^T = z^T U`.
2. `H` is in echelon form with the pivots `h_1, ..., h_r` in the columns `j_1 < ... < j_r`. Column `j_1` of `z^T H` is `z_1 h_1` (only row 1 is nonzero there), so `z_1 = b_(j_1)/h_1`: it must divide exactly, or there is no integer solution (the code gives `NoValue`). Then subtract `z_1 * (row 1 of H)` from the residual `b`. In column `j_2` only rows 1 and 2 count and row 1 is already used, so `z_2 = (residual at j_2)/h_2`, with the same division test, and so on in order: this is the substitution in the triangular form. The values `z_i` are unique, because the pivots are nonzero.
3. The free `z_i` for `i > r` (rows with zero `H` part) do not change `z^T H`; the code sets them to 0, so the solution it returns is a function of `A` and `b` only (one canonical solution; the others differ by the kernel of `integer_kernel`).
4. Final test: the residual must be zero in all the columns, also those without a pivot. The code checks that the combination equals `b`; a nonzero residual in a column without a pivot means that `b` is not in the lattice, and the answer is `NoValue`. The result is `x^T = sum_(i <= r) z_i U_i`: the last `cols` entries of the combined rows.

**Source.** Derived here; no outside source is needed.
