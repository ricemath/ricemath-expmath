# ricemath-expmath for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb)

`ricemathexpmath` is an R package for number puzzles. You give it a number, and it helps you
find a simple pattern in it. For example, it turns 3.14159 into the fraction 355/113.

Source folder: https://github.com/ricemath/ricemath-expmath/tree/main/r

## How to install

You need R, a C compiler and Rust. Get the source of the library. In the source folder, build
the C library, tell R where it is, and install the package:

```sh
cargo build --release -p ricemath-expmath-capi
export RICEMATH_CAPI_INCLUDE="$PWD/capi/include"
export RICEMATH_CAPI_LIB="$PWD/target/release/libricemath_expmath_capi.a"
R CMD INSTALL r
```

## One complete example

```r
library(ricemathexpmath)
best_rational(pi, 1000)
find_poly(sqrt(2))
```

Output:

```text
[1] 355 113
[1] -2  0  1
```

The first answer is the fraction 355/113. The second answer means x times x minus 2 is zero.

## How to read an error

A function that has no result raises an R error of class `ricemath_error`. The session goes
on. The message has three parts: the kind, the input at fault and the reason.

```r
e <- tryCatch(pell(4), ricemath_error = function(e) e)
e$kind    # the kind of error
e$field   # the input at fault
e$reason  # why there is no result
```

## Numbers in R

All numbers are R doubles. A double holds whole numbers exactly only up to 2^53.
A number given to a function has no unit.

## Continued fractions

### cf_terms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

`cf_terms(x, max_terms = 40)`. Inputs: `x`, a finite number; `max_terms`, room for the terms.
Result: a list with `terms` and `complete`.

### convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

`convergents(terms)`. Input: `terms`, whole numbers. Result: a list with `p` (tops) and `q` (bottoms).

### cf_value
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

`cf_value(terms)`. Input: `terms`, whole numbers. Result: a number.

## Rational approximations

### best_rational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

`best_rational(x, max_den)`. Inputs: `x`, a number; `max_den`, a whole number from 1 to 2^31.
Result: `c(p, q)`.

### rational_within
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

`rational_within(x, tol)`. Inputs: `x`, a number; `tol`, the largest error. Result: `c(p, q)`.

### simplest_between
**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

`simplest_between(p1, q1, p2, q2)`. Inputs: two reduced fractions, the first one smaller.
Result: `c(p, q)`.

### farey_neighbors
**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

`farey_neighbors(p, q, n)`. Inputs: a reduced fraction and the largest bottom number.
Result: a list with `left` and `right`, each `c(p, q)`.

## Square roots and the Pell equation

### sqrt_cf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

`sqrt_cf(n, max_terms = 64)`. Input: `n`, a whole number. Result: a list with `a0`,
`period` and `terms`.

### quadratic_cf
**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

`quadratic_cf(p, q, d, max_terms = 64)`. Inputs: whole numbers. Result: a list with
`prefix`, `period` and `terms`.

### pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

`pell(n)`. Input: `n`, a whole number that is not a square. Result: `c(x, y)`.

### pell_negative
**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

`pell_negative(n)`. Input: `n`, a whole number that is not a square. Result: `c(x, y)`.

### pell_nth
**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

`pell_nth(n, k)`. Inputs: `n`, not a square; `k`, 1 or more. Result: `c(x, y)`.

### pell_general
**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

`pell_general(n, c, max_pairs = 16)`. Inputs: `n`, not a square; `c`, with 0 < c*c < n.
Result: a list with `count` and the matrix `solutions`.

### pell_general_next
**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

`pell_general_next(n, x, y)`. Inputs: `n` and one solution. Result: `c(x, y)`.

## Pade approximants and power series

### pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

`pade(c, m, n)`. Inputs: `c`, series factors from the lowest power up; `m` and `n`, the
highest powers of the top and the bottom. Result: a list with `num` and `den`.

### pade_eval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

`pade_eval(num, den, x)`. Inputs: the two polynomials and a point. Result: a number.

### series_reciprocal
**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

`series_reciprocal(f, n = length(f))`. Inputs: `f`, series factors; `n`, 1 to 32.
Result: `n` factors.

### series_exp
**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

`series_exp(f, n = length(f))`. Inputs and result as for `series_reciprocal`.

### series_log
**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

`series_log(f, n = length(f))`. Inputs and result as for `series_reciprocal`.

## Integer relations, lattices and matrices

### pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

`pslq(x, max_coeff = 1000, max_iter = 1000)`. Input: `x`, 2 to 8 numbers. Result: a list
with `relation` and `iterations`.

### lll_reduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

`lll_reduce(basis, dim)`. Inputs: `basis`, whole numbers, one vector after the other; `dim`,
the length of each vector. Result: a list with `basis` and `swaps`.

### hermite_normal_form
**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

`hermite_normal_form(a, cols)`. Inputs: `a`, whole numbers row by row; `cols`, 1 to 8.
Result: a list with `a` and `rank`.

### smith_normal_form
**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

`smith_normal_form(a, cols)`. Inputs as above. Result: a list with `a`, `diag` and `rank`.

### integer_kernel
**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

`integer_kernel(a, cols)`. Inputs: `a`, row by row; `cols`. Result: a list with `kernel`
and `count`.

### solve_integer
**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

`solve_integer(a, cols, b)`. Inputs: the matrix `a`, row by row, and the right side `b`.
Result: the whole-number vector.

## Constants

### constant
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.

`constant(name)`. Input: a name from `constant_names`, such as `"Pi"`. Result: a number.

### constant_dd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

`constant_dd(name)`. Result: `c(hi, lo)`. Add the two to get the value.

## Recognizing constants

### find_poly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

`find_poly(x, max_coeff = 1000, max_iter = 1000, coeffs_len = 3)`. Result: the factors, from
the lowest power up.

### identify_linear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

`identify_linear(x, basis)`. Inputs: a number and 1 to 7 known numbers. Result: the whole
number factors, the factor of `x` first.

## Other

`expmath_version()` gives the version of the C library.

Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Release notes

### 0.1.1
First R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
