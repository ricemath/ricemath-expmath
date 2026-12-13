# ricemath-expmath

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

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

- No unsafe code. No allocation: you supply the output and work slices.
- `no_std`: set `default-features = false` to remove the `std` feature.
- Float functions accept `f32` and `f64`. Transcendental operations use `libm`.

## Install

Run this command:

```sh
cargo add ricemath-expmath
```

Or add this line to the `[dependencies]` table of your `Cargo.toml`:

```toml
ricemath-expmath = "0.1"
```

For `no_std`, use `ricemath-expmath = { version = "0.1", default-features = false }`.

- Supported Rust: version 1.85 or newer (edition 2024).
- Supported platforms: every platform that Rust supports, with or without an operating system.
- The only dependency is `libm`.

Import the functions that you need from the crate root:

```rust,ignore
use ricemath_expmath::{cf_terms, convergents, Error};
```

## Quick start

This program expands the stored `f64` value of π into continued-fraction terms. Then it computes the convergents. The last pair is the fraction 355/113.

```rust
use ricemath_expmath::{cf_terms, convergents};

fn main() -> Result<(), ricemath_expmath::Error> {
    let x = core::f64::consts::PI;
    let mut terms = [0_i64; 4];
    let (count, complete) = cf_terms(x, &mut terms)?;
    let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
    convergents(&terms, &mut p, &mut q)?;
    println!("terms: {count} {complete} {terms:?}");
    println!("numerators: {p:?}");
    println!("denominators: {q:?}");
    Ok(())
}
```

Printed result:

```text
terms: 4 false [3, 7, 15, 1]
numerators: [3, 22, 333, 355]
denominators: [1, 7, 106, 113]
```

This program shows an error. The number 4 is a perfect square, so `pell` gives an error:

```rust
use ricemath_expmath::pell;

fn main() -> Result<(), ricemath_expmath::Error> {
    match pell(4) {
        Ok(solution) => println!("solution: {solution:?}"),
        Err(error) => println!("error: {error}"),
    }
    Ok(())
}
```

Printed result:

```text
error: invalid input n: must not be a perfect square
```

## Functions

The table is the index. Each name links to its section. All mathematical inputs and results have no unit, unless the table says that they are counts. You supply the output slices.

