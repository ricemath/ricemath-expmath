# ricemath-expmath for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md)

## In plain words
`ricemath_expmath` is an Ada package that finds simple patterns in numbers. You give it a decimal number. It can find a short fraction, a continued fraction, a polynomial that has the number as a root, or a whole-number rule that fits the number. It also solves Pell equations, builds Pade fractions, reduces lattices and gives well-known constants.

The package uses the same exact rules as the Rust library. Many functions are generic: you make them with your float type, for example `Long_Float` or `Float`.

## Install
Use a copy of this repository. The crate is not in the Alire index yet. Use one of these two ways.

With Alire, add the crate from the copy. The crate name is `ricemath_expmath`, from `ada/alire.toml`:

```sh
alr with ricemath_expmath --use=path/to/ricemath-expmath/ada
```

Without Alire, build with `gprbuild`. Use the project file `ada/ricemath_expmath.gpr`. Add `with "path/to/ricemath-expmath/ada/ricemath_expmath.gpr";` to your GNAT project file.

The package needs Ada 2022.

## A complete example
This program writes the continued fraction of pi, the best fraction with a bottom number up to 1000, and the text of one error.

<!-- code of ada/examples/example_run.adb -->
```ada
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ada.Text_IO;
with Ricemath_Expmath.Contfrac;
with Ricemath_Expmath.Floats;
with Ricemath_Expmath.Rational;

package body Example_Run is
   package CF is new Ricemath_Expmath.Contfrac (Long_Float);
   package Ra is new Ricemath_Expmath.Rational (Long_Float);
   package Fl is new Ricemath_Expmath.Floats (Long_Float);
   use type Ricemath_Expmath.Status_Kind;

   procedure Run is
      Terms    : CF.Integer_Array (0 .. 39) := [others => 0];
      Count    : Natural;
      Complete : Boolean;
      Result   : CF.Outcome;
      Fraction : constant Ra.Fraction_Result :=
        Ra.Best_Rational (3.141592653589793, 1_000);
      Bad      : CF.Outcome;
   begin
      CF.Cf_Terms (3.141592653589793, Terms, Count, Complete, Result);
      if Result.Status = Ricemath_Expmath.Success then
         Ada.Text_IO.Put_Line
           ("count=" & Count'Image & " complete=" & Complete'Image);
         Ada.Text_IO.Put ("terms=");
         for I in 0 .. Count - 1 loop
            Ada.Text_IO.Put (Terms (I)'Image);
         end loop;
         Ada.Text_IO.New_Line;
      end if;
      if Fraction.Status = Ricemath_Expmath.Success then
         Ada.Text_IO.Put_Line
           ("best="
            & Fraction.Value.Numerator'Image
            & "/"
            & Fraction.Value.Denominator'Image);
      end if;
      CF.Cf_Terms (Fl.Nan, Terms, Count, Complete, Bad);
      if Bad.Status = Ricemath_Expmath.Failure then
         Ada.Text_IO.Put_Line (Ricemath_Expmath.Display (Bad.Fault));
      end if;
   end Run;
end Example_Run;
```

Its output is:

<!-- expected output of ada/examples/example_run.adb -->
```text
count= 27 complete=TRUE
terms= 3 7 15 1 292 1 1 1 2 1 3 1 14 3 3 2 1 3 3 7 2 1 1 3 2 42 2
best= 355/ 113
invalid input x: must be finite
```

## How to read an error
No function raises an exception for bad input. A function returns a result with a `Status` of `Success` or `Failure`. With `Success`, read `Value`. With `Failure`, read `Fault`. Its `Kind` is `Invalid_Input` (the call is wrong: the text names the argument and the reason) or `No_Value` (the call is fine, but no answer exists or it does not fit). `Ricemath_Expmath.Display (Fault)` gives a text such as `invalid input x: must be finite`. A callback or a table never crosses a call with an exception.

Numbers have no units: all inputs and results are dimensionless. Integers are `Long_Long_Integer` or `Unsigned_64`.

## Functions
Not in this language: constant, batch_kernel, pade_eval_batch, series_reciprocal_batch

