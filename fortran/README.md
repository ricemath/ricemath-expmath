# expmath, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. This page is for Fortran. The Fortran module is named `ricemath_expmath`. It calls the C library of this project.

## Install

You need `gfortran`, the Fortran Package Manager (`fpm`), and Rust with `cargo` to build the C library.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-expmath
cd ricemath-expmath
cargo build --release -p ricemath-expmath-capi
```

2. In the `fpm.toml` of your program, name the folder `fortran` of that source:

```toml
[dependencies]
ricemath_expmath = { path = "../ricemath-expmath/fortran" }
```

3. Tell `fpm` and the computer where the C library is:

```sh
export LIB="$PWD/target/release"
export LD_LIBRARY_PATH="$LIB"
fpm run --link-flag "-L$LIB"
```

The commands above are for Linux.

## Example

This program is in `fortran/example/quickstart.f90`.

```fortran
program quickstart
  use, intrinsic :: iso_fortran_env, only: int64, real64
  use ricemath_expmath
  implicit none
  integer(int64) :: p, q, x, y, coeffs(3)
  type(rm_status) :: status

  call best_rational(acos(-1.0_real64), 1000_int64, p, q, status)
  if (status%ok()) print '(a,i0,a,i0)', 'pi is near ', p, '/', q

  call find_poly(sqrt(2.0_real64), 1000_int64, 1000_int64, coeffs, status)
  if (status%ok()) print '(a,3(1x,i0))', 'sqrt(2) solves the polynomial with factors', coeffs

  call pell(61_int64, x, y, status)
  if (status%ok()) print '(a,i0,a,i0)', 'pell(61): x = ', x, ', y = ', y

  call pell(4_int64, x, y, status)
  if (.not. status%ok()) then
    print '(5a)', 'error: ', status%kind_name(), ' (', trim(status%field), ')'
  end if
