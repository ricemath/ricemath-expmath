# ricemath-expmath

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb)

## In plain words
`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

## Words to know
- **Float:** a number with a decimal point, stored in the computer. `f64` keeps about 15 digits. `f32` keeps about 7 digits.
- **Fraction:** one whole number over another, such as 355/113. The top is the numerator. The bottom is the denominator.
- **Continued fraction:** a way to write a number as a list of whole numbers. Each whole number is a term. Example: 3, 7, 15, 1 stands for pi (3.14159...).
- **Convergent:** a fraction that you get when you stop a continued fraction early. It is a good guess for the number.
- **Pell equation:** the puzzle "x times x minus n times y times y equals 1". You look for whole numbers x and y.
- **Pade approximant:** a fraction of two short polynomials that copies a long sum of powers. It is often more exact than the sum.
- **Polynomial:** a sum of powers of x with number factors, such as x times x minus 2.
- **Integer relation:** a list of whole numbers that, used as factors for a list of numbers, gives zero when you add the products.
- **PSLQ:** a method that looks for an integer relation.
- **Lattice basis:** a list of whole-number vectors. A vector is a list of numbers, such as a point on a map.
- **LLL reduction:** a method that makes the vectors of a lattice basis short and nearly at right angles.
- **Double-double:** a number stored as two `f64` values added together. It keeps about 32 digits.
- **Error:** the answer of a function that has no result. It says which input is wrong, or why no result exists.

## Continued fractions
### cf_terms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Inputs:** `x`: the number to expand (`f32` or `f64`, no unit). It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. `terms`: an empty list that the function fills. It must have room for at least 1 term.
- **Result:** the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.
- **It fails when:** `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number.
- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. `p`: a list for the numerators. It must have one entry for each term. `q`: a list for the denominators. It must have one entry for each term.
- **Result:** nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.
- **It fails when:** `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number.
- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### cf_value
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more.
- **Result:** the value as `f32` or `f64`, as you choose.
- **It fails when:** `terms` is empty or has a term below 1 after the first; or the value is not finite.
- **Method:** It works from the last term back to the first, with one division for each term.

## Rational approximations
### best_rational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Inputs:** `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `max_den`: the largest denominator allowed (whole number). It must be from 1 up to 2^31.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### rational_within
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Inputs:** `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `tol`: the largest error that you accept, same type as `x`. It must be finite and from 2^-30 to 2^30.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

## Square roots and the Pell equation
### sqrt_cf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Inputs:** `n`: the whole number (0 to 2^64 minus 1). `terms`: a list that the function fills with the repeating terms. It may be empty or short.
- **Result:** the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.
- **It fails when:** it never fails. A short `terms` list only means that some terms are not written.
- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Inputs:** `n`: the whole number in the equation (0 to 2^64 minus 1). It must not be a perfect square.
- **Result:** the pair (x, y), the smallest solution with y above 0.
- **It fails when:** `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number.
- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

## Pade approximants
### pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Inputs:** `c`: the series factors, from the lowest power up (`f32` or `f64`, no unit). It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. `num`: a list for the top polynomial. It must not be empty. `den`: a list for the bottom polynomial. It must not be empty. `work`: a scratch list. It needs at least M times (M + 1) entries.
- **Result:** nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **It fails when:** `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite.
- **Method:** It solves a small set of linear equations by Gaussian elimination.

### pade_eval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Inputs:** `num`: the top polynomial factors, from the lowest power up. It must be finite and not empty. `den`: the bottom polynomial factors, from the lowest power up. It must be finite and not empty. `x`: the point (same type, no unit). It must be finite.
- **Result:** the value of the top divided by the bottom at `x`.
- **It fails when:** `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite.
- **Method:** It computes both polynomials with Horner's rule and divides.

## Integer relations and lattices
### pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Inputs:** `x`: the numbers (`f32` or `f64`, no unit). There must be 2 to 8, all finite. `max_coeff`: the largest whole-number factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `rel`: a list for the answer. It must have one entry for each number in `x`.
- **Result:** the count of steps that the search took. `rel` holds the whole-number factors.
- **It fails when:** `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps.
- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### lll_reduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Inputs:** `basis`: the vectors, one after the other, as whole numbers. Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. `dim`: the length of each vector. It must be from 1 to 8.
- **Result:** the count of swaps made. `basis` holds the reduced vectors.
- **It fails when:** `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows.
- **Method:** It runs the LLL method with exact whole numbers.

## Mathematical constants
### constant
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.
- **Inputs:** `c`: the name of the constant, from the list `Constant`: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`.
- **Result:** the constant as `f32` or `f64`, as you choose.
- **It fails when:** it never fails.
- **Method:** It reads a table of values that were set once, and rounds to the type that you choose.

### constant_dd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.
- **Inputs:** `c`: the name of the constant, from the list `Constant` (see `constant`).
- **Result:** two `f64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`.
- **It fails when:** it never fails.
- **Method:** It reads a table of values that were set once. `hi` is the nearest `f64` and `lo` is the rest.

## Recognizing constants
### find_poly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Inputs:** `x`: the number (`f32` or `f64`, no unit). It must be finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors, from the lowest power up. It must have 2 to 8 entries. The length sets the highest power plus 1.
- **Result:** nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.
- **It fails when:** `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits.
- **Method:** It runs PSLQ on the powers of `x`.