`constant` has no Ada form: use [constant_dd](#constant_dd) and read `Hi`. The two batch functions and `batch_kernel` are for Rust only. The generic packages are `Contfrac`, `Rational`, `Identify`, `Pslq`, `Pade_Approximants` and `Floats`; `Quadratic`, `Lll` and `Constants` are plain packages.

New in this release: [constant_dd](#constant_dd), [find_poly](#find_poly), [identify_linear](#identify_linear), [quadratic_cf](#quadratic_cf), [pell_negative](#pell_negative), [pell_nth](#pell_nth), [pell_general](#pell_general) and [pell_general_next](#pell_general_next) are on this page with their errors. For example, `Ricemath_Expmath.Constants.Constant_DD (Pi)` gives `Hi = 3.141592653589793` and `Lo = 1.2246467991473532e-16`.

### cf_terms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

- **In Ada:** `Ricemath_Expmath.Contfrac.Cf_Terms`. x = [a0; a1, ...] by exact binary Euclid; Count/Complete mark its end. Invalid_Input: nonfinite x, then empty terms. No_Value: nonzero |x| outside [2^-62,2^62), then i64 overflow; earlier entries remain written.

### convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

- **In Ada:** `Ricemath_Expmath.Contfrac.Convergents`. p_k = a_k*p_(k-1)+p_(k-2), likewise q; seeds (0,1),(1,0). Invalid_Input: empty/bad terms, p length, q length, in order. No_Value: i64 multiply/add overflow; earlier entries remain written.

### cf_value
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

- **In Ada:** `Ricemath_Expmath.Contfrac.Cf_Value`. Exact dyadics first; else backward v = a_k + 1/v. Invalid_Input: empty terms or a later term below 1. No_Value: nonfinite value.

### best_rational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

- **In Ada:** `Ricemath_Expmath.Rational.Best_Rational`. Nearest p/q to the exact value of x with 1 <= q <= max_den. A tie goes to the smaller q, then the smaller p. Invalid_Input: x (nonfinite), max_den (outside 1 .. 2^31). No_Value: nonzero |x| outside [2^-30, 2^30).

### rational_within
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

- **In Ada:** `Ricemath_Expmath.Rational.Rational_Within`. Smallest-denominator p/q in [x - tol, x + tol], exact. For q = 1 the integer nearest x, a tie to the smaller. Invalid_Input: x (nonfinite), tol (nonfinite or outside [2^-30, 2^30]). No_Value: |x| range as above.

### sqrt_cf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

- **In Ada:** `Ricemath_Expmath.Quadratic.Sqrt_Cf`. sqrt(n) = [Root; Terms], dimensionless. No errors for any u64 n. Return the full period; write only the prefix that fits, excluding Root. Squares have period zero; unused slots stay unchanged.

### pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

- **In Ada:** `Ricemath_Expmath.Quadratic.Pell`. Fundamental positive x^2 - n*y^2 = 1, dimensionless integers. Convergents use one even period or two odd periods. Invalid_Input n: square. No_Value: x, then y, outside u64.

### pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

- **In Ada:** `Ricemath_Expmath.Pade_approximants.Pade`. Unitless P_L/Q_M: Q(0)=1, Q*c-P=O(x^(L+M+1)), increasing powers. Invalid_Input: bad sizes/nonfinite c. No_Value: singular/nonfinite.

### pade_eval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

- **In Ada:** `Ricemath_Expmath.Pade_approximants.Pade_Eval`. Unitless P(x)/Q(x) by Horner, increasing powers. Invalid_Input: empty/nonfinite num/den or x. No_Value: pole/overflow.

### pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

- **In Ada:** `Ricemath_Expmath.Pslq.Pslq`. Dimensionless relation sum (Rel(i)*X(i)) ~= 0, first nonzero positive. PSLQ with gamma = sqrt(4/3); tolerance 2^-39 or 2^-17 (f32). Invalid_Input: x (2..8 finite), rel (same size), max_coeff (>=1). No_Value: norm, reduction or integer overflow, bounds, iteration limit.

### lll_reduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

- **In Ada:** `Ricemath_Expmath.Lll.Lll_Reduce`. LLL reduction, delta = 3/4, in place. Value = number of swaps. Size reduction q = round (mu(k,k-1)); swap when B(k) < (3/4 - mu(k,k-1)^2) B(k-1). Dimensionless integers. Invalid_Input: dim (1..8), then basis (length, 1..8 vectors, |x| <= 2^20). No_Value: dependent vectors or i64 overflow.

### constant_dd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

- **In Ada:** `Ricemath_Expmath.Constants.Constant_DD`. Double-double pair of a constant, dimensionless, about 106 bits: Hi is the nearest Long_Float and Lo the nearest to C - Hi. The values are the table of the Rust crate. No input can fail; there is no single-precision pair.

### find_poly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

- **In Ada:** `Ricemath_Expmath.Identify.Find_Poly`. Dimensionless integers c_0 .. c_d with sum (c_i * x**i) ~= 0, where d = Coeffs'Length - 1; the last nonzero coefficient is positive. The result is a candidate from float precision, not a proof. Invalid_Input in this order: x (not finite), coeffs (2 to 8 entries), max_coeff (< 1), x (a power overflows). PSLQ No_Value errors pass.

### identify_linear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

- **In Ada:** `Ricemath_Expmath.Identify.Identify_Linear`. Dimensionless integers with c_0 * x + sum (c_i * basis (i)) ~= 0 and c_0 > 0: a candidate from float precision, not a proof. Invalid_Input in this order: x (not finite), basis (1 to 7 finite entries), coeffs (one per term), max_coeff (< 1). No_Value: PSLQ errors, or a relation that does not involve x.

### hermite_normal_form
**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

- **In Ada:** `Ricemath_Expmath.Lll.Hermite_Normal_Form`. Hermite normal form H = U A in place. Value = rank. Pivots positive, entries above a pivot in [0, pivot). Invalid_Input: cols, then a. No_Value: i64 overflow.

### smith_normal_form
**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

- **In Ada:** `Ricemath_Expmath.Lll.Smith_Normal_Form`. Smith form D = U A V, d_1 | d_2 | ...; A is work space. Value = rank. Invalid_Input: cols, a, then diag (length >= min (rows, cols)). No_Value: i64 overflow.

### integer_kernel
**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

- **In Ada:** `Ricemath_Expmath.Lll.Integer_Kernel`. Canonical row basis K of the integer kernel: A K^T = 0. The matrix has rows + cols <= 8. Value = kernel dimension; the first d*cols entries of Kernel hold the basis, the rest zero. Invalid_Input: cols, a, then kernel (length >= cols^2). No_Value: i64 overflow.

### solve_integer
**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

- **In Ada:** `Ricemath_Expmath.Lll.Solve_Integer`. One canonical integer solution of A x = b; free coordinates are zero. Form [H | U] = HNF ([A^T | I]), solve z H = b, then x = z U. Invalid_Input: cols, a, b (length rows, |x| <= 2^20), then x (length >= cols). No_Value: i64 overflow or no integer solution.

### series_reciprocal
**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

- **In Ada:** `Ricemath_Expmath.Pade_approximants.Series_Reciprocal`. Unitless series. Invalid_Input: bad out/f/domain. No_Value: nonfinite. g=1/f: g_0=1/f_0; g_i=-sum(f_k*g_(i-k))/f_0; domain f_0/=0.

### series_exp
**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

- **In Ada:** `Ricemath_Expmath.Pade_approximants.Series_Exp`. Unitless. Invalid_Input: bad out/f. No_Value: nonfinite output. g=exp(f): g_0=exp(f_0); g_i=sum((k*f_k)*g_(i-k))/i; any finite f_0.

### series_log
**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

- **In Ada:** `Ricemath_Expmath.Pade_approximants.Series_Log`. Unitless. Invalid_Input: bad out/f/domain. No_Value: nonfinite output. g=log(f): g_0=log(f_0); g_i=(f_i-sum((k*g_k)*f_(i-k))/i)/f_0. Domain f_0>0; the sum uses k=1..i-1 (other series use k=1..i).

### quadratic_cf
**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

- **In Ada:** `Ricemath_Expmath.Quadratic.Quadratic_Cf`. (p + sqrt(d)) / q as a continued fraction, dimensionless integers. Return preperiod and period lengths, both including a_0. Write only the prefix of preperiod + period terms that fits; others stay as is. Invalid_Input in this order: d (square or > 2^40), q (zero or |q| > 2^20), p (|p| > 2^20), q (does not divide d - p*p).

### pell_negative
**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

- **In Ada:** `Ricemath_Expmath.Quadratic.Pell_Negative`. Smallest positive x^2 - n*y^2 = -1, dimensionless integers. Invalid_Input n: square. No_Value: even period, or x or y outside u64.

### pell_nth
**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

- **In Ada:** `Ricemath_Expmath.Quadratic.Pell_Nth`. K-th positive solution of x^2 - n*y^2 = 1, (x1 + y1 sqrt(n))^k. Invalid_Input: n (square), then k (zero). No_Value: outside u64 or u128.

### pell_general
**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

- **In Ada:** `Ricemath_Expmath.Quadratic.Pell_General`. Primitive positive solutions of x^2 - n*y^2 = c, by increasing y. Return the full count; write only the prefix that fits in Output. Invalid_Input: n (square or < 2), then c (not 0 < c*c < n). No_Value: the fundamental Pell solution is outside u64.

### pell_general_next
**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

- **In Ada:** `Ricemath_Expmath.Quadratic.Pell_General_Next`. Next solution (x*x1 + n*y*y1, x*y1 + y*x1) of the same class. Invalid_Input: n (square or < 2), then y (zero). No_Value: outside u64.

### farey_neighbors
**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

- **In Ada:** `Ricemath_Expmath.Rational.Farey_Neighbors`. Neighbors of reduced p/q among fractions with denominator <= n. Invalid_Input: q (zero), p (not reduced or |p| > 2^31), n (< q or > 2^31), in this order. No_Value: result outside i64 or u32.

### simplest_between
**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

- **In Ada:** `Ricemath_Expmath.Rational.Simplest_Between`. Simplest fraction strictly between p1/q1 < p2/q2; an integer inside wins, the one nearest zero. Invalid_Input: q1, q2 (zero), p1 (|p1| > 2^31), p2 (|p2| > 2^31 or interval not ordered), in order.

## Release notes
- 0.1.2: the Ada package has the functions of the Rust library, except the three that are named above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
