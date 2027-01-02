# ricemath-expmath for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

**Blood itself is pre-alpha, changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

`ricemath-expmath` helps you find simple number patterns. It works with continued
fractions, rational approximations, Pell equations, power series, integer relations,
small integer matrices, and mathematical constants. This package is written in Blood only. It calls
no C library and no Rust library, and it needs no capability of the host (`caps: []`).

## Install

Blood has no package registry. Add the package from its Git address with `blood pkg add`. Give a
tag or a full commit, and name the folder of the package with `--path`:

```sh
blood pkg add github:ricemath/ricemath-expmath@TAG_OR_FULL_COMMIT --path blood/expmath
blood pkg lock
```

`--tag`, `--branch` and `--rev` with a full Git URL work as well. Read `blood guide packages` for
the rules. The package name is `ricemath_expmath`; call its functions as `ricemath_expmath.NAME`.

## Complete example

This program is `blood/example/example.blood`. It is a member of its own in the workspace, so
that the library keeps no access to the host:

```blood
namespace example

priv fn say(text: str) -> () needs { std.sys.Stdio } fails { std.sys.IoError } {
    std.sys.Stdio.write_out(std.bytes.of_str(text))?
}

priv fn report(e: ricemath_expmath.Error) -> u8 needs { std.sys.Stdio } fails { std.sys.IoError } {
    say("${ricemath_expmath.Error.display(e)}\n")?
    1
}

pub fn main() -> u8 fails { std.sys.IoError } {
    provide { std.sys.Host } {
        let fraction = ricemath_expmath.best_rational(3.141592653589793, 113) catch {
            e => return report(e)?
        }
        say("${fraction.0}/${fraction.1}\n")?
        let solution = ricemath_expmath.pell(2) catch { e => return report(e)? }
        say("${solution.0}, ${solution.1}\n")?
        let terms: [i64] = [3, 7, 15, 1]
        let value = ricemath_expmath.cf_value(terms) catch { e => return report(e)? }
        say("${value}\n")?
        let failed = ricemath_expmath.best_rational(0.0 / 0.0, 113) catch {
            e => {
                say("${ricemath_expmath.Error.display(e)}\n")?
                return 0
            }
        }
        say("${failed.0}\n")?
        0
    }
}
```

Output:

```text
355/113
3, 2
3.1415929203539825
invalid input x: must be finite
```

## Errors and numbers

A function that can fail declares `fails { Error }`. `Error` is either `InvalidInput` (with the
`name` of the input and a `reason`) or `NoValue` (with a `reason`). Catch it with `catch`, as the
example does. `Error.display` gives the text, such as `invalid input x: must be finite`. The
program can go on after an error.

All inputs and results have no unit. `f64` is the 64-bit form and `f32` is the 32-bit form: a name
with the ending `_f32` is the 32-bit form of the function. A function that fills a list writes into
the `mut` list that you give. Blood has no `usize`, so a length or an index is `u64`. A `Constant`
name selects a constant for `constant`, `constant_dd` and their `_f32` forms.

No function of this library returns a standard deviation or an uncertain value, so there is no
note of uncertainty to read. Each result is the value that the function states.