### identify_linear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Inputs:** `x`: the number (`f32` or `f64`, no unit). It must be finite. `basis`: the known numbers. There must be 1 to 7, all finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors. It must have one entry for `x` and one for each known number, so 2 to 8 entries.
- **Result:** nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.
- **It fails when:** `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`.
- **Method:** It runs PSLQ on `x` followed by the caller's known numbers.

### hermite_normal_form
**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.
- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20.
- **Result:** rank: whole number, independent row count; a: list of whole numbers, standard row form. All entries have no unit.
- **It fails when:** invalid_input: wrong shape or entry above 2^20; correct cols and a. no_value: integer overflow; use smaller entries.
- **Method:** It uses Euclid division on rows and makes each pivot positive.

### smith_normal_form
**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.
- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. `diag`: At least min(rows, cols) entries. 
- **Result:** rank: whole number, nonzero factor count; diag: list of whole numbers, positive factors dividing the next, then zeros; a: list of whole numbers, overwritten work matrix. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short diag; correct the matrix and provide min(rows, cols) output entries. no_value: integer overflow; use smaller entries.
- **Method:** It uses checked Euclid row and column steps.

### integer_kernel
**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.
- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `kernel`: At least cols * cols entries. 
- **Result:** rank: whole number, kernel dimension; kernel: list of whole numbers, first rank * cols entries form a row basis, remaining entries zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short kernel; meet rows + cols <= 8 and provide cols squared entries. no_value: integer overflow; use smaller entries.
- **Method:** It uses Hermite form of the transposed matrix with an identity matrix.

### solve_integer
**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.
- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `b`: One entry per row; abs(entry) <= 2^20. `x`: At least cols entries. 
- **Result:** One integer solution, one entry per column; extra entries are zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries, wrong b length or short x; correct the listed limits. no_value: integer overflow or no integer solution; reduce entries or change the equation.
- **Method:** It uses Hermite form and checked substitution.

### series_reciprocal
**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be nonzero. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence for a product equal to one.

### series_exp
**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence from the derivative of exp(f).

### series_log
**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be positive. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence from f times the derivative of log(f).

### quadratic_cf
**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.
- **Inputs:** `p`: abs(p) <= 2^20. `q`: Nonzero; abs(q) <= 2^20; divides d - p*p. `d`: Nonsquare; at most 2^40. `terms`: May be empty or short. 
- **Result:** n: whole number, prefix length; period: whole number, repeating length; terms: list of whole numbers, prefix then period, including the integer part, truncated to capacity. Unused entries remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square or large d, invalid p or q, or q does not divide d - p*p; correct those values.
- **Method:** It uses exact complete quotients and cycle detection.

### pell_negative
**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: n is square; choose nonsquare n. no_value: the period is even or a coordinate overflows; choose another n or a wider external method.
- **Method:** It uses the odd square-root period and its convergents.

### pell_nth
**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `k`: 1 through 2^32 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or k is zero; choose nonsquare n and positive k. no_value: a coordinate overflows; reduce k or choose another n.
- **Method:** It raises the fundamental Pell unit to power k by repeated squaring.

### pell_general
**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `c`: 0 < c*c < n. `out`: Storage for solution pairs. It may be empty or short.
- **Result:** count: whole number, full count of primitive pairs; out: list of coordinate pairs, up to the output capacity; each pair has whole-number x and y coordinates. Unused pairs remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square n or c fails 0 < c*c < n; correct n or c. no_value: the fundamental solution or an intermediate value overflows; choose smaller inputs.
- **Method:** It checks convergents below the fundamental positive Pell solution.

### pell_general_next
**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `x`: 0 through 2^64 - 1; residual and primitivity are not checked. `y`: 1 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or y is zero; use nonsquare n and positive y. no_value: the fundamental solution or successor overflows; choose smaller inputs.
- **Method:** It multiplies the pair by the fundamental positive Pell unit.

### farey_neighbors
**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.
- **Inputs:** `p`: abs(p) <= 2^31; coprime to q. `q`: 1 through 2^31. `n`: q through 2^31.
- **Result:** p1: whole number and q1: whole number, left numerator and denominator; p2: whole number and q2: whole number, right numerator and denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail or p and q are not coprime; reduce the fraction and correct the bounds.
- **Method:** It uses a modular inverse and determinant-one neighboring fractions.

### simplest_between
**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.
- **Inputs:** `p1`: abs(p1) <= 2^31; coprime to q1. `q1`: 1 through 2^31. `p2`: abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. `q2`: 1 through 2^31.
- **Result:** p and q: whole numbers, numerator and positive denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail, fractions are not reduced or endpoints are not ordered; reduce and order them.
- **Method:** It uses exact continued-fraction interval steps.

## Batch functions

The batch functions are in the Rust library only. They use scalar kernels and caller-owned output slices.

### batch_kernel

**In plain words:** Reports which batch implementation is active.

Returns `"scalar"` on every target. This function takes no input and cannot fail.

### pade_eval_batch

**In plain words:** Evaluates a rational polynomial at many points in one call.

Pass shared numerator and denominator coefficients, input points, and one result slot per point. Each slot has the same value bits or error as `pade_eval`. A wrong output length returns `BatchError` before writes.

### series_reciprocal_batch

**In plain words:** Computes the reciprocal of each input power series in one call.

Pass input series, mutable output series, and one result slot per series. Each lane follows `pade::series_reciprocal`, including partial writes on overflow. Wrong outer lengths return `BatchError` before writes. Output series contain 1 to 32 coefficients.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