| Function | What it does |
|---|---|
| [`cf_terms`](#cf_terms) | Writes a number as a continued fraction, a list of whole numbers. |
| [`convergents`](#convergents) | Turns a list of continued-fraction terms into the simple fractions that they give. |
| [`cf_value`](#cf_value) | Gives the number that a list of continued-fraction terms stands for. |
| [`best_rational`](#best_rational) | Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. |
| [`rational_within`](#rational_within) | Finds the fraction with the smallest bottom number that is still close enough to a number. |
| [`sqrt_cf`](#sqrt_cf) | Gives the continued fraction of the square root of a whole number. |
| [`pell`](#pell) | Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. |
| [`pade`](#pade) | Turns the first terms of a power series into a fraction of two short polynomials. |
| [`pade_eval`](#pade_eval) | Gives the value of a fraction of two polynomials at one point. |
| [`pslq`](#pslq) | Looks for whole numbers that combine a list of numbers into zero. |
| [`lll_reduce`](#lll_reduce) | Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. |
| [`constant`](#constant) | Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. |
| [`constant_dd`](#constant_dd) | Gives a well-known constant with about twice the digits of an `f64`. |
| [`find_poly`](#find_poly) | Looks for a polynomial with whole-number factors that has your number as a root. |
| [`identify_linear`](#identify_linear) | Looks for a simple rule that ties your number to known numbers, such as pi. |

Longer guides:

- [Expand continued fractions and compute convergents](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/continued-fractions-and-convergents.md)
- [Find rational approximations](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/best-rational-approximations.md)
- [Compute square-root periods and solve the Pell equation](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/square-root-periods-and-pell-equation.md)
- [Build and evaluate Padé approximants](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/pade-approximants-from-series.md)
- [Find integer relations with PSLQ](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/pslq-integer-relations.md)
- [Reduce small lattice bases with LLL](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/lll-lattice-basis-reduction.md)
- [Retrieve mathematical constants and double-double pairs](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/mathematical-constants-double-double.md)
- [Recognize polynomial and linear relations](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/recognize-constants-with-pslq.md)

The [guide index](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/index.md) helps you choose a function. The [function specifications](https://github.com/ricemath/ricemath-expmath/blob/main/spec/) record the methods and the limits.

### `cf_terms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:**

```rust,ignore
pub fn cf_terms<T: Float>(x: T, terms: &mut [i64]) -> Result<(usize, bool), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `f32` or `f64` | none | The number to expand. | Finite. It is 0, or `2^-62 ≤ |x| < 2^62`. |
| `terms` | `&mut [i64]` | none | Output slice for the terms. | At least 1 entry. |

- **Result:** A pair `(count, complete)`. `count` (`usize`, a count) is the number of terms written. `complete` (`bool`) is `true` when the slice holds the whole expansion. `false` means that the slice was too short, and it holds a prefix.
- **Errors:** `InvalidInput` when `x` is not finite, or `terms` is empty. `NoValue` when `x` is not 0 and is outside the exact range, or a term does not fit in `i64`. Correct the input, or use a longer slice for a prefix.
- **Example:**

```rust
use ricemath_expmath::cf_terms;

fn main() -> Result<(), ricemath_expmath::Error> {
    let mut terms = [0_i64; 8];
    let (count, complete) = cf_terms(-2.75_f64, &mut terms)?;
    println!("{count} {complete} {:?}", &terms[..count]);
    Ok(())
}
```

Printed result:

```text
2 true [-3, 4]
```

- **Method:** The Euclid division steps on the exact binary fraction of `x`, with 128-bit integers.

### `convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:**

```rust,ignore
pub fn convergents(terms: &[i64], p: &mut [i64], q: &mut [i64]) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `&[i64]` | none | The continued-fraction terms. | At least 1 entry. Terms after the first are 1 or more. |
| `p` | `&mut [i64]` | none | Output numerators. | Same length as `terms`. |
| `q` | `&mut [i64]` | none | Output denominators. | Same length as `terms`. |

- **Result:** `()`. On success `p[k]/q[k]` is the convergent for the first `k + 1` terms.
- **Errors:** `InvalidInput` when `terms` is empty, a later term is below 1, or `p` or `q` has the wrong length. `NoValue` when a number does not fit in `i64`. Give valid terms and slices of the right length.
- **Example:**

```rust
use ricemath_expmath::convergents;

fn main() -> Result<(), ricemath_expmath::Error> {
    let terms = [3_i64, 7, 15, 1];
    let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
    convergents(&terms, &mut p, &mut q)?;
    println!("p = {p:?}");
    println!("q = {q:?}");
    Ok(())
}
```

Printed result:

```text
p = [3, 22, 333, 355]
q = [1, 7, 106, 113]
```

- **Method:** The recurrence: each new numerator (and denominator) is the term times the last one, plus the one before.

### `cf_value`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:**

```rust,ignore
pub fn cf_value<T: Float>(terms: &[i64]) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `&[i64]` | none | The continued-fraction terms. | At least 1 entry. Terms after the first are 1 or more. |

- **Result:** The value, of type `T` (`f32` or `f64`, chosen by you, no unit).
- **Errors:** `InvalidInput` when `terms` is empty or a later term is below 1. `NoValue` when the value is not finite. Give valid terms.
- **Example:**

```rust
use ricemath_expmath::cf_value;

fn main() -> Result<(), ricemath_expmath::Error> {
    let value = cf_value::<f64>(&[3, 7, 15, 1])?;
    println!("{value}");
    Ok(())
}
```

Printed result:

```text
3.1415929203539825
```

- **Method:** Backward evaluation: one division for each term, from the last term to the first.

### `best_rational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:**

```rust,ignore
pub fn best_rational<T: Float>(x: T, max_den: u32) -> Result<(i64, u32), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `f32` or `f64` | none | The number to approximate. | Finite. It is 0, or `2^-30 ≤ |x| < 2^30`. |
| `max_den` | `u32` | count | The largest denominator allowed. | `1 ≤ max_den ≤ 2^31`. |

- **Result:** A pair `(numerator, denominator)` of type `(i64, u32)`. It is the nearest fraction. A tie goes to the smaller denominator, then to the smaller numerator.
- **Errors:** `InvalidInput` when `x` is not finite, or `max_den` is outside its range. `NoValue` when `x` is outside the exact range. Correct the value that the error names.
- **Example:**

```rust
use ricemath_expmath::best_rational;

fn main() -> Result<(), ricemath_expmath::Error> {
    let (p, q) = best_rational(core::f64::consts::PI, 1000)?;
    println!("{p}/{q}");
    Ok(())
}
```

Printed result:

```text
355/113
```

- **Method:** The convergents and the semiconvergents (half-way fractions) of the continued fraction of `x`.

### `rational_within`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:**

```rust,ignore
pub fn rational_within<T: Float>(x: T, tol: T) -> Result<(i64, u32), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `f32` or `f64` | none | The number to approximate. | Finite. It is 0, or `2^-30 ≤ |x| < 2^30`. |
| `tol` | same as `x` | none | The largest absolute error that you accept. | Finite, `2^-30 ≤ tol ≤ 2^30`. |

- **Result:** A pair `(numerator, denominator)` of type `(i64, u32)`. It has the smallest denominator in the closed interval from `x - tol` to `x + tol`.
- **Errors:** `InvalidInput` when `x` or `tol` is not finite, or `tol` is outside its range. `NoValue` when `x` is outside the exact range. Correct the value that the error names.
- **Example:**

```rust
use ricemath_expmath::rational_within;

fn main() -> Result<(), ricemath_expmath::Error> {
    let (p, q) = rational_within(core::f64::consts::PI, 0.001_f64)?;
    println!("{p}/{q}");
    Ok(())
}
```

Printed result:

```text
201/64
```

- **Method:** The simplest fraction in an interval, found with the continued-fraction steps.

### `sqrt_cf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:**

```rust,ignore
pub fn sqrt_cf(n: u64, terms: &mut [u64]) -> (u64, usize)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64` | none | The whole number. | Any `u64`. |
| `terms` | `&mut [u64]` | none | Output slice for the repeating terms. | May be empty or short. |

- **Result:** A pair `(integer_part, period)`. `integer_part` (`u64`) is the first term, the whole part of the square root. `period` (`usize`, a count) is the length of the repeating part. A perfect square gives period 0 and leaves `terms` as it was. The function writes at most one full period.
- **Errors:** None. This function returns directly. A short `terms` slice only means that some terms are not written.
- **Example:**

```rust
use ricemath_expmath::sqrt_cf;

fn main() -> Result<(), ricemath_expmath::Error> {
    let mut terms = [0_u64; 8];
    let (first, period) = sqrt_cf(23, &mut terms);
    println!("first term {first}, period {period}, terms {:?}", &terms[..period]);
    Ok(())
}
```

Printed result:

```text
first term 4, period 4, terms [1, 3, 1, 8]
```

- **Method:** The exact integer steps of the continued fraction of a square root.

### `pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:**

```rust,ignore
pub fn pell(n: u64) -> Result<(u64, u64), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64` | none | The number in `x² − n y² = 1`. | Not a perfect square (so not 0 or 1). |

- **Result:** A pair `(x, y)` of type `(u64, u64)`. It is the fundamental solution: the smallest solution with `y > 0`.
- **Errors:** `InvalidInput` when `n` is a perfect square, including 0. `NoValue` when `x` or `y` does not fit in `u64`. Choose another `n`.
- **Example:**

```rust
use ricemath_expmath::pell;

fn main() -> Result<(), ricemath_expmath::Error> {
    let (x, y) = pell(61)?;
    println!("x = {x}, y = {y}");
    Ok(())
}
```

Printed result:

```text
x = 1766319049, y = 226153980
```

- **Method:** The continued fraction of the square root of `n`: check the convergents until one solves the equation.

### `pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:**

```rust,ignore
pub fn pade<T: Float>(c: &[T], num: &mut [T], den: &mut [T], work: &mut [T]) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `&[T]`, `T` is `f32` or `f64` | none | Series coefficients, lowest power first. | At least `L + M + 1` finite entries (`L = num.len() - 1`, `M = den.len() - 1`). |
| `num` | `&mut [T]` | none | Output numerator coefficients. | Not empty. |
| `den` | `&mut [T]` | none | Output denominator coefficients. | Not empty. |
| `work` | `&mut [T]` | none | Scratch space. | At least `M * (M + 1)` entries. |

- **Result:** `()`. On success `num` and `den` hold the coefficients from the lowest power up. The first entry of `den` is 1.
- **Errors:** `InvalidInput` when `num` or `den` is empty, `c` is too short or not finite, or `work` is too short. `NoValue` when the equations have no single answer or an answer is not finite. Give more coefficients or a larger `work`, or use smaller degrees.
- **Example:**

```rust
use ricemath_expmath::pade;

fn main() -> Result<(), ricemath_expmath::Error> {
    let c = [1.0_f64, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0];
    let (mut num, mut den, mut work) = ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 6]);
    pade(&c, &mut num, &mut den, &mut work)?;
    println!("num = {num:?}");
    println!("den = {den:?}");
    Ok(())
}
```

Printed result:

```text
num = [1.0, 0.5, 0.08333333333333337]
den = [1.0, -0.49999999999999994, 0.08333333333333331]
```

- **Method:** Gaussian elimination on the linear system of the Padé conditions.

### `pade_eval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:**

```rust,ignore
pub fn pade_eval<T: Float>(num: &[T], den: &[T], x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `num` | `&[T]`, `T` is `f32` or `f64` | none | Numerator coefficients, lowest power first. | Not empty, finite. |
| `den` | `&[T]` | none | Denominator coefficients, lowest power first. | Not empty, finite. |
| `x` | `T` | none | The point. | Finite. |

- **Result:** The value of the numerator divided by the denominator at `x`, of type `T`.
- **Errors:** `InvalidInput` when an input is empty or not finite. `NoValue` when the denominator is zero at `x`, or the result is not finite. Choose another `x` or other coefficients.
- **Example:**

```rust
use ricemath_expmath::pade_eval;

fn main() -> Result<(), ricemath_expmath::Error> {
    let num = [1.0_f64, 0.5, 1.0 / 12.0];
    let den = [1.0_f64, -0.5, 1.0 / 12.0];
    let value = pade_eval(&num, &den, 1.0)?;
    println!("{value}");
    Ok(())
}
```

Printed result:

```text
2.714285714285715
```

- **Method:** Horner's rule for both polynomials, then one division.

### `pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:**

```rust,ignore
pub fn pslq<T: Float>(x: &[T], max_coeff: i64, max_iter: u32, rel: &mut [i64]) -> Result<u32, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]`, `T` is `f32` or `f64` | none | The numbers to relate. | 2 to 8 finite entries. |
| `max_coeff` | `i64` | none | The largest coefficient that you accept. | 1 or more. |
| `max_iter` | `u32` | count | The most steps of the search. | Any value. |
| `rel` | `&mut [i64]` | none | Output coefficients. | Same length as `x`. |

- **Result:** The number of steps taken (`u32`, a count). `rel` holds the coefficients. They have no common factor, and the first nonzero one is positive. A relation is a candidate, not a proof.
- **Errors:** `InvalidInput` when `x` has fewer than 2 or more than 8 entries, a value is not finite, `rel` has the wrong length, or `max_coeff` is below 1. `NoValue` when no relation is found within `max_coeff`, the norm bound or `max_iter`, or the numerical state is unusable. Raise a limit, or give more exact inputs.
- **Example:**

```rust
use ricemath_expmath::pslq;

fn main() -> Result<(), ricemath_expmath::Error> {
    let x = [2.0_f64.ln(), 3.0_f64.ln(), 6.0_f64.ln()];
    let mut rel = [0_i64; 3];
    let steps = pslq(&x, 100, 1000, &mut rel)?;
    println!("relation {rel:?} after {steps} steps");
    Ok(())
}
```

Printed result:

```text
relation [1, 1, -1] after 1 steps
```

- **Method:** The PSLQ algorithm of Ferguson, Bailey and Arno.

### `lll_reduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:**

```rust,ignore
pub fn lll_reduce(basis: &mut [i64], dim: usize) -> Result<u32, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `basis` | `&mut [i64]` | none | The vectors, one after the other (row-major). | 1 to 8 vectors, independent. Each entry has size at most `2^20`. |
| `dim` | `usize` | count | The length of each vector. | 1 to 8. |

- **Result:** The number of swaps made (`u32`, a count). `basis` holds the reduced vectors.
- **Errors:** `InvalidInput` when `dim` is outside 1 to 8, the length of `basis` does not fit, or an entry is too large. `NoValue` when the vectors depend on each other (this includes a zero vector) or a checked operation fails. Give independent vectors of limited size.
- **Example:**

```rust
use ricemath_expmath::lll_reduce;

fn main() -> Result<(), ricemath_expmath::Error> {
    let mut basis = [1_i64, 1, 1, -1, 0, 2, 3, 5, 6];
    let swaps = lll_reduce(&mut basis, 3)?;
    println!("{swaps} swaps, basis {basis:?}");
    Ok(())
}
```

Printed result:

```text
2 swaps, basis [0, 1, 0, 1, 0, 1, -2, 0, 1]
```

- **Method:** The LLL method with δ = 3/4 and Gram–Schmidt in `f64`.

### `constant`

- **In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.
- **Call:**

```rust,ignore
pub fn constant<T: Float>(c: Constant) -> T
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Constant` | none | The constant to get. | A variant of `Constant`. |

- **Result:** The constant as `T` (`f32` or `f64`, chosen by you, no unit). `Constant` is a `#[non_exhaustive]` enum with 12 variants: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`. Each is the nearest value in the type.
- **Errors:** None. This function returns directly.
- **Example:**

```rust
use ricemath_expmath::{Constant, constant};

fn main() -> Result<(), ricemath_expmath::Error> {
    let a: f64 = constant(Constant::Pi);
    let b = constant::<f32>(Constant::Pi);
    println!("{a} {b}");
    Ok(())
}
```

Printed result:

```text
3.141592653589793 3.1415927
```

- **Method:** A table of values set once, rounded to the type that you choose.

### `constant_dd`

- **In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.
- **Call:**

```rust,ignore
pub fn constant_dd(c: Constant) -> (f64, f64)
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Constant` | none | The constant to get. | A variant of `Constant` (see `constant`). |

- **Result:** A pair `(hi, lo)` of `f64`, no unit. `hi` is the nearest `f64`. `lo` is the rounded rest. Add them for the value.
- **Errors:** None. This function returns directly.
- **Example:**

```rust
use ricemath_expmath::{Constant, constant_dd};

fn main() -> Result<(), ricemath_expmath::Error> {
    let (hi, lo) = constant_dd(Constant::Pi);
    println!("hi = {hi:e}, lo = {lo:e}");
    Ok(())
}
```

Printed result:

```text
hi = 3.141592653589793e0, lo = 1.2246467991473532e-16
```

- **Method:** A table of values set once. `hi` is the nearest `f64` and `lo` is the rounded residual.

### `find_poly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:**

```rust,ignore
pub fn find_poly<T: Float>(x: T, max_coeff: i64, max_iter: u32, coeffs: &mut [i64]) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `f32` or `f64` | none | The number. | Finite. |
| `max_coeff` | `i64` | none | The largest coefficient that you accept. | 1 or more. |
| `max_iter` | `u32` | count | The most steps of the search. | Any value. |
| `coeffs` | `&mut [i64]` | none | Output coefficients, lowest power first. | 2 to 8 entries. The length is the degree plus 1. |

- **Result:** `()`. On success `coeffs` holds the coefficients. The last nonzero one is positive. The result is a candidate, not a proof, and it is not always a minimal polynomial.
- **Errors:** `InvalidInput` when `x` is not finite, `coeffs` has fewer than 2 or more than 8 entries, `max_coeff` is below 1, or a power of `x` is not finite. `NoValue` when no relation is found within the limits. Raise a limit, or use `f64`.
- **Example:**

```rust
use ricemath_expmath::find_poly;

fn main() -> Result<(), ricemath_expmath::Error> {
    let mut coeffs = [0_i64; 3];
    find_poly(2.0_f64.sqrt(), 100, 1000, &mut coeffs)?;
    println!("{coeffs:?}");
    Ok(())
}
```

Printed result:

```text
[-2, 0, 1]
```

- **Method:** PSLQ on the powers of `x`.

### `identify_linear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:**

```rust,ignore
pub fn identify_linear<T: Float>(x: T, basis: &[T], max_coeff: i64, max_iter: u32, coeffs: &mut [i64]) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `f32` or `f64` | none | The number to identify. | Finite. |
| `basis` | `&[T]` | none | The known numbers. Put `1.0` in the list to allow a constant term. | 1 to 7 finite entries. |
| `max_coeff` | `i64` | none | The largest coefficient that you accept. | 1 or more. |
| `max_iter` | `u32` | count | The most steps of the search. | Any value. |
| `coeffs` | `&mut [i64]` | none | Output coefficients. | `basis.len() + 1` entries. |

- **Result:** `()`. On success `coeffs` is `c₀, c₁, …` with `c₀ x + c₁ basis₁ + … = 0` and `c₀ > 0`. The result is a candidate, not a proof.
- **Errors:** `InvalidInput` when `x` or a basis value is not finite, `basis` has fewer than 1 or more than 7 entries, `coeffs` has the wrong length, or `max_coeff` is below 1. `NoValue` when no relation is found within the limits, or the relation does not use `x`. Raise a limit, or use `f64`.
- **Example:**

```rust
use ricemath_expmath::identify_linear;

fn main() -> Result<(), ricemath_expmath::Error> {
    let pi = core::f64::consts::PI;
    let mut coeffs = [0_i64; 3];
    identify_linear(0.5 + 2.0 * pi, &[1.0, pi], 100, 1000, &mut coeffs)?;
    println!("{coeffs:?}");
    Ok(())
}
```

Printed result:

```text
[2, -1, -4]
```

- **Method:** PSLQ on the vector made of `x` and the basis values.

## Errors

Functions that can fail return `Result<_, Error>`. `Error` is a `#[non_exhaustive]` enum with two variants. It implements `Display` and `core::error::Error`.

- `InvalidInput { name, reason }`: an input is wrong. `name` is the first wrong argument, in the check order of the function.
- `NoValue { reason }`: the inputs are valid, but the method has no result for them.

| Functions | `InvalidInput` | `NoValue` |
|---|---|---|
| `cf_terms`, `convergents`, `cf_value` | Nonfinite `x`, empty or mismatched slices, later terms below 1 | `cf_terms` outside its exact range; integer overflow; nonfinite evaluation |
| `best_rational`, `rational_within` | Nonfinite floats, denominator bound or tolerance outside its range | `x` outside the exact range |
| `pell` | Perfect-square `n`, including zero | Solution or intermediate integer overflow |
| `pade`, `pade_eval` | Empty or nonfinite required coefficients, short workspace, nonfinite point | Singular system, zero denominator at the point, nonfinite output |
| `pslq`, `find_poly`, `identify_linear` | Wrong vector or output length, nonfinite input or power, `max_coeff < 1` | No relation within the bounds, overflow, unusable numerical state; for `identify_linear`, a relation that excludes `x` |
| `lll_reduce` | Wrong dimension, basis length or entry size | Dependent basis, or checked arithmetic failure |

`sqrt_cf`, `constant` and `constant_dd` return directly and have no error cases.

## Number types

Float functions use the sealed `Float` trait. It is implemented for `f32` and `f64` only. You choose the type with a typed input or a type parameter, for example `constant::<f32>`. `constant_dd` always returns two `f64` values.

Input ranges:

- `cf_terms`: `x` is zero or `2^-62 ≤ |x| < 2^62`.
- Rational approximation: `x` is zero or `2^-30 ≤ |x| < 2^30`; `1 ≤ max_den ≤ 2^31`; `2^-30 ≤ tol ≤ 2^30`.
- PSLQ takes 2 to 8 values. Polynomial degree is 1 to 7. Linear recognition takes 1 to 7 basis values.
- LLL takes 1 to 8 vectors of dimension 1 to 8. Input magnitudes are at most `2^20`.
- Padé degrees `L` and `M` need at least `L + M + 1` series coefficients and `M * (M + 1)` workspace entries.

PSLQ and recognition results are candidates at the input precision. They are not proofs, and they do not guarantee a minimal polynomial. The [specifications](https://github.com/ricemath/ricemath-expmath/blob/main/spec/) give the full input rules.

## Accuracy

The tests compared the results with independent calculations. The [validation report](https://github.com/ricemath/ricemath-expmath/blob/main/docs/validation-report.json) records 1,235 rows for `f64` and 1,103 rows for `f32`. These include 71 error rows and 101 numpy/scipy rows for each type. A row counts one scalar result, not one independent case. Both `constant_dd` sets replay the same `f64` pairs, and integer-only functions replay in both sets.

- Exact Python arithmetic, or mpmath at 60 digits, gave the first reference values.
- A second check used brute force, other formulas or independent calculations.
- numpy and scipy in `f64`, or Python fractions, gave another comparison where it applies.
- Rust tests check identities, round trips and residuals.

The bound of each float row is `k * eps * scale`. The report value `worst` is the error in units of `eps * scale`. The largest values are in `pade`: 1.399e3 for `f64` and 1.585e2 for `f32`. Integer results are exact. A measured float error of zero means agreement on those rows. These checks do not measure speed or arbitrary-precision behavior.

## Sources

The code is written new from the mathematics. No code of another library is copied.

- PSLQ: the algorithm of Ferguson, Bailey and Arno (1999).
- LLL: the algorithm of Lenstra, Lenstra and Lovász (1982).
- Padé approximants: the textbook of Baker and Graves-Morris.
- Continued fractions, the Pell equation and the constants: number theory textbooks and the papers on experimental mathematics by Bailey and Borwein.
- Reference values for the tests came from mpmath, numpy, scipy and the Python standard library. They were called for values only.

The authors did not read the text of these sources for the first release. The [provenance record](https://github.com/ricemath/ricemath-expmath/blob/main/PROVENANCE.md) lists each source with a "Read" column and its licence. The [notice](https://github.com/ricemath/ricemath-expmath/blob/main/NOTICE) gives the licences of the tools.

## Release notes

The newest release is first. The [full changelog](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md) has more.

### 0.1.1 (2026-12-08)

- The crate `ricemath-expmath` 0.1.1 is on crates.io since 2026-12-08.
- The other languages have their own pages. Use the Languages line at the top.

### 0.1.0 (2026-12-08)

- The first release of the crate on crates.io.
- Continued fractions: `cf_terms`, `convergents`, `cf_value`. Rational approximations: `best_rational`, `rational_within`. Quadratic irrationals and Pell: `sqrt_cf`, `pell`.
- Padé approximants: `pade`, `pade_eval`. Integer relations and lattice reduction: `pslq`, `lll_reduce`.
- Mathematical constants: `constant`, `constant_dd`, and the `Constant` enum. Constant recognition: `find_poly`, `identify_linear`.
- All 15 functions are at the crate root, with the sealed `Float` trait and `Error`.
- `no_std`, no allocation and no unsafe code. `libm` is the only dependency.
- Tests check the results against exact integer values and high-precision values, in `f64` and `f32`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