The faults of the compiler that the package works around are in
[blood/COMPILER-BUGS.md](https://github.com/ricemath/ricemath-expmath/blob/main/blood/COMPILER-BUGS.md).

Not in this language: batch_kernel, pade_eval_batch, pade_eval_batch_ratio, series_reciprocal_batch, smith_normal_form, integer_kernel, solve_integer, cf_terms_ratio, best_rational_ratio, rational_within_ratio, pade_eval_ratio, find_poly_ratio, identify_linear_ratio, pslq_ratio

- `batch_kernel`: needs the batch module, which this package does not have yet.
- `pade_eval_batch`: needs the batch module, which this package does not have yet.
- `pade_eval_batch_ratio`: takes ExactNumber lists, and Blood has no generic trait for them.
- `series_reciprocal_batch`: needs the batch module, which this package does not have yet.
- `smith_normal_form`: not ported yet; only lll_reduce and hermite_normal_form of the lll module are.
- `integer_kernel`: not ported yet; only lll_reduce and hermite_normal_form of the lll module are.
- `solve_integer`: not ported yet; only lll_reduce and hermite_normal_form of the lll module are.
- `cf_terms_ratio`: takes an ExactNumber and only converts it in front of cf_terms; Blood has no generic trait for it.
- `best_rational_ratio`: takes an ExactNumber and only converts it in front of best_rational; Blood has no generic trait for it.
- `rational_within_ratio`: takes an ExactNumber and only converts it in front of rational_within; Blood has no generic trait for it.
- `pade_eval_ratio`: takes ExactNumber lists, and Blood has no generic trait for them.
- `find_poly_ratio`: takes ExactNumber values, and Blood has no generic trait for them.
- `identify_linear_ratio`: takes ExactNumber values, and Blood has no generic trait for them.
- `pslq_ratio`: takes ExactNumber lists, and Blood has no generic trait for them.

The number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate` need the shared number
types as a Blood package, so they are not in this language.

## Functions

The table shows each public call with its result. The sections below give the use of the
functions with a plain-words text.

| Blood call | Result |
| --- | --- |
| `constant_all()` | [Constant; 12] |
| `constant(c: Constant)` | f64 |
| `constant_dd(c: Constant)` | (f64, f64) |
| `cf_terms(x: f64, mut terms: [i64])` | (u64, bool) |
| `convergents(terms: [i64], mut p: [i64], mut q: [i64])` | () |
| `cf_value(terms: [i64])` | f64 |
| `find_poly(x: f64, max_coeff: i64, max_iter: u32, mut coeffs: [i64])` | () |
| `identify_linear(x: f64, basis: [f64], max_coeff: i64, max_iter: u32, mut coeffs: [i64])` | () |
| `lll_reduce(mut basis: [i64], dim: u64)` | u32 |
| `hermite_normal_form(mut a: [i64], cols: u64)` | u64 |
| `pade(c: [f64], mut num: [f64], mut den: [f64], mut work: [f64])` | () |
| `pade_eval(num: [f64], den: [f64], x: f64)` | f64 |
| `series_reciprocal(f: [f64], mut out: [f64])` | () |
| `series_exp(f: [f64], mut out: [f64])` | () |
| `series_log(f: [f64], mut out: [f64])` | () |
| `pslq(x: [f64], max_coeff: i64, max_iter: u32, mut rel: [i64])` | u32 |
| `sqrt_cf(n: u64, mut terms: [u64])` | (u64, u64) |
| `pell(n: u64)` | (u64, u64) |
| `quadratic_cf(p: i64, q: i64, d: u64, mut terms: [i64])` | (u64, u64) |
| `pell_negative(n: u64)` | (u64, u64) |
| `pell_nth(n: u64, k: u32)` | (u64, u64) |
| `pell_general(n: u64, c: i64, mut out: [(u64, u64)])` | u64 |
| `pell_general_next(n: u64, x: u64, y: u64)` | (u64, u64) |
| `farey_neighbors(p: i64, q: u32, n: u32)` | ((i64, u32), (i64, u32)) |
| `simplest_between(p1: i64, q1: u32, p2: i64, q2: u32)` | (i64, u32) |
| `best_rational(x: f64, max_den: u32)` | (i64, u32) |
| `rational_within(x: f64, tol: f64)` | (i64, u32) |

### constant
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.

### constant_dd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

### cf_terms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

### cf_value
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

### convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

### find_poly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

### identify_linear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

### lll_reduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

### pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

### pade_eval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

### pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

### pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

### sqrt_cf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

### best_rational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

### rational_within
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

## Release notes

- 0.1.2: the first Blood port of the library, with the same results as the Rust library for the
  functions in the table. It is tested with Blood 0.0.25 only.

## Source

The source is the folder [blood/](https://github.com/ricemath/ricemath-expmath/blob/main/blood/) of the repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