end program quickstart
```

Run it from the folder `fortran`:

```sh
fpm run --example quickstart --link-flag "-L$LIB"
```

It prints:

<!-- expected output of fortran/example/quickstart.f90 -->
```text
pi is near 355/113
sqrt(2) solves the polynomial with factors -2 0 1
pell(61): x = 1766319049, y = 226153980
error: invalid_input (n)
```

## Read an error

Each subroutine ends with a `status` argument of type `rm_status`. A wrong input does not stop your program. Check the status after each call.

- `status%ok()` is true when the call worked.
- `status%kind` is one of `rm_invalid_input`, `rm_no_value`, `rm_null_pointer`, `rm_panic` or `rm_unknown_error`.
- `status%kind_name()` gives the kind as text, such as `invalid_input`.
- `status%field` is the name of the wrong input, such as `n`.
- `status%reason` can give more words about the fault.

After an error, a single result keeps the value that it had before the call. A list may hold part of a result.

## Whole numbers, lists and precision

- Every whole number that you give or get is `integer(int64)`. Write `1000_int64` for a fixed number. The constant code `c` is the one exception: use the names such as `rm_pi`.
- Fortran has no whole numbers without a sign. So a whole number above 2^63 - 1 is not possible here. A negative value where none is allowed, or a result that is too large, gives `invalid_input` with the reason `out of range`.
- The library takes the length of each list from the size of the array that you give.
- A matrix or a lattice basis is one list of rows, one row after the other.
- Use `real64` or `real32` numbers. Where the two differ, one name works for both. For whole-number functions such as `pell_nth` there is also a second name that ends in `_f32`, as in the C library. It gives the same result.
- `call pell_general(...)` sets `out_count` to the full count of pairs, which can be more than your list holds.
- `expmath_version()` gives the version of the library.

## Functions

The examples of each call show the argument names in order.

## Continued fractions
### cf_terms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

`call cf_terms(x, terms, out_n, out_complete, status)`

- **Inputs:** `x`: the number to expand (`real32` or `real64`, no unit). It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. `terms`: an empty list that the function fills. It must have room for at least 1 term.
- **Result:** the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.

### convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

`call convergents(terms, p, q, status)`

- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. `p`: a list for the numerators. It must have one entry for each term. `q`: a list for the denominators. It must have one entry for each term.
- **Result:** nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.

### cf_value
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

`call cf_value(terms, out, status)`

- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more.
- **Result:** the value as `real32` or `real64`, as you choose.

## Rational approximations
### best_rational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

`call best_rational(x, max_den, out_p, out_q, status)`

- **Inputs:** `x`: the number to approximate (`real32` or `real64`, no unit). It must be finite. `max_den`: the largest denominator allowed (whole number). It must be from 1 up to 2^31.
- **Result:** the numerator and the denominator, as a pair of whole numbers.

### rational_within
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

`call rational_within(x, tol, out_p, out_q, status)`

- **Inputs:** `x`: the number to approximate (`real32` or `real64`, no unit). It must be finite. `tol`: the largest error that you accept, same type as `x`. It must be finite and from 2^-30 to 2^30.
- **Result:** the numerator and the denominator, as a pair of whole numbers.

## Square roots and the Pell equation
### sqrt_cf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

`call sqrt_cf(n, terms, out_a0, out_period, status)`

- **Inputs:** `n`: the whole number (0 to 2^63 minus 1). `terms`: a list that the function fills with the repeating terms. It may be empty or short.
- **Result:** the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.

### pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

`call pell(n, out_x, out_y, status)`

- **Inputs:** `n`: the whole number in the equation (0 to 2^63 minus 1). It must not be a perfect square.
- **Result:** the pair (x, y), the smallest solution with y above 0.

## Pade approximants
### pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

`call pade(c, num, den, work, status)`

- **Inputs:** `c`: the series factors, from the lowest power up (`real32` or `real64`, no unit). It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. `num`: a list for the top polynomial. It must not be empty. `den`: a list for the bottom polynomial. It must not be empty. `work`: a scratch list. It needs at least M times (M + 1) entries.
- **Result:** nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.

### pade_eval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

`call pade_eval(num, den, x, out, status)`

- **Inputs:** `num`: the top polynomial factors, from the lowest power up. It must be finite and not empty. `den`: the bottom polynomial factors, from the lowest power up. It must be finite and not empty. `x`: the point (same type, no unit). It must be finite.
- **Result:** the value of the top divided by the bottom at `x`.

## Integer relations and lattices
### pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

`call pslq(x, max_coeff, max_iter, rel, out, status)`

- **Inputs:** `x`: the numbers (`real32` or `real64`, no unit). There must be 2 to 8, all finite. `max_coeff`: the largest whole-number factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `rel`: a list for the answer. It must have one entry for each number in `x`.
- **Result:** the count of steps that the search took. `rel` holds the whole-number factors.

### lll_reduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

`call lll_reduce(basis, dim, out, status)`

- **Inputs:** `basis`: the vectors, one after the other, as whole numbers. Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. `dim`: the length of each vector. It must be from 1 to 8.
- **Result:** the count of swaps made. `basis` holds the reduced vectors.

## Mathematical constants
### constant
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.

`call constant(c, out, status)`

- **Inputs:** `c`: the constant, one of `rm_pi`, `rm_e`, `rm_ln2`, `rm_ln10`, `rm_sqrt2`, `rm_sqrt3`, `rm_golden_ratio`, `rm_euler_gamma`, `rm_catalan`, `rm_zeta3`, `rm_khinchin` and `rm_glaisher`.
- **Result:** the constant as `real32` or `real64`, as you choose.

### constant_dd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

`call constant_dd(c, out_hi, out_lo, status)`

- **Inputs:** `c`: the constant, one of `rm_pi`, `rm_e`, `rm_ln2`, `rm_ln10`, `rm_sqrt2`, `rm_sqrt3`, `rm_golden_ratio`, `rm_euler_gamma`, `rm_catalan`, `rm_zeta3`, `rm_khinchin` and `rm_glaisher`.
- **Result:** two `real64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`.

## Recognizing constants
### find_poly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

`call find_poly(x, max_coeff, max_iter, coeffs, status)`

- **Inputs:** `x`: the number (`real32` or `real64`, no unit). It must be finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors, from the lowest power up. It must have 2 to 8 entries. The length sets the highest power plus 1.
- **Result:** nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.

### identify_linear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

`call identify_linear(x, basis, max_coeff, max_iter, coeffs, status)`

- **Inputs:** `x`: the number (`real32` or `real64`, no unit). It must be finite. `basis`: the known numbers. There must be 1 to 7, all finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors. It must have one entry for `x` and one for each known number, so 2 to 8 entries.
- **Result:** nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.

### hermite_normal_form
**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

`call hermite_normal_form(a, cols, out, status)`

- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20.
- **Result:** rank: whole number, independent row count; a: list of whole numbers, standard row form. All entries have no unit.

### smith_normal_form
**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

`call smith_normal_form(a, cols, diag, out, status)`

- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. `diag`: At least min(rows, cols) entries. 
- **Result:** rank: whole number, nonzero factor count; diag: list of whole numbers, positive factors dividing the next, then zeros; a: list of whole numbers, overwritten work matrix. All entries have no unit.

### integer_kernel
**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

`call integer_kernel(a, cols, kernel, out, status)`

- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `kernel`: At least cols * cols entries. 
- **Result:** rank: whole number, kernel dimension; kernel: list of whole numbers, first rank * cols entries form a row basis, remaining entries zero. All entries have no unit.

### solve_integer
**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

`call solve_integer(a, cols, b, x, status)`

- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `b`: One entry per row; abs(entry) <= 2^20. `x`: At least cols entries. 
- **Result:** One integer solution, one entry per column; extra entries are zero. All entries have no unit.

### series_reciprocal
**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

`call series_reciprocal(f, out, status)`

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be nonzero. `out`: 1 through 32 entries.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.

### series_exp
**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

`call series_exp(f, out, status)`

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. `out`: 1 through 32 entries.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.

### series_log
**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

`call series_log(f, out, status)`

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be positive. `out`: 1 through 32 entries.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.

### quadratic_cf
**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

`call quadratic_cf(p, q, d, terms, out_k, out_period, status)`

- **Inputs:** `p`: abs(p) <= 2^20. `q`: Nonzero; abs(q) <= 2^20; divides d - p*p. `d`: Nonsquare; at most 2^40. `terms`: May be empty or short. 
- **Result:** n: whole number, prefix length; period: whole number, repeating length; terms: list of whole numbers, prefix then period, including the integer part, truncated to capacity. Unused entries remain unchanged. All entries have no unit.

### pell_negative
**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

`call pell_negative(n, out_x, out_y, status)`

- **Inputs:** `n`: Nonsquare; 2 through 2^63 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.

### pell_nth
**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

`call pell_nth(n, k, out_x, out_y, status)`

- **Inputs:** `n`: Nonsquare; 2 through 2^63 - 1. `k`: 1 through 2^32 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.

### pell_general
**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

`call pell_general(n, c, out, out_count, status)`

- **Inputs:** `n`: Nonsquare; 2 through 2^63 - 1. `c`: 0 < c*c < n. `out`: Storage for solution pairs, two entries for each pair: x, then y. It may be empty or short.
- **Result:** count: whole number, full count of primitive pairs; out: list of coordinate pairs, up to the output capacity; each pair has whole-number x and y coordinates. Unused pairs remain unchanged. All entries have no unit.

### pell_general_next
**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

`call pell_general_next(n, x, y, out_x, out_y, status)`

- **Inputs:** `n`: Nonsquare; 2 through 2^63 - 1. `x`: 0 through 2^63 - 1; residual and primitivity are not checked. `y`: 1 through 2^63 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.

### farey_neighbors
**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

`call farey_neighbors(p, q, n, left_num, left_den, right_num, right_den, status)`

- **Inputs:** `p`: abs(p) <= 2^31; coprime to q. `q`: 1 through 2^31. `n`: q through 2^31.
- **Result:** p1: whole number and q1: whole number, left numerator and denominator; p2: whole number and q2: whole number, right numerator and denominator. All entries have no unit.

### simplest_between
**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

`call simplest_between(p1, q1, p2, q2, out_p, out_q, status)`

- **Inputs:** `p1`: abs(p1) <= 2^31; coprime to q1. `q1`: 1 through 2^31. `p2`: abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. `q2`: 1 through 2^31.
- **Result:** p and q: whole numbers, numerator and positive denominator. All entries have no unit.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Release notes

### 0.1.1

- First Fortran package. Use it from the source folder.

Read the [full changelog](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

## Source and help

The source is in [fortran/](https://github.com/ricemath/ricemath-expmath/tree/main/fortran). Report a problem or ask for help on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
