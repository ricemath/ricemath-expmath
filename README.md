# ricemath-expmath

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

This crate is the Rust version. It is for Rust users who do engineering and scientific calculations.

- `no_std`: set `default-features = false` to remove the `std` feature.
- No allocation: you supply the output and work slices.
- No unsafe code with the default features.
- Float functions accept `f32` and `f64`.
- Transcendental operations use `libm`. This is the only dependency.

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

## Install

**Perl:** install with `cpanm Math::RiceMath::Expmath`. See [docs/perl.md](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md).

Use Rust 1.85 or later (edition 2024). The scalar code builds for each target that Rust supports, with or without `std`.

```sh
cargo add ricemath-expmath
```

Or add this line to the `[dependencies]` table of your Cargo.toml:

```toml
ricemath-expmath = "0.1"
```

For `no_std`, use `ricemath-expmath = { version = "0.1", default-features = false }`.

The optional `simd` feature speeds up `pade_eval_batch` and
`series_reciprocal_batch` on supported processors. It is off by default.
Turn it on in Cargo.toml:

```toml
ricemath-expmath = { version = "0.1", features = ["simd"] }
```

With `std`, the batch functions detect AVX2 on x86-64 at runtime.
On ARM64, they use NEON. Other targets use the scalar kernel.
Without `std`, x86-64 needs AVX2 enabled at compile time to use that kernel.
SIMD uses separate products and sums in scalar order. Results have the same bits
as the scalar function for each element. The feature permits unsafe code only in
the SIMD module. See [batch measurements](https://github.com/ricemath/ricemath-expmath/blob/main/docs/benchmarks.md) for measured speeds
and the command to repeat them. A batch can be slower for some inputs.

Import the functions that you need from the crate root:

```rust
use ricemath_expmath::{Constant, Error, cf_terms, convergents};
```

## Quick start

This program calculates the first convergents of the stored `f64` value of π.
A convergent is a fraction from a continued fraction that you stop early.
The last pair is the rational approximation 355/113.
Put the block in a function that returns `Result<(), ricemath_expmath::Error>`:

```rust
use ricemath_expmath::{Error, cf_terms, convergents};

let x = core::f64::consts::PI;
let mut terms = [0_i64; 4];
assert_eq!(cf_terms(x, &mut terms)?, (4, false));
let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
convergents(&terms, &mut p, &mut q)?;
assert_eq!(p, [3, 22, 333, 355]);
assert_eq!(q, [1, 7, 106, 113]);
Ok::<(), Error>(())
```

This program shows an error. The number 49 is a perfect square, so the Pell equation has no solution of this kind:

```rust
use ricemath_expmath::{Error, pell};

match pell(49) {
    Ok((x, y)) => println!("{x} {y}"),
    Err(Error::InvalidInput { name, reason }) => {
        println!("bad input {name}: {reason}");
    }
    Err(error) => println!("{error}"),
}
```

The program prints:

```text
bad input n: must not be a perfect square
```

## Functions

The table is the index of the free functions of [the crate root](https://github.com/ricemath/ricemath-expmath/blob/main/src/lib.rs).
Each name links to its section below.
All mathematical inputs and outputs are dimensionless.
Lengths, iteration counts and swap counts are counts.
You supply the output slices.
Each example block below needs a function that returns `Result<(), Box<dyn core::error::Error>>`, so that `?` works.

- [`cf_terms`](#cf_terms): returns `(count, complete)`; writes `i64` terms; inputs Float `x`, output slice. Expands the exact float value; a short buffer gives a prefix.
- [`convergents`](#convergents): returns `()`; writes `i64` numerators and denominators; inputs Integer terms, two output slices. Later terms must be positive; arithmetic is checked.
- [`cf_value`](#cf_value): returns Float value; inputs Integer terms. Evaluates backward from the last term.
- [`best_rational`](#best_rational): returns `(i64, u32)`; inputs Float `x`, bound `max_den`. Nearest fraction; ties prefer the smaller denominator, then the numerator.
- [`rational_within`](#rational_within): returns `(i64, u32)`; inputs Float `x`, tolerance `tol`. Smallest denominator within the closed tolerance interval.
- [`sqrt_cf`](#sqrt_cf): returns `(u64, count)`; writes `u64` period terms; inputs `u64 n`, output slice. Accepts every `u64`; squares have period zero.
- [`pell`](#pell): returns `(u64, u64)`; inputs Nonsquare `u64 n`. Solves `x² − n y² = 1`; reports overflow.
- [`pade`](#pade): returns `()`; writes float coefficients; inputs Series `c`, output and work slices. Increasing powers; the denominator constant is 1.
- [`pade_eval`](#pade_eval): returns Float value; inputs Coefficients, float `x`. Horner evaluation; a zero denominator gives an error.
- [`pslq`](#pslq): returns Step count; writes `i64` relation; inputs Float vector `x`, `max_coeff`, `max_iter`, output slice. First nonzero coefficient is positive; candidate only.
- [`lll_reduce`](#lll_reduce): returns Swap count; reduces the basis in place; inputs Row-major basis, `dim`. LLL with δ = 3/4 and `f64` Gram–Schmidt.
- [`constant`](#constant): returns `f32` or `f64`; inputs `Constant` variant. Twelve constants; nearest value in the type.
- [`constant_dd`](#constant_dd): returns `(f64 hi, f64 lo)`; inputs `Constant` variant. Double-double pair.
- [`find_poly`](#find_poly): returns `()`; writes `i64` coefficients; inputs Float `x`, bounds, output slice. PSLQ on powers of `x`; candidate only.
- [`identify_linear`](#identify_linear): returns `()`; writes `i64` coefficients; inputs Float `x`, basis, bounds, output slice. `c₀ x + Σ cᵢ basisᵢ = 0`, with `c₀ > 0`; candidate only.

Guides for each task group:

- [Continued fractions and convergents](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/continued-fractions-and-convergents.md) of the exact binary float value.
- [Rational approximations](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/best-rational-approximations.md) with a denominator bound or an absolute tolerance.
- [Square-root periods and the Pell equation](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/square-root-periods-and-pell-equation.md) with exact integer arithmetic.
- [Padé approximants](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/pade-approximants-from-series.md) from Taylor coefficients.
- [Integer relations with PSLQ](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/pslq-integer-relations.md), the Ferguson–Bailey–Arno algorithm.
- [Lattice basis reduction with LLL](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/lll-lattice-basis-reduction.md), the Lenstra–Lenstra–Lovász algorithm.
- [Mathematical constants and double-double pairs](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/mathematical-constants-double-double.md).
- [Recognize polynomial and linear relations](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/recognize-constants-with-pslq.md) with values that you supply.
- The [guide index and question map](https://github.com/ricemath/ricemath-expmath/blob/main/docs/guide/index.md) helps you choose a function.
- The [function specifications](https://github.com/ricemath/ricemath-expmath/blob/main/spec/) record the methods and the limits.

### `cf_terms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:**

```rust
pub fn cf_terms<T: Float>(
    x: T,
    terms: &mut [i64]) -> Result<(usize,
    bool,
), Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | The number to expand. | Finite. Zero, or 2^-62 ≤ \|x\| < 2^62. |
| `terms` | `&mut [i64]` | none | Output slice for the terms. | At least 1 entry. |

- **Result:** `(usize, bool)`: the count of terms written, and `true` when the slice holds the whole expansion. `false` means the slice was too short. The count is a count; there is no unit.
- **Errors:**

- **InvalidInput `x`:** `x` is `NaN` or infinite. Correct it: Pass a finite number.
- **InvalidInput `terms`:** `terms` is empty. Correct it: Pass a slice with at least 1 entry.
- **NoValue:** `x` is outside the exact range, or a term does not fit in `i64`. Correct it: Use an `x` inside the range.

- **Example:**

```rust
use ricemath_expmath::cf_terms;

let mut terms = [0_i64; 4];
let (count, complete) = cf_terms(core::f64::consts::PI, &mut terms)?;
println!("{count} {complete} {terms:?}");
```

The program prints:

```text
4 false [3, 7, 15, 1]
```

- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### `convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:**

```rust
pub fn convergents(
    terms: &[i64],
    p: &mut [i64],
    q: &mut [i64]) -> Result<(,
), Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `&[i64]` | none | Continued-fraction terms. | At least 1 entry. Each term after the first is 1 or more. |
| `p` | `&mut [i64]` | none | Output slice for the numerators. | Same length as `terms`. |
| `q` | `&mut [i64]` | none | Output slice for the denominators. | Same length as `terms`. |

- **Result:** `()`. On success `p` and `q` hold the fractions `p[k]/q[k]`, one for each term.
- **Errors:**

- **InvalidInput `terms`:** `terms` is empty, or a term after the first is below 1. Correct it: Give at least 1 term, and make later terms positive.
- **InvalidInput `p` or `q`:** A slice has a different length from `terms`. Correct it: Make `p` and `q` as long as `terms`.
- **NoValue:** A numerator or denominator does not fit in `i64`. Correct it: Use fewer or smaller terms.

- **Example:**

```rust
use ricemath_expmath::convergents;

let terms = [3_i64, 7, 15, 1];
let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
convergents(&terms, &mut p, &mut q)?;
println!("{p:?} {q:?}");
```

The program prints:

```text
[3, 22, 333, 355] [1, 7, 106, 113]
```

- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### `cf_value`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:**

```rust
pub fn cf_value<T: Float>(terms: &[i64]) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `&[i64]` | none | Continued-fraction terms. | At least 1 entry. Each term after the first is 1 or more. |

- **Result:** `T`: the value of the continued fraction. You choose `f32` or `f64`. No unit.
- **Errors:**

- **InvalidInput `terms`:** `terms` is empty, or a term after the first is below 1. Correct it: Give at least 1 term, and make later terms positive.
- **NoValue:** The value is not finite. Correct it: Use fewer or smaller terms.

- **Example:**

```rust
use ricemath_expmath::cf_value;

let value: f64 = cf_value(&[3, 7, 15, 1])?;
println!("{value}");
```

The program prints:

```text
3.1415929203539825
```

- **Method:** It works from the last term back to the first, with one division for each term.

### `best_rational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:**

```rust
pub fn best_rational<T: Float>(
    x: T,
    max_den: u32) -> Result<(i64,
    u32,
), Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | The number to approximate. | Finite. Zero, or 2^-30 ≤ \|x\| < 2^30. |
| `max_den` | `u32` | none | The largest denominator allowed. | 1 to 2^31. |

- **Result:** `(i64, u32)`: the numerator and the denominator of the nearest fraction. A tie goes to the smaller denominator, then to the smaller numerator. No unit.
- **Errors:**

- **InvalidInput `x`:** `x` is `NaN` or infinite. Correct it: Pass a finite number.
- **InvalidInput `max_den`:** `max_den` is outside 1 to 2^31. Correct it: Choose a bound in range.
- **NoValue:** `x` is outside the exact range. Correct it: Scale `x` into 2^-30 ≤ \|x\| < 2^30.

- **Example:**

```rust
use ricemath_expmath::best_rational;

let (num, den) = best_rational(core::f64::consts::PI, 100)?;
println!("{num}/{den}");
```

The program prints:

```text
311/99
```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### `rational_within`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:**

```rust
pub fn rational_within<T: Float>(
    x: T,
    tol: T) -> Result<(i64,
    u32,
), Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | The number to approximate. | Finite. Zero, or 2^-30 ≤ \|x\| < 2^30. |
| `tol` | `T` | none | The largest error that you accept. The interval is closed. | Finite. 2^-30 ≤ `tol` ≤ 2^30. |

- **Result:** `(i64, u32)`: the numerator and the denominator of the fraction with the smallest denominator in the interval. No unit.
- **Errors:**

- **InvalidInput `x` or `tol`:** A value is `NaN` or infinite. Correct it: Pass finite numbers.
- **InvalidInput `tol`:** `tol` is outside 2^-30 to 2^30. Correct it: Choose a tolerance in range.
- **NoValue:** `x` is outside the exact range. Correct it: Scale `x` into 2^-30 ≤ \|x\| < 2^30.

- **Example:**

```rust
use ricemath_expmath::rational_within;

let (num, den) = rational_within(0.3333_f64, 0.001)?;
println!("{num}/{den}");
```

The program prints:

```text
1/3
```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

### `sqrt_cf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:**

```rust
pub fn sqrt_cf(n: u64, terms: &mut [u64]) -> (u64, usize)
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64` | none | The whole number under the root. | Any `u64`. |
| `terms` | `&mut [u64]` | none | Output slice for the repeating terms. | May be empty or short. |

- **Result:** `(u64, usize)`: the first term, and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.
- **Errors:**

- **(none):** The function returns a value, not a `Result`. A short `terms` slice means that some terms are not written. Correct it: Pass a longer slice to get the whole period.

- **Example:**

```rust
use ricemath_expmath::sqrt_cf;

let mut terms = [0_u64; 8];
let (first, period) = sqrt_cf(23, &mut terms);
println!("{first} {period} {:?}", &terms[..period]);
```

The program prints:

```text
4 4 [1, 3, 1, 8]
```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:**

```rust
pub fn pell(n: u64) -> Result<(u64, u64), Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u64` | none | The `n` of `x² − n y² = 1`. | Not a perfect square. This excludes 0 and 1. |

- **Result:** `(u64, u64)`: the smallest solution `(x, y)` with `y` above 0. No unit.
- **Errors:**

- **InvalidInput `n`:** `n` is a perfect square. Correct it: Choose a nonsquare `n`.
- **NoValue:** `x` or `y` does not fit in `u64`. Correct it: Choose another `n`. This crate has no big integers.

- **Example:**

```rust
use ricemath_expmath::pell;

let (x, y) = pell(61)?;
println!("{x} {y}");
```

The program prints:

```text
1766319049 226153980
```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:**

```rust
pub fn pade<T: Float>(
    c: &[T],
    num: &mut [T],
    den: &mut [T],
    work: &mut [T]) -> Result<(,
), Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `&[T]` | none | Series coefficients, lowest power first. | At least L + M + 1 entries, all finite. |
| `num` | `&mut [T]` | none | Output: numerator coefficients. Its length is L + 1. | Not empty. |
| `den` | `&mut [T]` | none | Output: denominator coefficients. Its length is M + 1. | Not empty. |
| `work` | `&mut [T]` | none | Scratch slice. | At least M × (M + 1) entries. |

- **Result:** `()`. On success `num` and `den` hold the coefficients from the lowest power up. The first entry of `den` is 1.
- **Errors:**

- **InvalidInput `num` or `den`:** A slice is empty. Correct it: Pass non-empty slices.
- **InvalidInput `c`:** `c` is too short, or an entry is not finite. Correct it: Give L + M + 1 finite coefficients.
- **InvalidInput `work`:** `work` is too short. Correct it: Give M × (M + 1) entries.
- **NoValue:** The linear system has no single answer, or an output is not finite. Correct it: Try other degrees L and M.

- **Example:**

```rust
use ricemath_expmath::pade;

// The series of exp(x): 1 + x + x^2/2 + x^3/6 + x^4/24.
let c = [1.0_f64, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0];
let (mut num, mut den, mut work) =
    ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 6]);
pade(&c, &mut num, &mut den, &mut work)?;
println!("{num:?} {den:?}");
```

The program prints:

```text
[1.0, 0.5, 0.08333333333333337] [1.0, -0.49999999999999994, 0.08333333333333331]
```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `pade_eval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:**

```rust
pub fn pade_eval<T: Float>(
    num: &[T],
    den: &[T],
    x: T,
) -> Result<T, Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `num` | `&[T]` | none | Numerator coefficients, lowest power first. | Not empty. All finite. |
| `den` | `&[T]` | none | Denominator coefficients, lowest power first. | Not empty. All finite. |
| `x` | `T` | none | The point of evaluation. | Finite. |

- **Result:** `T`: the numerator divided by the denominator at `x`. No unit.
- **Errors:**

- **InvalidInput `num`, `den` or `x`:** A slice is empty, or a value is not finite. Correct it: Pass non-empty slices of finite numbers.
- **NoValue:** The denominator is zero at `x`, or the result is not finite. Correct it: Use another `x`.

- **Example:**

```rust
use ricemath_expmath::pade_eval;

// (1 + 2x) / (1 + x) at x = 3.
let value = pade_eval(&[1.0_f64, 2.0], &[1.0, 1.0], 3.0)?;
println!("{value}");
```

The program prints:

```text
1.75
```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:**

```rust
pub fn pslq<T: Float>(
    x: &[T],
    max_coeff: i64,
    max_iter: u32,
    rel: &mut [i64],
) -> Result<u32, Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | none | The numbers to relate. | 2 to 8 entries, all finite. |
| `max_coeff` | `i64` | none | The largest coefficient that you accept. | 1 or more. |
| `max_iter` | `u32` | count | The most steps of the search. | Any `u32`. |
| `rel` | `&mut [i64]` | none | Output: the relation coefficients. | Same length as `x`. |

- **Result:** `u32`: the count of steps taken. On success `rel` holds a primitive relation. Its first nonzero coefficient is positive. A relation is a candidate, not a proof.
- **Errors:**

- **InvalidInput `x`:** `x` has fewer than 2 or more than 8 entries, or a value is not finite. Correct it: Pass 2 to 8 finite numbers.
- **InvalidInput `rel`:** `rel` has a different length from `x`. Correct it: Make `rel` as long as `x`.
- **InvalidInput `max_coeff`:** `max_coeff` is below 1. Correct it: Pass 1 or more.
- **NoValue:** No relation was found within `max_coeff`, the norm bound or `max_iter`; or the arithmetic overflowed. Correct it: Raise the limits, or accept that there is no small relation.

- **Example:**

```rust
use ricemath_expmath::pslq;

// ln 2 + ln 3 - ln 6 = 0.
let x = [2.0_f64.ln(), 3.0_f64.ln(), 6.0_f64.ln()];
let mut rel = [0_i64; 3];
let steps = pslq(&x, 100, 1000, &mut rel)?;
println!("{rel:?} after {steps} steps");
```

The program prints:

```text
[1, 1, -1] after 1 steps
```

- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### `lll_reduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:**

```rust
pub fn lll_reduce(basis: &mut [i64], dim: usize) -> Result<u32, Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `basis` | `&mut [i64]` | none | The vectors, one after the other. The function reduces them in place. | 1 to 8 vectors. Each entry has magnitude at most 2^20. The vectors are independent. |
| `dim` | `usize` | count | The length of each vector. | 1 to 8. |

- **Result:** `u32`: the count of swaps made. `basis` holds the reduced vectors. The method is LLL with δ = 3/4.
- **Errors:**

- **InvalidInput `dim`:** `dim` is outside 1 to 8. Correct it: Pass 1 to 8.
- **InvalidInput `basis`:** The length is not `dim` times 1 to 8, or an entry is too large. Correct it: Check the layout and the size of the entries.
- **NoValue:** The vectors depend on each other (a zero vector counts), or a checked operation overflowed. Correct it: Remove dependent vectors, or use smaller entries.

- **Example:**

```rust
use ricemath_expmath::lll_reduce;

let mut basis = [1_i64, 1, 1, -1, 0, 2, 3, 5, 6];
let swaps = lll_reduce(&mut basis, 3)?;
println!("{swaps} swaps, {basis:?}");
```

The program prints:

```text
2 swaps, [0, 1, 0, 1, 0, 1, -2, 0, 1]
```

- **Method:** It runs the LLL method with exact whole numbers.

### `constant`

- **In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.
- **Call:**

```rust
pub fn constant<T: Float>(c: Constant) -> T
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Constant` | none | The name of the constant. | A variant of `Constant`. |

- **Result:** `T`: the nearest value in the type that you choose. No unit. The function has no error case.
`Constant` is a public enum. It is non-exhaustive, `Copy` and `Eq`. Its variants are `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`. They have no fields. `constant_dd` uses the same enum.

- **Errors:**

- **(none):** The function returns a value, not a `Result`. Correct it: Nothing to correct.

- **Example:**

```rust
use ricemath_expmath::{Constant, constant};

let a: f64 = constant(Constant::Pi);
let b = constant::<f32>(Constant::Pi);
println!("{a} {b}");
```

The program prints:

```text
3.141592653589793 3.1415927
```

- **Method:** It reads a table of values that were set once, and rounds to the type that you choose.

### `constant_dd`

- **In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.
- **Call:**

```rust
pub fn constant_dd(c: Constant) -> (f64, f64)
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Constant` | none | The name of the constant. | A variant of `Constant`. |

- **Result:** `(f64, f64)`: `(hi, lo)`. `hi` is the nearest `f64`. `lo` is the rounded rest. The value is `hi + lo`. No unit. The function has no error case.
- **Errors:**

- **(none):** The function returns a value, not a `Result`. Correct it: Nothing to correct.

- **Example:**

```rust
use ricemath_expmath::{Constant, constant_dd};

let (hi, lo) = constant_dd(Constant::Pi);
println!("{hi} {lo:e}");
```

The program prints:

```text
3.141592653589793 1.2246467991473532e-16
```

- **Method:** It reads a table of values that were set once. `hi` is the nearest `f64` and `lo` is the rest.

### `find_poly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:**

```rust
pub fn find_poly<T: Float>(
    x: T,
    max_coeff: i64,
    max_iter: u32,
    coeffs: &mut [i64]) -> Result<(,
), Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | The number. | Finite. |
| `max_coeff` | `i64` | none | The largest coefficient that you accept. | 1 or more. |
| `max_iter` | `u32` | count | The most steps of the search. | Any `u32`. |
| `coeffs` | `&mut [i64]` | none | Output: coefficients, lowest power first. The length is the degree plus 1. | 2 to 8 entries. |

- **Result:** `()`. On success `coeffs` holds the polynomial. The last nonzero coefficient is positive. The result is a candidate. It is not a proof, and it is not always a minimal polynomial.
- **Errors:**

- **InvalidInput `x`:** `x` is not finite. Correct it: Pass a finite number.
- **InvalidInput `coeffs`:** `coeffs` has fewer than 2 or more than 8 entries. Correct it: Pass 2 to 8 entries.
- **InvalidInput `max_coeff`:** `max_coeff` is below 1. Correct it: Pass 1 or more.
- **NoValue:** No relation was found within the limits. Correct it: Raise the limits or the degree.

- **Example:**

```rust
use ricemath_expmath::find_poly;

let mut coeffs = [0_i64; 3];
find_poly(2.0_f64.sqrt(), 100, 1000, &mut coeffs)?;
println!("{coeffs:?}");
```

The program prints:

```text
[-2, 0, 1]
```

- **Method:** It runs PSLQ on the powers of `x`.

### `identify_linear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:**

```rust
pub fn identify_linear<T: Float>(
    x: T,
    basis: &[T],
    max_coeff: i64,
    max_iter: u32,
    coeffs: &mut [i64]) -> Result<(,
), Error>
```

- **Inputs:** `T` is `f32` or `f64` for the float functions; both are supported.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | The number. | Finite. |
| `basis` | `&[T]` | none | The known numbers. Add `1.0` to allow a rational part. | 1 to 7 entries, all finite. |
| `max_coeff` | `i64` | none | The largest coefficient that you accept. | 1 or more. |
| `max_iter` | `u32` | count | The most steps of the search. | Any `u32`. |
| `coeffs` | `&mut [i64]` | none | Output: the coefficient of `x`, then one for each basis value. | Length `basis.len() + 1`. |

- **Result:** `()`. On success `coeffs` holds `c₀, c₁, …` with `c₀ x + c₁ basis₁ + … = 0` and `c₀ > 0`. The result is a candidate, not a proof.
- **Errors:**

- **InvalidInput `x` or `basis`:** A value is not finite, or `basis` has fewer than 1 or more than 7 entries. Correct it: Pass finite numbers, and 1 to 7 basis values.
- **InvalidInput `coeffs`:** `coeffs` has the wrong length. Correct it: Use length `basis.len() + 1`.
- **InvalidInput `max_coeff`:** `max_coeff` is below 1. Correct it: Pass 1 or more.
- **NoValue:** No relation was found within the limits, or the relation does not use `x`. Correct it: Raise the limits, or add basis values.

- **Example:**

```rust
use ricemath_expmath::identify_linear;

let pi = core::f64::consts::PI;
let mut coeffs = [0_i64; 3];
// Is x = 0.5 + 2 pi a mix of 1 and pi?
identify_linear(0.5 + 2.0 * pi, &[1.0, pi], 100, 1000, &mut coeffs)?;
println!("{coeffs:?}");
```

The program prints:

```text
[2, -1, -4]
```

- **Method:** It runs PSLQ on `x`, the number 1 and the known numbers.

## Errors

Fallible functions return `Result<_, Error>`.
`Error` is a public enum at the crate root. It is non-exhaustive, so add a catch-all arm when you match it.
It implements `Debug`, `Display` and `core::error::Error`.

- `Error::InvalidInput { name, reason }`: the argument `name` is wrong. `reason` says why. The name is the first invalid argument in the check order of the module. Both fields are `&'static str`.
- `Error::NoValue { reason }`: the inputs are valid, but there is no result that the type can hold.

| Functions | `InvalidInput` | `NoValue` |
|---|---|---|
| `cf_terms`, `convergents`, `cf_value` | Nonfinite `x`, empty or mismatched slices, later terms below 1 | `cf_terms` outside its exact range; integer overflow; nonfinite evaluation |
| `best_rational`, `rational_within` | Nonfinite floats, denominator bound or tolerance outside its allowed range | `x` outside the exact range |
| `pell` | Perfect-square `n`, including zero | Solution or intermediate integer overflow |
| `pade`, `pade_eval` | Empty or nonfinite required coefficients, insufficient workspace, nonfinite evaluation point | Singular system, zero evaluation denominator, nonfinite output |
| `pslq`, `find_poly`, `identify_linear` | Invalid vector or output lengths, nonfinite inputs or powers, `max_coeff < 1` | No relation within bounds, arithmetic overflow, unusable numerical state; linear relation excludes `x` |
| `lll_reduce` | Invalid dimension, basis length or entry magnitude | Dependent basis or checked arithmetic failure |

`sqrt_cf`, `constant` and `constant_dd` return directly and have no error cases.

## Number types

A function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds once to that type. When the index lists one, `name_u` takes measured numbers with uncertainty bounds, and `name_ratio` takes integers or exact ratios. For a simple arithmetic formula, `name_ratio` returns an exact fraction; algorithmic functions convert exact inputs once to `f64` and return the same result as the plain call. A 64-bit integer that `f64` cannot hold exactly is an error.

For example, `best_rational(2.75_f64, 100)` returns `(11, 4)`, `best_rational::<f32>(2.75_f32, 100)` returns `(11, 4)`, and `best_rational_ratio((11, 4), 100)` returns `(11, 4)`. The complete list is in [`docs/number-forms.tsv`](https://github.com/ricemath/ricemath-expmath/blob/main/docs/number-forms.tsv).

`constant_dd` always returns two `f64` values. Integer functions use `i64`, `u32` and `u64`. They check each step and give `NoValue` on overflow. PSLQ and recognition results are candidates at the input precision; they are not proofs and do not guarantee a minimal polynomial. Arbitrary-precision numbers are not part of this crate.

Input ranges:

- `cf_terms`: `x` is zero or `2^-62 ≤ |x| < 2^62`.
- Rational approximation: `x` is zero or `2^-30 ≤ |x| < 2^30`; `1 ≤ max_den ≤ 2^31`; `2^-30 ≤ tol ≤ 2^30`.
- PSLQ takes 2–8 values. Polynomial degree is 1–7. Linear recognition takes 1–7 basis values.
- LLL takes 1–8 vectors of dimension 1–8. Input magnitudes are at most `2^20`.
- Padé degrees `L` and `M` need at least `L + M + 1` series coefficients and `M * (M + 1)` workspace entries.

The [specifications](https://github.com/ricemath/ricemath-expmath/blob/main/spec/) give the full input rules.

## Accuracy

We compared the results of this crate with independent calculations.
The [validation report](https://github.com/ricemath/ricemath-expmath/blob/main/docs/validation-report.json) lists the rows, the error rows and the largest error of each function that has reference rows.
The functions that are not in the report, and the reason for each, are in `NOT_IN_REPORT` in `tests/validation_report_coverage.rs`.
A row checks one scalar result. It is not an independent case.
Both labels of `constant_dd` use the same `f64` pairs, and the integer functions use the same rows under both labels.

- Exact Python arithmetic, and mpmath with 60 digits, give reference values.
- Other formulas, brute force and independent calculations check the same results.
- numpy and scipy in `float64`, and Python fractions, give a third comparison where it applies.
- Tests in Rust check identities, round trips and residuals.

Each float row has a bound of the form `k * eps * scale`.
The report value `worst` is the error in units of `eps * scale`.
The largest values are in `pade`: 1.399e3 for `f64` and 1.585e2 for `f32`.
Integer results are exact.
Zero measured float error means that the crate agrees with the reference on those rows.
These checks do not measure speed or arbitrary-precision behavior.

## Sources

The methods are known mathematics.
The Euclid algorithm on the exact binary fraction of a float gives the continued fractions.
Gaussian elimination solves the linear system of the Padé approximants.
The PSLQ code follows the algorithm of Ferguson, Bailey and Arno.
The LLL code follows the algorithm of Lenstra, Lenstra and Lovász.
No code of another library was copied or ported.
mpmath, numpy and scipy gave reference values for the tests. Their source code was not read.
The [provenance record](https://github.com/ricemath/ricemath-expmath/blob/main/PROVENANCE.md) has the table of sources, with a `Read` column for each one, and the rules.
The [notice](https://github.com/ricemath/ricemath-expmath/blob/main/NOTICE) gives the roles and the licences of the reference packages.

## Release notes

The newest release is first. The [full changelog](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md) has more detail.

- **0.1.2 (2026-12-14):** new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. See the [function pages](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/functions.md). No change to the functions or their results.
- **0.1.1 (2026-12-08):** the crate is on [crates.io](https://crates.io/crates/ricemath-expmath). It followed 0.1.0 on the same day. The changelog lists no other change to the Rust API.
- **0.1.0 (2026-12-08):** the first release. It has these 15 functions at the crate root: `cf_terms`, `convergents`, `cf_value`, `best_rational`, `rational_within`, `sqrt_cf`, `pell`, `pade`, `pade_eval`, `pslq`, `lll_reduce`, `constant`, `constant_dd`, `find_poly` and `identify_linear`. It also has the `Constant` enum, the sealed `Float` trait and `Error`. It is `no_std`, allocates nothing and has no unsafe code. `libm` is the only dependency. Tests compare the results with exact integer values and high-precision values, in `f64` and `f32`.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

## Batch functions

The batch functions are in the Rust library only. They use scalar kernels and caller-owned output slices.

### batch_kernel
**In plain words:** Reports the active implementation. Returns `"scalar"` when the optional `simd` feature is off; with the feature on, returns `"avx2"` on a supported x86-64 processor, `"neon"` on a supported ARM64 processor, and `"scalar"` on any other processor. It takes no input and cannot fail.

### pade_eval_batch
**In plain words:** Evaluates a rational polynomial at many points in one call. Pass shared numerator and denominator coefficients, input points, and one result slot per point. Each slot has the same value bits or error as `pade_eval`. A wrong output length returns `BatchError` before writes.

### series_reciprocal_batch
**In plain words:** Computes the reciprocal of each input power series in one call. Pass input series, mutable output series, and one result slot per series. Each lane follows `pade::series_reciprocal`, including partial writes on overflow. Wrong outer lengths return `BatchError` before writes. Output series contain 1 to 32 coefficients.

The [bibliography](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/bibliography.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

See [Worked examples](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/examples.md) for applied examples across several function groups.

<!-- user-page -->
