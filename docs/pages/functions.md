# ricemath-expmath

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

## In plain words
`ricemath-expmath` is a library that finds simple patterns in numbers. You give it a decimal number, and it can find a short fraction, a simple formula, or a whole-number rule that fits the number.

**What you can do with it:**
- Replace a long decimal by a short fraction. [best_rational](#best_rational) gives 355/113 for pi when the bottom may be at most 113. [rational_within](#rational_within) gives the simplest fraction within an error that you accept.
- Write a number as a [continued fraction](https://en.wikipedia.org/wiki/Continued_fraction), a list of whole numbers, and go back again: [cf_terms](#cf_terms), [convergents](#convergents) and [cf_value](#cf_value).
- Solve the [Pell equation](https://en.wikipedia.org/wiki/Pell%27s_equation) `x*x - n*y*y = 1` and its relatives: [pell](#pell), [pell_negative](#pell_negative), [pell_nth](#pell_nth) and [pell_general](#pell_general). Find the repeating pattern of a square root with [sqrt_cf](#sqrt_cf).
- Guess the exact formula behind a number. [find_poly](#find_poly) finds a polynomial with the number as a root. [identify_linear](#identify_linear) ties the number to known constants. [pslq](#pslq) searches any list of numbers.
- Turn a long [power series](https://en.wikipedia.org/wiki/Power_series) into a short fraction of two polynomials with [pade](#pade), and evaluate it with [pade_eval](#pade_eval). [series_reciprocal](#series_reciprocal), [series_exp](#series_exp) and [series_log](#series_log) build the series.
- Make the vectors of a <abbr title="a regular grid of points that you get from whole-number combinations of some vectors">lattice</abbr> short with [lll_reduce](#lll_reduce). Work with whole-number matrices with [hermite_normal_form](#hermite_normal_form), [smith_normal_form](#smith_normal_form), [integer_kernel](#integer_kernel) and [solve_integer](#solve_integer).
- Get well-known constants, such as pi, as `f32`, `f64` or a <abbr title="a number stored as the sum of two f64 values, which gives about twice the digits of one f64">double-double</abbr> pair: [constant](#constant) and [constant_dd](#constant_dd).
- Run the same job on many inputs in one call (Rust only): [pade_eval_batch](#pade_eval_batch) and [series_reciprocal_batch](#series_reciprocal_batch).

**Who uses it:**
- A number theorist or a student who computes a number and wants to guess its exact law before a proof. [pslq](#pslq) and [find_poly](#find_poly) serve this work.
- A numerical analyst who needs a fast short formula for a function. A [Pade approximant](https://en.wikipedia.org/wiki/Pad%C3%A9_approximant) is often more exact than the sum of powers that it copies.
- An engineer who needs a ratio, such as the teeth of two gears, that is close to a decimal and has a small denominator. [rational_within](#rational_within) serves this work.
- A computer scientist who works with lattices, for example in cryptography. [lll_reduce](#lll_reduce) handles small lattices of up to 8 vectors.

**Main topics:**
- [Continued fractions](https://en.wikipedia.org/wiki/Continued_fraction): write a number as a list of whole numbers. Stopping early gives a good fraction.
- [Diophantine approximation](https://en.wikipedia.org/wiki/Diophantine_approximation) and the [Farey sequence](https://en.wikipedia.org/wiki/Farey_sequence): find fractions that are close to a number and have a small bottom number.
- [Pell's equation](https://en.wikipedia.org/wiki/Pell%27s_equation): find whole numbers x and y with `x*x - n*y*y = 1`.
- [Pade approximants](https://en.wikipedia.org/wiki/Pad%C3%A9_approximant): copy a long sum of powers with a fraction of two short polynomials.
- [Integer relation algorithms](https://en.wikipedia.org/wiki/Integer_relation_algorithm) such as PSLQ: find whole numbers that combine a list of numbers into zero.
- [Lattice basis reduction](https://en.wikipedia.org/wiki/Lenstra%E2%80%93Lenstra%E2%80%93Lov%C3%A1sz_lattice_basis_reduction_algorithm) (the LLL method), the [Hermite normal form](https://en.wikipedia.org/wiki/Hermite_normal_form) and the [Smith normal form](https://en.wikipedia.org/wiki/Smith_normal_form): tools for whole-number vectors and matrices.
- [Mathematical constants](https://en.wikipedia.org/wiki/Mathematical_constant) and [double-double arithmetic](https://en.wikipedia.org/wiki/Double-double_arithmetic): constants with about twice the digits of an `f64`.
- [Experimental mathematics](https://en.wikipedia.org/wiki/Experimental_mathematics): compute a number first, then guess the law behind it. The recognizing functions work this way.

**A small example.** Pi as an `f64` with the largest denominator 113 gives the fraction 355/113. The square root of 2 gives the polynomial `x*x - 2`, which has the factors -2, 0, 1 from the lowest power up. Both results come from the examples in the library tests.

```rust
use ricemath_expmath::{best_rational, find_poly};

let (p, q) = best_rational(core::f64::consts::PI, 113)?; // (355, 113)
let mut coeffs = [0; 3];
find_poly(core::f64::consts::SQRT_2, 100, 1000, &mut coeffs)?; // [-2, 0, 1]
```

The library never allocates. You give it output lists that it fills. A function that cannot give a result returns an <abbr title="a value that says which input is wrong, or why no result exists">Error</abbr>.

## Words to know
- **[Float](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a number with a decimal point, stored in the computer. `f64` keeps about 15 digits. `f32` keeps about 7 digits.
- **[Fraction](https://en.wikipedia.org/wiki/Fraction)** (in school, a rational number): one whole number over another, such as 355/113. The top is the numerator. The bottom is the denominator.
- **[Continued fraction](https://en.wikipedia.org/wiki/Continued_fraction):** a way to write a number as a list of whole numbers. Each whole number is a term. Example: 3, 7, 15, 1 stands for pi (3.14159...).
- **Convergent:** a fraction that you get when you stop a [continued fraction](https://en.wikipedia.org/wiki/Continued_fraction) early. It is a good guess for the number.
- **[Pell equation](https://en.wikipedia.org/wiki/Pell%27s_equation):** the puzzle "x times x minus n times y times y equals 1". You look for whole numbers x and y.
- **[Pade approximant](https://en.wikipedia.org/wiki/Pad%C3%A9_approximant):** a fraction of two short polynomials that copies a long sum of powers. It is often more exact than the sum.
- **[Polynomial](https://en.wikipedia.org/wiki/Polynomial):** a sum of powers of x with number factors, such as x times x minus 2.
- **[Power series](https://en.wikipedia.org/wiki/Power_series):** an endless sum of powers of x with number factors. The factors are the coefficients. A [Taylor series](https://en.wikipedia.org/wiki/Taylor_series) is a power series that copies a function.
- **[Algebraic number](https://en.wikipedia.org/wiki/Algebraic_number):** a number that is a root of a polynomial with whole-number factors. The square root of 2 is one.
- **[Integer relation](https://en.wikipedia.org/wiki/Integer_relation_algorithm):** a list of whole numbers that, used as factors for a list of numbers, gives zero when you add the products.
- **[PSLQ](https://en.wikipedia.org/wiki/Integer_relation_algorithm):** a method that looks for an integer relation.
- **[Lattice basis](https://en.wikipedia.org/wiki/Lattice_(group)):** a list of whole-number vectors. A vector is a list of numbers, such as a point on a map. The lattice is all whole-number combinations of them.
- **[LLL reduction](https://en.wikipedia.org/wiki/Lenstra%E2%80%93Lenstra%E2%80%93Lov%C3%A1sz_lattice_basis_reduction_algorithm):** a method that makes the vectors of a lattice basis short and nearly at right angles.
- **[Hermite normal form](https://en.wikipedia.org/wiki/Hermite_normal_form):** a standard row form of a whole-number matrix.
- **[Smith normal form](https://en.wikipedia.org/wiki/Smith_normal_form):** a diagonal form of a whole-number matrix, where each nonzero number divides the next.
- **[Kernel](https://en.wikipedia.org/wiki/Kernel_(linear_algebra)):** the vectors that a matrix sends to zero.
- **[Rank](https://en.wikipedia.org/wiki/Rank_(linear_algebra)):** the count of independent rows of a matrix.
- **[Farey sequence](https://en.wikipedia.org/wiki/Farey_sequence):** all reduced fractions up to a given denominator, in order.
- **[Quadratic irrational](https://en.wikipedia.org/wiki/Quadratic_irrational_number):** a number of the form (p + square root of d) / q, where d is not a perfect square.
- **[Double-double](https://en.wikipedia.org/wiki/Double-double_arithmetic):** a number stored as two `f64` values added together. It keeps about 32 digits.
- **[Mathematical constant](https://en.wikipedia.org/wiki/Mathematical_constant):** a number with one fixed value, such as pi or e.
- **[Horner's rule](https://en.wikipedia.org/wiki/Horner%27s_method):** a way to compute a polynomial with one multiply and one add for each factor.
- **[Coprime](https://en.wikipedia.org/wiki/Coprime_integers):** two whole numbers that have no common factor above 1. A fraction in lowest terms has a coprime top and bottom.
- **Error:** the answer of a function that has no result. It says which input is wrong, or why no result exists. `InvalidInput` names the wrong input. `NoValue` means that the inputs are valid but the method has no result.

Number forms: `name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; and `name_ratio` takes integers or exact ratios. Ratio results are exact for simple arithmetic formulas; other functions convert inputs once to `f64`. A 64-bit integer that `f64` cannot hold exactly is an error. The complete list is `docs/number-forms.tsv`.

## How the parts fit together
![A map of the seven function groups and the arrows between them](../images/call-map.svg)

- **Continued fractions:** call [cf_terms](#cf_terms) first. Then call [convergents](#convergents) for exact fractions, or [cf_value](#cf_value) to get a float back.
- **Rational approximations:** [best_rational](#best_rational) limits the denominator. [rational_within](#rational_within) limits the error. [farey_neighbors](#farey_neighbors) and [simplest_between](#simplest_between) work on fractions that you already have.
- **Square roots and Pell:** [sqrt_cf](#sqrt_cf) shows the repeating terms. [pell](#pell) is the usual next call. [pell_nth](#pell_nth), [pell_negative](#pell_negative), [pell_general](#pell_general) and [pell_general_next](#pell_general_next) extend it. [quadratic_cf](#quadratic_cf) covers the more general numbers (p + square root of d) / q.
- **Series and Pade:** build or take the series factors. Use [series_reciprocal](#series_reciprocal), [series_exp](#series_exp) or [series_log](#series_log) if you need them. Call [pade](#pade). Then call [pade_eval](#pade_eval) to get values.
- **Integer relations:** [pslq](#pslq) searches a list of floats. [lll_reduce](#lll_reduce) shortens exact whole-number vectors. [hermite_normal_form](#hermite_normal_form), [smith_normal_form](#smith_normal_form), [integer_kernel](#integer_kernel) and [solve_integer](#solve_integer) work on whole-number matrices.
- **Recognizing constants:** [find_poly](#find_poly) and [identify_linear](#identify_linear) call [pslq](#pslq) for you. Pass [constant](#constant) results as the known numbers of [identify_linear](#identify_linear).
- **Use instead of:** use [best_rational](#best_rational) instead of [cf_terms](#cf_terms) plus [convergents](#convergents) when you want one fraction only. Use [find_poly](#find_poly) or [identify_linear](#identify_linear) instead of [pslq](#pslq) when your list has a known shape. Use [constant_dd](#constant_dd) instead of [constant](#constant) when 15 digits are not enough.
- **Batch (Rust only):** [pade_eval_batch](#pade_eval_batch) and [series_reciprocal_batch](#series_reciprocal_batch) repeat one job over many inputs.

## Continued fractions
![The convergents of pi, 3, 22/7, 333/106 and 355/113, sit on alternate sides of pi and come closer each time](../images/convergents-of-pi.svg)

### cf_terms
**Sources:** No source has been read for this method yet.
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

**More detail:** A [continued fraction](https://en.wikipedia.org/wiki/Continued_fraction) writes a number as a whole part plus 1 over (a whole number plus 1 over (...)), and the whole numbers are the terms. For pi the first four terms are 3, 7, 15 and 1. The function reads the exact binary value that the float stores, not the decimal that you typed, so the expansion is finite. It divides the numerator by the denominator again and again, as in the [Euclidean algorithm](https://en.wikipedia.org/wiki/Euclidean_algorithm), with 128-bit whole numbers. If `terms` is too short, the function fills it and returns `false`.

**How it fits:** Give the terms to [convergents](#convergents) for the fractions, or to [cf_value](#cf_value) to go back to a number. [best_rational](#best_rational) uses the same idea when you want one good fraction only.

- **Inputs:** `x`: the number to expand (`f32` or `f64`, no unit). It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. `terms`: an empty list that the function fills. It must have room for at least 1 term.
- **Result:** the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.
- **It fails when:** `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number.
- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### convergents
**Sources:** No source has been read for this method yet.
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

**More detail:** A convergent is the fraction that you get when you stop a [continued fraction](https://en.wikipedia.org/wiki/Continued_fraction) after some term. For the terms 3, 7, 15, 1 the numerators are 3, 22, 333, 355 and the denominators are 1, 7, 106, 113, so the last convergent is 355/113, a good guess for pi. Each new numerator is the term times the last numerator, plus the one before, and the denominators follow the same rule. Every fraction is in lowest terms. The function stops with an error if a number does not fit in a 64-bit whole number.

**How it fits:** Take the terms from [cf_terms](#cf_terms). Use [cf_value](#cf_value) when you want only the final value as a float. Use [best_rational](#best_rational) when you have a limit for the denominator.

- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. `p`: a list for the numerators. It must have one entry for each term. `q`: a list for the denominators. It must have one entry for each term.
- **Result:** nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.
- **It fails when:** `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number.
- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### cf_value
**Sources:** No source has been read for this method yet.
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

**More detail:** This function goes the other way from [cf_terms](#cf_terms). It computes `a0 + 1 / (a1 + 1 / (a2 + ...))` for the terms that you give. It first rebuilds the exact fraction with 128-bit whole numbers. If that value is an exact binary fraction that the float type can hold, you get it exactly. Otherwise it works from the last term back to the first, with one division for each term, so `f32` keeps fewer digits than `f64`. For example, the terms 3, 7, 16 give 355/113.

**How it fits:** Pass `&terms[..n]` from [cf_terms](#cf_terms), not the unused zeros after them. Use [convergents](#convergents) when you need the exact numerator and denominator.

- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more.
- **Result:** the value as `f32` or `f64`, as you choose.
- **It fails when:** `terms` is empty or has a term below 1 after the first; or the value is not finite.
- **Method:** It works from the last term back to the first, with one division for each term.

## Rational approximations
### best_rational
**Sources:** No source has been read for this method yet.
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

**More detail:** Many fractions are close to a number. This function picks the closest one whose denominator is at most `max_den`. For pi and `max_den` 113 it gives 355/113. It builds the [continued fraction](https://en.wikipedia.org/wiki/Continued_fraction) of the exact binary value of `x` and forms the convergents while the denominator stays within the limit. It also tries one <abbr title="a fraction between two convergents, made from a partial step of the continued fraction">semiconvergent</abbr>, and it keeps the closer fraction (a tie goes to the smaller denominator). The input must be 0 or have a size from 2^-30 up to (not including) 2^30.

**How it fits:** Use [rational_within](#rational_within) when you know an error limit instead of a denominator limit. [cf_terms](#cf_terms) and [convergents](#convergents) show the steps in the middle. [farey_neighbors](#farey_neighbors) lists the fractions next to a result.

- **Inputs:** `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `max_den`: the largest denominator allowed (whole number). It must be from 1 up to 2^31.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### rational_within
**Sources:** No source has been read for this method yet.
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

**More detail:** You give an error limit `tol`. The function looks at the closed range from `x - tol` to `x + tol`. It returns the fraction with the smallest denominator in that range. For pi and `tol` 0.002 the answer is 22/7. `tol` is a plain distance in the units of `x`, not a percentage and not a count of digits. If a whole number lies in the range, the function returns the whole number nearest to `x`.

**How it fits:** Use [best_rational](#best_rational) when you limit the denominator instead. [simplest_between](#simplest_between) does the same job for a range between two fractions.

- **Inputs:** `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `tol`: the largest error that you accept, same type as `x`. It must be finite and from 2^-30 to 2^30.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

## Square roots and the Pell equation
### sqrt_cf
**Sources:** No source has been read for this method yet.
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

**More detail:** The square root of a whole number that is not a perfect square has a [periodic continued fraction](https://en.wikipedia.org/wiki/Periodic_continued_fraction): after the first term, the same terms repeat. For n = 7 the first term is 2, and the repeating terms are 1, 1, 1, 4. The function returns the first term and the length of the repeating part. A perfect square (0 included) has a repeat of length 0. It uses exact whole-number steps, and it works for every `u64`. Even when `terms` is empty, it returns the full length of the repeat.

**How it fits:** [pell](#pell) uses the same expansion to solve its equation. [quadratic_cf](#quadratic_cf) handles the more general numbers (p + square root of d) / q, with smaller limits.

- **Inputs:** `n`: the whole number (0 to 2^64 minus 1). `terms`: a list that the function fills with the repeating terms. It may be empty or short.
- **Result:** the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.
- **It fails when:** it never fails. A short `terms` list only means that some terms are not written.
- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### pell
**Sources:** No source has been read for this method yet.
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

**More detail:** The [Pell equation](https://en.wikipedia.org/wiki/Pell%27s_equation) asks for whole numbers x and y with `x*x - n*y*y = 1`. The pair x/y then lies very close to the square root of n, so the answer is one of the convergents of that square root. The function checks them one by one and returns the smallest solution with y above 0. This solution can be large: for n = 61 it is x = 1766319049 and y = 226153980. If the repeat of the square root has an even length, the answer is the convergent just before the last term of one repeat, and if the length is odd, the function goes through two repeats. Checks use 128-bit numbers, so they do not overflow.

**How it fits:** [sqrt_cf](#sqrt_cf) shows the repeat that this function uses. [pell_nth](#pell_nth) gives later solutions. [pell_negative](#pell_negative) solves the same equation with -1 on the right. [pell_general](#pell_general) solves it with other numbers on the right.

- **Inputs:** `n`: the whole number in the equation (0 to 2^64 minus 1). It must not be a perfect square.
- **Result:** the pair (x, y), the smallest solution with y above 0.
- **It fails when:** `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number.
- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

## Pade approximants
### pade
**Sources:** No source has been read for this method yet.
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

**More detail:** A [power series](https://en.wikipedia.org/wiki/Power_series) is an endless sum `c0 + c1 x + c2 x^2 + ...`. A [Pade approximant](https://en.wikipedia.org/wiki/Pad%C3%A9_approximant) replaces it with a fraction of two short polynomials, `P(x) / Q(x)`, with a top of degree at most L and a bottom of degree at most M. The series of the fraction agrees with the original series up to the power `x^(L+M)`. The function sets the first factor of the bottom to 1. It then solves M linear equations for the other bottom factors, and it reads the top factors from the result. For exp(x) with L = M = 1 you get `(1 + x/2) / (1 - x/2)`. With M = 0 you get the plain Taylor polynomial.

**How it fits:** Build the input series with [series_reciprocal](#series_reciprocal), [series_exp](#series_exp) or [series_log](#series_log) when you need them. Then call [pade_eval](#pade_eval) to get values of the fraction.

- **Inputs:** `c`: the series factors, from the lowest power up (`f32` or `f64`, no unit). It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. `num`: a list for the top polynomial. It must not be empty. `den`: a list for the bottom polynomial. It must not be empty. `work`: a scratch list. It needs at least M times (M + 1) entries.
- **Result:** nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **It fails when:** `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite.
- **Method:** It solves a small set of linear equations by Gaussian elimination.

### pade_eval
**Sources:** No source has been read for this method yet.
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

**More detail:** This function computes `P(x) / Q(x)` for the top and bottom polynomials that you give. It uses [Horner's rule](https://en.wikipedia.org/wiki/Horner%27s_method): it multiplies and adds step by step, so it needs no powers. For the fraction `(1 + 0.5 x) / (1 - 0.5 x)` at x = 0.5 the result is 5/3. The function fails if the bottom is zero at `x`, which is a <abbr title="a point where the bottom of a fraction is zero, so the fraction has no value">pole</abbr>. All three inputs must use the same float type.

**How it fits:** Take `num` and `den` from [pade](#pade). To evaluate at many points in one call, use [pade_eval_batch](#pade_eval_batch).

- **Inputs:** `num`: the top polynomial factors, from the lowest power up. It must be finite and not empty. `den`: the bottom polynomial factors, from the lowest power up. It must be finite and not empty. `x`: the point (same type, no unit). It must be finite.
- **Result:** the value of the top divided by the bottom at `x`.
- **It fails when:** `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite.
- **Method:** It computes both polynomials with Horner's rule and divides.

## Integer relations and lattices
### pslq
**Sources:** Ferguson, Bailey and Arno (1999), Analysis of PSLQ, an integer relation finding algorithm; algorithm; no locator yet. No one has read this work for this library yet.
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

**More detail:** An [integer relation](https://en.wikipedia.org/wiki/Integer_relation_algorithm) for numbers x1, ..., xn is a list of whole numbers m1, ..., mn, not all zero, with `m1*x1 + ... + mn*xn = 0`. The [PSLQ](https://en.wikipedia.org/wiki/Integer_relation_algorithm) search finds one by reducing the numbers step by step. For ln 2, ln 3 and ln 6 it finds 1, 1, -1, because ln 2 + ln 3 - ln 6 = 0. Floats are rounded, so "zero" means "zero within a small error": 2^-39 for `f64` and 2^-17 for `f32`. A result is therefore a strong hint, not a proof. The function accepts 2 to 8 numbers, and it fails if the whole-number factors would be larger than `max_coeff`.

**How it fits:** [find_poly](#find_poly) and [identify_linear](#identify_linear) call this function for two common cases. [lll_reduce](#lll_reduce) is a related tool for exact whole-number vectors.

- **Inputs:** `x`: the numbers (`f32` or `f64`, no unit). There must be 2 to 8, all finite. `max_coeff`: the largest whole-number factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `rel`: a list for the answer. It must have one entry for each number in `x`.
- **Result:** the count of steps that the search took. `rel` holds the whole-number factors.
- **It fails when:** `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps.
- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### lll_reduce
**Sources:** Lenstra, Lenstra and Lovász (1982), Factoring polynomials with rational coefficients; see-also; no locator yet. No one has read this work for this library yet.
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

**More detail:** A [lattice](https://en.wikipedia.org/wiki/Lattice_(group)) is the set of all whole-number combinations of some vectors. Many bases give the same lattice, and some are long and skewed. The [LLL method](https://en.wikipedia.org/wiki/Lenstra%E2%80%93Lenstra%E2%80%93Lov%C3%A1sz_lattice_basis_reduction_algorithm) finds a basis of short vectors at nearly right angles, in a small number of steps. For the vectors (1, 0) and (5, 1) it gives (1, 0) and (0, 1), and the lattice stays the same. The function works in place on 1 to 8 vectors that do not depend on each other, with entries up to 2^20 in size. It returns the number of swaps.

**How it fits:** [hermite_normal_form](#hermite_normal_form) and [smith_normal_form](#smith_normal_form) give two other standard forms for whole-number matrices. [pslq](#pslq) works on floats, and this function works on exact whole numbers.

- **Inputs:** `basis`: the vectors, one after the other, as whole numbers. Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. `dim`: the length of each vector. It must be from 1 to 8.
- **Result:** the count of swaps made. `basis` holds the reduced vectors.
- **It fails when:** `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows.
- **Method:** It runs the LLL method with exact whole numbers.

## Mathematical constants

![The vectors (1, 0) and (5, 1) become (1, 0) and (0, 1), and both pairs make the same grid points](../images/lll-basis.svg)

### constant
**Sources:** No source has been read for this method yet.
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.

**More detail:** A mathematical constant is a number with one fixed value, such as pi. The 12 names are pi, e, ln 2, ln 10, the square roots of 2 and 3, the golden ratio, Euler's constant, Catalan's constant, Apery's constant (zeta of 3), Khinchin's constant and Glaisher's constant. The function returns the float nearest to the true constant. For `f32` it rounds the true constant once. If you cast the `f64` value to `f32`, you round twice, and the last bit can differ. The values come from a fixed table, so every computer gives the same bits.

**How it fits:** [constant_dd](#constant_dd) gives about twice the digits. Pass a result as one of the known numbers in `basis` of [identify_linear](#identify_linear).

- **Inputs:** `c`: the name of the constant, from the list `Constant`: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`.
- **Result:** the constant as `f32` or `f64`, as you choose.
- **It fails when:** it never fails.
- **Method:** It reads a table of values that were set once, and rounds to the type that you choose.
- **In Ada:** Ada has no `constant`: use `Constant_DD` and read `Hi`.

### constant_dd
**Sources:** No source has been read for this method yet.
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

**More detail:** A <abbr title="a number stored as the sum of two f64 values, which gives about twice the digits of one f64">double-double</abbr> pair `(hi, lo)` stores a constant in two `f64` numbers. `hi` is the `f64` nearest to the constant. `lo` is the `f64` nearest to the rest, `constant - hi`. Together `hi + lo` keep about 106 bits, which is about 32 digits. `lo` is never larger than half an `f64` epsilon times `hi`. If you add `hi + lo` in `f64`, you only get `hi` back, so keep the two parts apart.

**How it fits:** [constant](#constant) gives the nearest single value. There is no `f32` pair. Use the pair for work that needs more than the 15 digits of one `f64`.

- **Inputs:** `c`: the name of the constant, from the list `Constant` (see `constant`).
- **Result:** two `f64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`.
- **It fails when:** it never fails.
- **Method:** It reads a table of values that were set once. `hi` is the nearest `f64` and `lo` is the rest.
- **In Go:** `expmath.ConstantDD(expmath.Pi)` returns `hi=3.141592653589793 lo=1.2246467991473532e-16`. It fails only for a `ConstantKind` outside the 12 names (`invalid input c: unknown constant`).

- **In Perl:** `my ($hi, $lo) = constant_dd($c)` returns the two components in list context. Integer codes 0 through 11 follow the C constant order; other codes raise `InvalidInput` for `c`. See [the Perl README](../../perl/README.md#constants).

## Recognizing constants
- **In Ada:** `Ricemath_Expmath.Constants.Constant_DD (Pi)` returns `Hi = 3.141592653589793` and `Lo = 1.2246467991473532e-16`. It cannot fail. See [the Ada page](../ada.md#constant_dd).

### find_poly
**Sources:** Ferguson, Bailey and Arno (1999), Analysis of PSLQ, an integer relation finding algorithm; algorithm; no locator yet. No one has read this work for this library yet.
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

**More detail:** A number is an [algebraic number](https://en.wikipedia.org/wiki/Algebraic_number) if it is a root of a polynomial with whole-number factors. This function tries the numbers 1, x, x^2, ..., x^d with [pslq](#pslq). A relation `c0 + c1 x + ... + cd x^d = 0` is the polynomial: for the square root of 2 you get -2, 0, 1, which means `x^2 - 2`. `coeffs` must hold the degree plus 1 entries, and the last nonzero factor is positive. The `pslq` tolerance is 2^-39 for `f64` and 2^-17 for `f32`, so prefer `f64`. Treat the result as a candidate and check it with more digits.

**How it fits:** [identify_linear](#identify_linear) is the sibling for a mix of known constants. [pslq](#pslq) is the search that runs underneath.

- **Inputs:** `x`: the number (`f32` or `f64`, no unit). It must be finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors, from the lowest power up. It must have 2 to 8 entries. The length sets the highest power plus 1.
- **Result:** nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.
- **It fails when:** `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits.
- **Method:** It runs PSLQ on the powers of `x`.
- **In Ada:** `Ricemath_Expmath.Identify.Find_Poly` fills `Coeffs` and sets a `Result` with `Status` `Success` or `Failure`. See [the Ada page](../ada.md#find_poly).

### identify_linear
**Sources:** Ferguson, Bailey and Arno (1999), Analysis of PSLQ, an integer relation finding algorithm; algorithm; no locator yet. No one has read this work for this library yet.
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

**More detail:** You give a number `x` and a list of known numbers `b1, ..., bk`, such as pi. The function looks for whole numbers `c0, ..., ck` with `c0*x + c1*b1 + ... + ck*bk = 0` and `c0` above 0, so that `x = -(c1*b1 + ... + ck*bk) / c0`. Put 1.0 in the list if you want a plain fraction as a part of the answer. For x = 0.5 + 2 pi and the list 1, pi, the answer is 2, -1, -4. A result is a candidate, not a proof. The tolerance is 2^-39 for `f64`, so prefer `f64`.

**How it fits:** Take the known numbers from [constant](#constant). [find_poly](#find_poly) is the sibling for powers of one number. [pslq](#pslq) finds a relation among any list.

- **Inputs:** `x`: the number (`f32` or `f64`, no unit). It must be finite. `basis`: the known numbers. There must be 1 to 7, all finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors. It must have one entry for `x` and one for each known number, so 2 to 8 entries.
- **Result:** nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.
- **It fails when:** `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`.
- **Method:** It runs PSLQ on `x` followed by the caller's known numbers.
- **In Ada:** `Ricemath_Expmath.Identify.Identify_Linear` fills `Coeffs` and sets a `Result`. See [the Ada page](../ada.md#identify_linear).

### hermite_normal_form
**Sources:** No source has been read for this method yet.
**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

**More detail:** The rows of a whole-number matrix make a [lattice](https://en.wikipedia.org/wiki/Lattice_(group)). The [Hermite normal form](https://en.wikipedia.org/wiki/Hermite_normal_form) is a standard row form of the same lattice, with the nonzero rows first. Each pivot (first nonzero entry of a row) is positive, and the entries above a pivot lie from 0 up to (not including) the pivot. Two matrices with the same row lattice give the same form, so you can compare them. For the rows (2, 4) and (4, -6) the result is (2, 4) and (0, 14), and the rank is 2. The function allows up to 8 rows and 8 columns, with entries up to 2^20.

**How it fits:** [smith_normal_form](#smith_normal_form) gives the diagonal factors of the same matrix. [integer_kernel](#integer_kernel) and [solve_integer](#solve_integer) build on this form. [lll_reduce](#lll_reduce) finds short vectors of a lattice.

- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20.
- **Result:** rank: whole number, independent row count; a: list of whole numbers, standard row form. All entries have no unit.
- **It fails when:** invalid_input: wrong shape or entry above 2^20; correct cols and a. no_value: integer overflow; use smaller entries.
- **Method:** It uses Euclid division on rows and makes each pivot positive.

### smith_normal_form
**Sources:** No source has been read for this method yet.
**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

**More detail:** The [Smith normal form](https://en.wikipedia.org/wiki/Smith_normal_form) turns a whole-number matrix into a diagonal matrix. Each nonzero diagonal number divides the next one, and the zeros come last. The count of nonzero numbers is the rank. These numbers describe the matrix over the whole numbers, and they are unique. For the matrix with rows (2, 4) and (4, -6) they are 2 and 14, and their product 28 is the size of the determinant -28. The input matrix is used as scratch space and changes.

**How it fits:** [hermite_normal_form](#hermite_normal_form) gives a row form of the same matrix. [integer_kernel](#integer_kernel) and [solve_integer](#solve_integer) work with the same kind of whole-number matrix.

- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. `diag`: At least min(rows, cols) entries. 
- **Result:** rank: whole number, nonzero factor count; diag: list of whole numbers, positive factors dividing the next, then zeros; a: list of whole numbers, overwritten work matrix. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short diag; correct the matrix and provide min(rows, cols) output entries. no_value: integer overflow; use smaller entries.
- **Method:** It uses checked Euclid row and column steps.

### integer_kernel
**Sources:** No source has been read for this method yet.
**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

**More detail:** The [kernel](https://en.wikipedia.org/wiki/Kernel_(linear_algebra)) of a matrix `A` is the set of vectors `v` with `A v = 0`. This function finds whole-number vectors of the kernel and gives a standard basis of them. It returns the number of basis vectors, which is the kernel dimension. For the single row (2, 3) the kernel holds one vector `k`, and `2*k0 + 3*k1 = 0`. The function builds the Hermite form of the transposed matrix next to an identity matrix. The size limit is rows + cols at most 8.

**How it fits:** [solve_integer](#solve_integer) uses the same idea to find one solution. Add any whole-number multiple of a kernel vector to a solution, and you get another solution. [hermite_normal_form](#hermite_normal_form) is the step underneath.

- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `kernel`: At least cols * cols entries. 
- **Result:** rank: whole number, kernel dimension; kernel: list of whole numbers, first rank * cols entries form a row basis, remaining entries zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short kernel; meet rows + cols <= 8 and provide cols squared entries. no_value: integer overflow; use smaller entries.
- **Method:** It uses Hermite form of the transposed matrix with an identity matrix.

### solve_integer
**Sources:** No source has been read for this method yet.
**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

**More detail:** This function solves the matrix equation `A x = b` with whole numbers only. It returns one solution, and it sets the free unknowns to 0. The equation `2x + 3y = 1` has solutions, and the function returns one. The equation `2x = 1` has no whole-number solution, so the function returns `no_value`. It works with the Hermite form of the transposed matrix and checked whole-number steps. The size limit is rows + cols at most 8.

**How it fits:** Use [integer_kernel](#integer_kernel) to get all the other solutions: add any combination of its vectors. [hermite_normal_form](#hermite_normal_form) is the step underneath.

- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `b`: One entry per row; abs(entry) <= 2^20. `x`: At least cols entries. 
- **Result:** One integer solution, one entry per column; extra entries are zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries, wrong b length or short x; correct the listed limits. no_value: integer overflow or no integer solution; reduce entries or change the equation.
- **Method:** It uses Hermite form and checked substitution.

### series_reciprocal
**Sources:** No source has been read for this method yet.
**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

**More detail:** Given a [power series](https://en.wikipedia.org/wiki/Power_series) `f`, this function finds the series `g` with `f * g = 1`. It uses a [recurrence](https://en.wikipedia.org/wiki/Recurrence_relation): `g0 = 1/f0`, then each next factor from the earlier ones. The first factor `f0` must not be 0. For `1 - x` the result is 1, 1, 1, which is the geometric series `1 + x + x^2 + ...`. You can ask for 1 to 32 factors. If a factor is not finite, you get `no_value`, and the output may be partly written.

**How it fits:** Use it to prepare a series for [pade](#pade). [series_exp](#series_exp) and [series_log](#series_log) are the siblings. [series_reciprocal_batch](#series_reciprocal_batch) does many series in one call.

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be nonzero. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence for a product equal to one.

### series_exp
**Sources:** No source has been read for this method yet.
**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

**More detail:** Given a [power series](https://en.wikipedia.org/wiki/Power_series) `f`, this function finds the series of `exp(f)`. It uses a [recurrence](https://en.wikipedia.org/wiki/Recurrence_relation) that comes from the derivative of `exp(f)`. The first factor is `exp(f0)`. For `f = x` the result is 1, 1, 1/2, which are the first factors of `e^x`. You can ask for 1 to 32 factors. If a factor is not finite, you get `no_value`, and the output may be partly written.

**How it fits:** Use it to prepare a series for [pade](#pade). [series_log](#series_log) undoes it, and [series_reciprocal](#series_reciprocal) is the sibling for 1/f.

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence from the derivative of exp(f).

### series_log
**Sources:** No source has been read for this method yet.
**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

**More detail:** Given a [power series](https://en.wikipedia.org/wiki/Power_series) `f`, this function finds the series of the natural logarithm `ln(f)`. It uses a [recurrence](https://en.wikipedia.org/wiki/Recurrence_relation) that comes from the derivative of `ln(f)`. The first factor `f0` must be positive, and the first result is `ln(f0)`. For `f = 1 + x` the result is 0, 1, -1/2, the first factors of `ln(1 + x)`. You can ask for 1 to 32 factors. If a factor is not finite, you get `no_value`, and the output may be partly written.

**How it fits:** Use it to prepare a series for [pade](#pade). [series_exp](#series_exp) undoes it, and [series_reciprocal](#series_reciprocal) is the sibling for 1/f.

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be positive. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence from f times the derivative of log(f).

### quadratic_cf
**Sources:** No source has been read for this method yet.
**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

**More detail:** A <abbr title="a number of the form (p + square root of d) / q with whole numbers p, q, d and d not a perfect square">quadratic irrational</abbr> has a [continued fraction](https://en.wikipedia.org/wiki/Quadratic_irrational_number#Continued_fraction_expansion) that always repeats. The function returns the length of the part before the repeat and the length of the repeat. It writes the terms of both parts, starting with the whole part. For the square root of 2 the prefix is 1 term, the repeat is 1 term, and the terms are 1, 2. The function uses exact 128-bit steps and [Floyd's cycle detection](https://en.wikipedia.org/wiki/Cycle_detection) to find where the repeat starts. The inputs are limited: `d` is not a square and at most 2^40, `p` and `q` are at most 2^20 in size, and `q` divides `d - p*p`.

**How it fits:** [sqrt_cf](#sqrt_cf) is the special case with p = 0 and q = 1, and it covers all of `u64`. [pell](#pell) uses the same kind of expansion.

- **Inputs:** `p`: abs(p) <= 2^20. `q`: Nonzero; abs(q) <= 2^20; divides d - p*p. `d`: Nonsquare; at most 2^40. `terms`: May be empty or short. 
- **Result:** n: whole number, prefix length; period: whole number, repeating length; terms: list of whole numbers, prefix then period, including the integer part, truncated to capacity. Unused entries remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square or large d, invalid p or q, or q does not divide d - p*p; correct those values.
- **Method:** It uses exact complete quotients and cycle detection.
- **In Ada:** `Ricemath_Expmath.Quadratic.Quadratic_Cf` gives the two lengths in a `Lengths_Result`. See [the Ada page](../ada.md#quadratic_cf).

### pell_negative
**Sources:** No source has been read for this method yet.
**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

**More detail:** This function solves `x*x - n*y*y = -1`, the "negative" form of the [Pell equation](https://en.wikipedia.org/wiki/Pell%27s_equation). A solution exists only when the repeat of the square root of n has an odd length. Otherwise the function returns `no_value`. For n = 2 the answer is (1, 1), because 1 - 2 = -1. The function takes the convergent just before the end of the odd repeat.

**How it fits:** [pell](#pell) solves the equation with +1 on the right. [pell_nth](#pell_nth) gives later solutions of the +1 equation. [sqrt_cf](#sqrt_cf) shows the repeat.

- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: n is square; choose nonsquare n. no_value: the period is even or a coordinate overflows; choose another n or a wider external method.
- **Method:** It uses the odd square-root period and its convergents.
- **In Ada:** `Ricemath_Expmath.Quadratic.Pell_Negative` gives a `Pair_Result` with the pair `X`, `Y`. See [the Ada page](../ada.md#pell_negative).

### pell_nth
**Sources:** No source has been read for this method yet.
**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

**More detail:** If `(x1, y1)` is the smallest solution of the [Pell equation](https://en.wikipedia.org/wiki/Pell%27s_equation), then `(x1 + y1 * sqrt(n))^k` gives the k-th solution. For n = 2 the smallest solution is (3, 2). For k = 2 you get `(3 + 2 sqrt 2)^2 = 17 + 12 sqrt 2`, so the answer is (17, 12). The function multiplies with checked 128-bit numbers by [repeated squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring). It stops with `no_value` when a number is larger than `u64`.

**How it fits:** [pell](#pell) gives the smallest solution, which is the case k = 1. [pell_negative](#pell_negative) and [pell_general](#pell_general) solve other right-hand sides.

- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `k`: 1 through 2^32 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or k is zero; choose nonsquare n and positive k. no_value: a coordinate overflows; reduce k or choose another n.
- **Method:** It raises the fundamental Pell unit to power k by repeated squaring.
- **In Ada:** `Ricemath_Expmath.Quadratic.Pell_Nth` gives a `Pair_Result`. See [the Ada page](../ada.md#pell_nth).

### pell_general
**Sources:** No source has been read for this method yet.
**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

**More detail:** This function solves `x*x - n*y*y = c` for a small right-hand side `c`, with `0 < c*c < n`. It lists the <abbr title="a pair x, y with no common factor above 1">primitive</abbr> solutions up to the size of the smallest solution of the plain [Pell equation](https://en.wikipedia.org/wiki/Pell%27s_equation). For n = 13 and c = -3 the pairs are (7, 2) and (137, 38). You can check the first one: 49 - 13*4 = -3. The function returns the full count, even when `out` is too short to hold them all.

**How it fits:** [pell_general_next](#pell_general_next) moves a solution on to the next one of its class. [pell_negative](#pell_negative) is the case c = -1. [pell](#pell) is the case c = 1.

- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `c`: 0 < c*c < n. `out`: Storage for solution pairs. It may be empty or short.
- **Result:** count: whole number, full count of primitive pairs; out: list of coordinate pairs, up to the output capacity; each pair has whole-number x and y coordinates. Unused pairs remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square n or c fails 0 < c*c < n; correct n or c. no_value: the fundamental solution or an intermediate value overflows; choose smaller inputs.
- **Method:** It checks convergents below the fundamental positive Pell solution.
- **In Ada:** `Ricemath_Expmath.Quadratic.Pell_General` writes the pairs to `Output` and gives the full count in a `Count_Result`. See [the Ada page](../ada.md#pell_general).

### pell_general_next
**Sources:** No source has been read for this method yet.
**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

**More detail:** Solutions of the [Pell equation](https://en.wikipedia.org/wiki/Pell%27s_equation) come in classes. This function takes one positive solution `(x, y)` and multiplies `x + y*sqrt(n)` by the smallest solution of the plain equation. The new pair has the same value of `x*x - n*y*y` and a larger y. For n = 2 the pair (1, 1) goes to (7, 5). Both have the value -1. The function does not check the value of the input pair.

**How it fits:** [pell_general](#pell_general) gives the first pairs of each class. [pell_nth](#pell_nth) does the same step for the plain equation.

- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `x`: 0 through 2^64 - 1; residual and primitivity are not checked. `y`: 1 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or y is zero; use nonsquare n and positive y. no_value: the fundamental solution or successor overflows; choose smaller inputs.
- **Method:** It multiplies the pair by the fundamental positive Pell unit.
- **In Ada:** `Ricemath_Expmath.Quadratic.Pell_General_Next` gives a `Pair_Result`. See [the Ada page](../ada.md#pell_general_next).

### farey_neighbors
**Sources:** No source has been read for this method yet.
**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

**More detail:** The [Farey sequence](https://en.wikipedia.org/wiki/Farey_sequence) of order n lists all reduced fractions between 0 and 1 with a denominator of at most n, in order (this library also allows fractions outside that range). Two fractions that stand next to each other, `a/b` and `c/d`, always have `b*c - a*d = 1`. The function finds the left and the right neighbor of a reduced fraction `p/q`. For 2/5 with n = 10 the neighbors are 3/8 on the left and 3/7 on the right. It uses a modular inverse. The fraction must be reduced, and `n` must be at least `q`.

**How it fits:** [simplest_between](#simplest_between) finds the simplest fraction in a range. [best_rational](#best_rational) finds the closest fraction to a float.

- **Inputs:** `p`: abs(p) <= 2^31; coprime to q. `q`: 1 through 2^31. `n`: q through 2^31.
- **Result:** p1: whole number and q1: whole number, left numerator and denominator; p2: whole number and q2: whole number, right numerator and denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail or p and q are not coprime; reduce the fraction and correct the bounds.
- **Method:** It uses a modular inverse and determinant-one neighboring fractions.

### simplest_between
**Sources:** No source has been read for this method yet.
**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

**More detail:** Many fractions lie between two fractions. The simplest one has the smallest denominator. The function returns it, and the two end points are not allowed. For the range between 1/3 and 1/2 the answer is 2/5. If a whole number lies inside the range, the function returns the whole number nearest to 0. Both end points must be reduced, and the first must be smaller than the second.

**How it fits:** [rational_within](#rational_within) does the same for a range around a float. [farey_neighbors](#farey_neighbors) gives the fractions next to a given fraction.

- **Inputs:** `p1`: abs(p1) <= 2^31; coprime to q1. `q1`: 1 through 2^31. `p2`: abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. `q2`: 1 through 2^31.
- **Result:** p and q: whole numbers, numerator and positive denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail, fractions are not reduced or endpoints are not ordered; reduce and order them.
- **Method:** It uses exact continued-fraction interval steps.

## Batch functions

The batch functions are in the Rust library only. They use scalar kernels and caller-owned output slices.

### batch_kernel
**Sources:** No source has been read for this method yet.
**In plain words:** Reports the active implementation. Returns `"scalar"` when the optional `simd` feature is off; with the feature on, returns `"avx2"` on a supported x86-64 processor, `"neon"` on a supported ARM64 processor, and `"scalar"` on any other processor. It takes no input and cannot fail.

**More detail:** The batch functions can run on plain code or, with the optional `simd` feature, on <abbr title="single instruction, multiple data: one processor step on several numbers at once">SIMD</abbr> code. This function tells you which one is active. Without the `simd` feature it always returns `"scalar"`. With the feature it returns `"avx2"` on supported x86-64 processors, `"neon"` on ARM64, and `"scalar"` when the processor has neither. The results of the batch functions keep the same bits in every case.

**How it fits:** It reports on [pade_eval_batch](#pade_eval_batch) and [series_reciprocal_batch](#series_reciprocal_batch). It never changes a result.

### pade_eval_batch
**Sources:** No source has been read for this method yet.
**In plain words:** Evaluates a rational polynomial at many points in one call. Pass shared numerator and denominator coefficients, input points, and one result slot per point. Each slot has the same value bits or error as `pade_eval`. A wrong output length returns `BatchError` before writes.

**More detail:** A batch call does one job for many inputs. Here the job is [pade_eval](#pade_eval). The numerator and denominator are shared. You give a list of points `x` and a list of result slots, and each slot gets the value or the error of its own point. A wrong length of the result list is the only error of the whole call, and it is found before anything is written. An empty batch does not check the shared coefficients.

**How it fits:** Build the shared coefficients with [pade](#pade). Use [pade_eval](#pade_eval) for one point.

### series_reciprocal_batch
**Sources:** No source has been read for this method yet.
**In plain words:** Computes the reciprocal of each input power series in one call. Pass input series, mutable output series, and one result slot per series. Each lane follows `pade::series_reciprocal`, including partial writes on overflow. Wrong outer lengths return `BatchError` before writes. Output series contain 1 to 32 coefficients.

**More detail:** This function does the job of [series_reciprocal](#series_reciprocal) for many series in one call. You give the input series, one output series for each, and one result slot for each. Each series follows the single-series rules, including a partly written output on overflow. A wrong outer length is the only error of the whole call, and it is found before anything is written. Each output holds 1 to 32 factors.

**How it fits:** Use [series_reciprocal](#series_reciprocal) for one series. The input series can come from [series_exp](#series_exp) or [series_log](#series_log), and the output goes to [pade](#pade).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
