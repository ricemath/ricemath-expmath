# pyrmathexpmath

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

It is for Python users who do engineering and scientific calculations.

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
- **Error:** the answer of a function that has no result. It says which input is wrong, or why no result exists.

## Install

```sh
pip install pyrmathexpmath
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- Wheels support these platforms: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-notes.md).

Import the package with `import pyrmathexpmath as rm`.

### Where it installs

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with Python 3.11 or later | wheel (one wheel for each system) | built by the wheels workflow |
| Any other system that has Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel built with the free-threaded feature | built on request, not on PyPI yet |

## Quick start

Get a fraction, solve a Pell equation and fill a list of terms:

```python
import math

import pyrmathexpmath as rm

print(rm.best_rational(math.pi, 113))
print(rm.pell(61))
terms = [0] * 4
print(rm.cf_terms(math.pi, terms), terms)
```

```text
(355, 113)
(1766319049, 226153980)
(4, False) [3, 7, 15, 1]
```

Catch an input error:

```python
import pyrmathexpmath as rm

try:
    rm.pell(4)
except rm.InvalidInputError as error:
    print(error.name, error.reason)
```

```text
n must not be a perfect square
```

## Number types

Keep the same function name and choose the number type of its real inputs.
Python `float` inputs use the existing f64 calculation and keep the same result bits.
An `int` or `fractions.Fraction` selects the ratio form when the C binding has one.
A float mixed with an integer or fraction selects f64; integers must fit f64 exactly.
An integer such as `2**53 + 1` raises an error rather than losing a digit.
Boolean inputs are refused. Fractions have signed 64-bit numerator and denominator
limits at the C boundary; a denominator of zero is an error.

```python
from fractions import Fraction

import pyrmathexpmath as rm

print(rm.best_rational(2.75, 100))
print(rm.best_rational(2, 100))
print(rm.best_rational(Fraction(11, 4), 100))
```

```text
(11, 4)
2
11/4
```

When all real inputs are `numpy.float32`, the same name selects f32.
The package never imports NumPy itself. The old `_f32` names also work without NumPy.
Finite inputs above the f32 range raise `OverflowError`.

```python
import numpy as np

import pyrmathexpmath as rm

print(rm.best_rational(np.float32(2.75), 100))
```

```text
(11, 4)
```

The forms follow `docs/number-forms.tsv`; `-` means no such form.
The present aggregate bindings retain f64 and f32 for `pade`, `pade_eval`,
`series_reciprocal`, `series_exp`, `series_log`, `pslq`, and `identify_linear`.
Ratio and integer forms of `pade_eval`, `pslq`, and `identify_linear` cannot use
the present C ABI: their input arrays contain floating elements, with no ratio
array entry point. Integer elements are checked before the existing float conversion;
Fraction-only aggregate inputs raise `TypeError`.
`pade_eval_batch` and `series_reciprocal_batch` have no Python binding: their
per-item result arrays and nested mutable slices have no present C entry point.
`constant` and `constant_dd` (including `constant_dd_f32`) have no Python binding:
the present package has no constant enum interface. `cf_value` has no real inputs,
so use its existing `_f32` name for the f32 output. Integer-only functions keep
their current exact integer results. No uncertainty forms are listed for this API.

## Functions

An output buffer is a list that the call fills in place. Allocate its entries before the call.
A scalar output is returned as one value or as a tuple of values.
All inputs and results have no physical unit.
`Sequence` means a sequence such as a list or tuple.

Each function has an `_f32` form in the same section. Float forms round in f32.
Integer-only forms give the same exact integer calculation.
No function returns a result class; results are scalars, tuples or caller-supplied lists.

Not in this language: constant, constant_dd

- Continued fractions: [cf_terms](#cf_terms), [convergents](#convergents), [cf_value](#cf_value), [sqrt_cf](#sqrt_cf), [quadratic_cf](#quadratic_cf).
- Rational approximation: [best_rational](#best_rational), [rational_within](#rational_within), [simplest_between](#simplest_between), [farey_neighbors](#farey_neighbors).
- Pell equations: [pell](#pell), [pell_negative](#pell_negative), [pell_nth](#pell_nth), [pell_general](#pell_general), [pell_general_next](#pell_general_next).
- Padé approximants and series: [pade](#pade), [pade_eval](#pade_eval), [series_reciprocal](#series_reciprocal), [series_exp](#series_exp), [series_log](#series_log).
- Integer relations: [pslq](#pslq), [find_poly](#find_poly), [identify_linear](#identify_linear).
- Integer lattices and matrices: [lll_reduce](#lll_reduce), [hermite_normal_form](#hermite_normal_form), [smith_normal_form](#smith_normal_form), [integer_kernel](#integer_kernel), [solve_integer](#solve_integer).

Every function can raise `OverflowError` for an integer outside its parameter range.
Use the types and limits in its table. Wrong Python types or missing arguments can raise `TypeError`.
The [Errors](#errors) section describes common exception attributes and unexpected failures.

### `cf_terms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

- **Call:**

```text
cf_terms(x: float, terms: list[int]) -> tuple[int, bool]
cf_terms_f32(x: float, terms: list[int]) -> tuple[int, bool]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | None | Number to expand | Finite; 0 or 2^-62 <= abs(x) < 2^62 |
| `terms` | `list[int]` | None | Output terms | At least 1 entry |

- **Result:** `tuple[int, bool]`, no unit: `(count, complete)`. `count` is the number written. `complete` is `True` only for a full expansion. `terms[:count]` holds the terms.

- **Errors:** `InvalidInputError` (`ValueError`): `x` is not finite or `terms` is empty. Supply a finite number and a nonempty list. `NoValueError` (`ArithmeticError`): `x` is outside the allowed size or a term exceeds signed 64-bit range. Use a number in range. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

terms = [0] * 4
print(rm.cf_terms(3.141592653589793, terms), terms)
```

```text
(4, False) [3, 7, 15, 1]
```

- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### `convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

- **Call:**

```text
convergents(terms: list[int], p: list[int], q: list[int]) -> None
convergents_f32(terms: list[int], p: list[int], q: list[int]) -> None
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `terms` | `list[int]` | None | Continued-fraction terms | Nonempty; terms after the first >= 1 |
| `p` | `list[int]` | None | Output numerators | Same length as terms |
| `q` | `list[int]` | None | Output denominators | Same length as terms |

- **Result:** `None`, no unit. `p[i] / q[i]` is the fraction through term `i`. Both lists contain exact integers.

- **Errors:** `InvalidInputError` (`ValueError`): the terms are empty or invalid, or an output length differs. Correct the terms and list lengths. `NoValueError` (`ArithmeticError`): a numerator or denominator exceeds signed 64-bit range. Use fewer terms. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

p, q = [0] * 4, [0] * 4
rm.convergents([3, 7, 15, 1], p, q)
print(p, q)
```

```text
[3, 22, 333, 355] [1, 7, 106, 113]
```

- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### `cf_value`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

- **Call:**

```text
cf_value(terms: list[int]) -> float
cf_value_f32(terms: list[int]) -> float
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `terms` | `list[int]` | None | Continued-fraction terms | Nonempty; terms after the first >= 1 |

- **Result:** `float`, no unit: the value of the continued fraction.

- **Errors:** `InvalidInputError` (`ValueError`): the terms are empty or invalid. Supply valid terms. `NoValueError` (`ArithmeticError`): the value is not finite. Use terms whose value fits the chosen precision. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.cf_value([3, 7, 15, 1]))
print(rm.cf_value_f32([3, 7, 15, 1]))
```

```text
3.1415929203539825
3.1415929794311523
```

- **Method:** It works from the last term back to the first, with one division for each term.

### `best_rational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

- **Call:**

```text
best_rational(x: float, max_den: int) -> tuple[int, int]
best_rational_f32(x: float, max_den: int) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | None | Number to approximate | Finite; 0 or 2^-30 <= abs(x) < 2^30 |
| `max_den` | `int` | None | Largest denominator | 1 to 2^31 |

- **Result:** `tuple[int, int]`, no unit: `(p, q)` gives the closest fraction `p / q`. `q` is positive. A tie uses the smaller `q`, then the smaller `p`.

- **Errors:** `InvalidInputError` (`ValueError`): `x` is not finite or `max_den` is outside its limits. Correct that input. `NoValueError` (`ArithmeticError`): `x` is outside the allowed size. Use a number in range. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import math

import pyrmathexpmath as rm

print(rm.best_rational(math.pi, 113))
```

```text
(355, 113)
```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### `rational_within`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

- **Call:**

```text
rational_within(x: float, tol: float) -> tuple[int, int]
rational_within_f32(x: float, tol: float) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | None | Number to approximate | Finite; 0 or 2^-30 <= abs(x) < 2^30 |
| `tol` | `float` | None | Largest absolute error | Finite; 2^-30 to 2^30 |

- **Result:** `tuple[int, int]`, no unit: `(p, q)` gives the fraction with the smallest positive denominator within `tol` of `x`. For denominator 1, it chooses the integer nearest `x`; a tie uses the smaller integer.

- **Errors:** `InvalidInputError` (`ValueError`): `x` is not finite or `tol` is not finite or outside its limits. Correct that input. `NoValueError` (`ArithmeticError`): `x` is outside the allowed size. Use a number in range. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.rational_within(3.14159, 0.001))
```

```text
(201, 64)
```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

### `sqrt_cf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

- **Call:**

```text
sqrt_cf(n: int, terms: list[int]) -> tuple[int, int]
sqrt_cf_f32(n: int, terms: list[int]) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | None | Number under the square root | 0 to 2^64 - 1 |
| `terms` | `list[int]` | None | Output repeating terms | Any length, including 0 |

- **Result:** `tuple[int, int]`, no unit: `(a0, period)`. `a0` is the integer part. `period` is the full number of repeating terms. The list receives at most one period, without `a0`. Short lists receive a prefix. Unused slots stay unchanged. A square has period 0.

- **Errors:** No mathematical error for an integer in range. An integer outside the stated range raises `OverflowError`; use an unsigned 64-bit value. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

terms = [0] * 4
print(rm.sqrt_cf(7, terms), terms)
```

```text
(2, 4) [1, 1, 1, 4]
```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

- **Call:**

```text
pell(n: int) -> tuple[int, int]
pell_f32(n: int) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | None | Number in x*x - n*y*y = 1 | 0 to 2^64 - 1; not a square |

- **Result:** `tuple[int, int]`, no unit: `(x, y)`, the smallest positive solution. Both values fit unsigned 64-bit integers.

- **Errors:** `InvalidInputError` (`ValueError`): `n` is a square, including 0 or 1. Choose a nonsquare. `NoValueError` (`ArithmeticError`): the solution exceeds unsigned 64-bit range. Use another `n`. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pell(61))
```

```text
(1766319049, 226153980)
```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `quadratic_cf`

- **In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

- **Call:**

```text
quadratic_cf(p: int, q: int, d: int, terms: list[int]) -> tuple[int, int]
quadratic_cf_f32(p: int, q: int, d: int, terms: list[int]) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | None | Integer part of the numerator | abs(p) <= 2^20 |
| `q` | `int` | None | Divisor | Nonzero; abs(q) <= 2^20; divides d - p*p |
| `d` | `int` | None | Number under the square root | Nonsquare; 0 to 2^40 |
| `terms` | `list[int]` | None | Output terms, including the first term | Any length, including 0 |

- **Result:** `tuple[int, int]`, no unit: `(preperiod, period)`. `preperiod` counts terms before repetition. `period` counts repeating terms. The list receives one preperiod and one period, truncated to its length. Unused slots stay unchanged.

- **Errors:** `InvalidInputError` (`ValueError`): `d`, `q` or `p` violates the table. Correct that input. `NoValueError` (`ArithmeticError`): a term cannot fit signed 64-bit range. Use smaller inputs. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

terms = [0] * 2
print(rm.quadratic_cf(0, 1, 2, terms), terms)
```

```text
(1, 1) [1, 2]
```

- **Method:** It uses exact integer steps and detects the repeating pair of values.

### `pell_negative`

- **In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

- **Call:**

```text
pell_negative(n: int) -> tuple[int, int]
pell_negative_f32(n: int) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | None | Number in x*x - n*y*y = -1 | 0 to 2^64 - 1; not a square |

- **Result:** `tuple[int, int]`, no unit: `(x, y)`, the smallest positive solution.

- **Errors:** `InvalidInputError` (`ValueError`): `n` is a square. Choose a nonsquare. `NoValueError` (`ArithmeticError`): the square-root period is even, so no solution exists, or the solution exceeds unsigned 64-bit range. Use another `n`. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pell_negative(2))
```

```text
(1, 1)
```

- **Method:** It uses the convergent before the last term of an odd square-root period.

### `pell_nth`

- **In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

- **Call:**

```text
pell_nth(n: int, k: int) -> tuple[int, int]
pell_nth_f32(n: int, k: int) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | None | Number in the positive Pell equation | 0 to 2^64 - 1; not a square |
| `k` | `int` | None | Solution number, starting at 1 | 1 to 2^32 - 1 |

- **Result:** `tuple[int, int]`, no unit: `(x, y)`, the `k`-th positive solution of `x*x - n*y*y = 1`.

- **Errors:** `InvalidInputError` (`ValueError`): `n` is a square or `k` is 0. Choose a nonsquare and a positive `k`. `NoValueError` (`ArithmeticError`): the first solution or its power exceeds unsigned 64-bit range. Reduce `k` or use another `n`. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pell_nth(2, 2))
```

```text
(17, 12)
```

- **Method:** It raises the first Pell solution to power k with checked integer products.

### `pell_general`

- **In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

- **Call:**

```text
pell_general(n: int, c: int, out: list[tuple[int, int]]) -> int
pell_general_f32(n: int, c: int, out: list[tuple[int, int]]) -> int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | None | Number in x*x - n*y*y = c | Nonsquare; 2 to 2^64 - 1 |
| `c` | `int` | None | Right side of the equation | Signed 64-bit; 0 < c*c < n |
| `out` | `list[tuple[int, int]]` | None | Output pairs (x, y) | Any length, including 0; unsigned 64-bit entries |

- **Result:** `int`, no unit: the full solution count. `out` receives the prefix that fits, in increasing `y`. Each `(x, y)` has positive coordinates with no common factor above 1. The search stops at the denominator of the first positive Pell solution. Unused slots stay unchanged.

- **Errors:** `InvalidInputError` (`ValueError`): `n` or `c` violates the table. Correct that input. `NoValueError` (`ArithmeticError`): the first positive Pell solution exceeds unsigned 64-bit range, even with empty `out`. Use another `n`. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

pairs = [(0, 0)] * 2
print(rm.pell_general(13, -3, pairs), pairs)
```

```text
2 [(7, 2), (137, 38)]
```

- **Method:** It checks convergents through one or two square-root periods.

### `pell_general_next`

- **In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

- **Call:**

```text
pell_general_next(n: int, x: int, y: int) -> tuple[int, int]
pell_general_next_f32(n: int, x: int, y: int) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | None | Number in the generalized Pell equation | Nonsquare; 2 to 2^64 - 1 |
| `x` | `int` | None | Current first coordinate | 0 to 2^64 - 1 |
| `y` | `int` | None | Current second coordinate | 1 to 2^64 - 1 |

- **Result:** `tuple[int, int]`, no unit: the next `(x, y)` in this solution class. It keeps the value of `x*x - n*y*y`. The function does not check the input equation or common factors.

- **Errors:** `InvalidInputError` (`ValueError`): `n` is below 2 or a square, or `y` is 0. Correct those inputs. `NoValueError` (`ArithmeticError`): the first Pell solution or new pair exceeds unsigned 64-bit range. Use a smaller pair or another `n`. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pell_general_next(2, 1, 1))
```

```text
(7, 5)
```

- **Method:** It multiplies x + y times square root of n by the first positive Pell unit.

### `farey_neighbors`

- **In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

- **Call:**

```text
farey_neighbors(p: int, q: int, n: int) -> tuple[tuple[int, int], tuple[int, int]]
farey_neighbors_f32(p: int, q: int, n: int) -> tuple[tuple[int, int], tuple[int, int]]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | None | Numerator of the reduced fraction | abs(p) <= 2^31; no common factor with q |
| `q` | `int` | None | Denominator of the fraction | 1 to 2^31 |
| `n` | `int` | None | Largest neighbor denominator | q to 2^31 |

- **Result:** `tuple[tuple[int, int], tuple[int, int]]`, no unit: `((left_p, left_q), (right_p, right_q))`. These are the nearest fractions below and above `p / q` with denominators at most `n`.

- **Errors:** `InvalidInputError` (`ValueError`): `q` is zero, the fraction is not reduced, `p` is too large, or `n` is outside its limits. Reduce the fraction and correct the limits. `NoValueError` (`ArithmeticError`): a result is outside its integer range. Use smaller inputs. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.farey_neighbors(2, 5, 10))
```

```text
((3, 8), (3, 7))
```

- **Method:** It uses the extended Euclid algorithm and adds multiples of the input fraction.

### `simplest_between`

- **In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

- **Call:**

```text
simplest_between(p1: int, q1: int, p2: int, q2: int) -> tuple[int, int]
simplest_between_f32(p1: int, q1: int, p2: int, q2: int) -> tuple[int, int]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p1` | `int` | None | Lower numerator | abs(p1) <= 2^31 |
| `q1` | `int` | None | Lower denominator | 1 to 2^32 - 1 |
| `p2` | `int` | None | Upper numerator | abs(p2) <= 2^31; p1/q1 < p2/q2 |
| `q2` | `int` | None | Upper denominator | 1 to 2^32 - 1 |

- **Result:** `tuple[int, int]`, no unit: `(p, q)`, a reduced fraction strictly between the endpoints with the smallest denominator. If the interval holds integers, it chooses the integer nearest zero.

- **Errors:** `InvalidInputError` (`ValueError`): a denominator is zero, a numerator is too large, or the endpoints are not in increasing order. Correct those inputs. `NoValueError` (`ArithmeticError`): the result is outside its integer range. Use smaller endpoints. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.simplest_between(1, 3, 1, 2))
```

```text
(2, 5)
```

- **Method:** It uses continued-fraction steps on the open interval.

### `pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

- **Call:**

```text
pade(c: list[float], num: list[float], den: list[float], work: list[float]) -> None
pade_f32(c: list[float], num: list[float], den: list[float], work: list[float]) -> None
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `list[float]` | None | Series factors, lowest power first | At least L + M + 1 finite entries; extra entries ignored |
| `num` | `list[float]` | None | Output top polynomial factors | L + 1 entries; L >= 0 |
| `den` | `list[float]` | None | Output bottom polynomial factors | M + 1 entries; M >= 0 |
| `work` | `list[float]` | None | Scratch list; contents have no result meaning | At least M * (M + 1) entries |

- **Result:** `None`, no unit. `num` and `den` receive factors in increasing powers. `den[0]` is 1. Give series factors, not derivatives.

- **Errors:** `InvalidInputError` (`ValueError`): an output is empty, used `c` entries are missing or not finite, or `work` is too short. Correct the lists. `NoValueError` (`ArithmeticError`): the equations have no unique answer or output is not finite. Change the degrees or scale the series. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

num, den = [0.0] * 2, [0.0] * 2
rm.pade([1.0, 1.0, 0.5], num, den, [0.0] * 2)
print(num, den)
```

```text
[1.0, 0.5] [1.0, -0.5]
```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `pade_eval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

- **Call:**

```text
pade_eval(num: list[float], den: list[float], x: float) -> float
pade_eval_f32(num: list[float], den: list[float], x: float) -> float
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `num` | `list[float]` | None | Top polynomial factors, lowest power first | Nonempty; all finite |
| `den` | `list[float]` | None | Bottom polynomial factors, lowest power first | Nonempty; all finite |
| `x` | `float` | None | Point to evaluate | Finite |

- **Result:** `float`, no unit: the top polynomial divided by the bottom polynomial at `x`.

- **Errors:** `InvalidInputError` (`ValueError`): `num` or `den` is empty or not finite, or `x` is not finite. Correct those inputs. `NoValueError` (`ArithmeticError`): the bottom polynomial is zero at `x`, or the result is not finite. Use another point or rescale the polynomials. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pade_eval([1.0, 0.5], [1.0, -0.5], 0.5))
```

```text
1.6666666666666667
```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `series_reciprocal`

- **In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

- **Call:**

```text
series_reciprocal(f: list[float], out: list[float]) -> None
series_reciprocal_f32(f: list[float], out: list[float]) -> None
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `list[float]` | None | Series factors, lowest power first | At least len(out) finite entries; f[0] != 0 |
| `out` | `list[float]` | None | Output series factors | 1 to 32 entries |

- **Result:** `None`, no unit. `out` holds the new series factors in increasing powers. Extra input entries are ignored.

- **Errors:** `InvalidInputError` (`ValueError`): `out` has an invalid length, `f` is too short or a used value is not finite or the first factor violates the table. Correct those inputs. `NoValueError` (`ArithmeticError`): output is not finite. Rescale the series or reduce its length. Output can be partial on failure. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

out = [0.0] * 3
rm.series_reciprocal([1.0, -1.0, 0.0], out)
print(out)
```

```text
[1.0, 1.0, 1.0]
```

- **Method:** It uses the recurrence for the product of two series to equal 1.

### `series_exp`

- **In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

- **Call:**

```text
series_exp(f: list[float], out: list[float]) -> None
series_exp_f32(f: list[float], out: list[float]) -> None
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `list[float]` | None | Series factors, lowest power first | At least len(out) finite entries; No extra restriction on f[0] |
| `out` | `list[float]` | None | Output series factors | 1 to 32 entries |

- **Result:** `None`, no unit. `out` holds the new series factors in increasing powers. Extra input entries are ignored.

- **Errors:** `InvalidInputError` (`ValueError`): `out` has an invalid length, `f` is too short or a used value is not finite. Correct those inputs. `NoValueError` (`ArithmeticError`): output is not finite. Rescale the series or reduce its length. Output can be partial on failure. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

out = [0.0] * 3
rm.series_exp([0.0, 1.0, 0.0], out)
print(out)
```

```text
[1.0, 1.0, 0.5]
```

- **Method:** It uses the coefficient recurrence from the derivative of exp(f).

### `series_log`

- **In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

- **Call:**

```text
series_log(f: list[float], out: list[float]) -> None
series_log_f32(f: list[float], out: list[float]) -> None
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `list[float]` | None | Series factors, lowest power first | At least len(out) finite entries; f[0] > 0 |
| `out` | `list[float]` | None | Output series factors | 1 to 32 entries |

- **Result:** `None`, no unit. `out` holds the new series factors in increasing powers. Extra input entries are ignored.

- **Errors:** `InvalidInputError` (`ValueError`): `out` has an invalid length, `f` is too short or a used value is not finite or the first factor violates the table. Correct those inputs. `NoValueError` (`ArithmeticError`): output is not finite. Rescale the series or reduce its length. Output can be partial on failure. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

out = [0.0] * 3
rm.series_log([1.0, 1.0, 0.0], out)
print(out)
```

```text
[0.0, 1.0, -0.5]
```

- **Method:** It uses the coefficient recurrence from the derivative f prime divided by f.

### `pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

- **Call:**

```text
pslq(x: Sequence[float], max_coeff: int, max_iter: int, rel: list[int]) -> int
pslq_f32(x: Sequence[float], max_coeff: int, max_iter: int, rel: list[int]) -> int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | None | Numbers to combine | 2 to 8 finite entries |
| `max_coeff` | `int` | None | Largest factor magnitude | 1 to 2^63 - 1 |
| `max_iter` | `int` | None | Maximum search steps | 0 to 2^32 - 1 |
| `rel` | `list[int]` | None | Output integer factors | Same length as x |

- **Result:** `int`, no unit: the number of search steps. `rel` holds factors whose products with `x` sum to approximately zero. The first nonzero factor is positive. The relative search tolerance is `2^-39` in f64 and `2^-17` in f32.

- **Errors:** `InvalidInputError` (`ValueError`): the input count, finite values, factor limit or output length violates the table. Correct that input. `NoValueError` (`ArithmeticError`): no relation is found within the step, factor or norm bound, or arithmetic overflows. Increase search limits or use more accurate inputs. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

rel = [0] * 3
steps = rm.pslq([1.0, 2.0, 3.0], 10, 100, rel)
print(steps, rel)
```

```text
2 [3, 0, -1]
```

- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### `find_poly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

- **Call:**

```text
find_poly(x: float, max_coeff: int, max_iter: int, coeffs: list[int]) -> None
find_poly_f32(x: float, max_coeff: int, max_iter: int, coeffs: list[int]) -> None
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | None | Possible root | Finite; its computed powers must be finite |
| `max_coeff` | `int` | None | Largest factor magnitude | 1 to 2^63 - 1 |
| `max_iter` | `int` | None | Maximum search steps | 0 to 2^32 - 1 |
| `coeffs` | `list[int]` | None | Output polynomial factors | 2 to 8 entries; degree is len(coeffs) - 1 |

- **Result:** `None`, no unit. `coeffs` holds factors in increasing powers. Their sum with the powers of `x` is approximately zero. The last nonzero factor is positive.

- **Errors:** `InvalidInputError` (`ValueError`): `x` or a computed power is not finite, or the list length or factor limit is invalid. Correct that input. `NoValueError` (`ArithmeticError`): PSLQ finds no relation within its bounds or arithmetic overflows. Increase search limits or use more accurate inputs. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import math

import pyrmathexpmath as rm

coeffs = [0] * 3
rm.find_poly(math.sqrt(2), 10, 100, coeffs)
print(coeffs)
```

```text
[-2, 0, 1]
```

- **Method:** It runs PSLQ on the powers of `x`.

### `identify_linear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

- **Call:**

```text
identify_linear(x: float, basis: Sequence[float], max_coeff: int, max_iter: int, coeffs: list[int]) -> None
identify_linear_f32(x: float, basis: Sequence[float], max_coeff: int, max_iter: int, coeffs: list[int]) -> None
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | None | Number to recognize | Finite |
| `basis` | `Sequence[float]` | None | Known numbers; include 1.0 for a constant term | 1 to 7 finite entries |
| `max_coeff` | `int` | None | Largest factor magnitude | 1 to 2^63 - 1 |
| `max_iter` | `int` | None | Maximum search steps | 0 to 2^32 - 1 |
| `coeffs` | `list[int]` | None | Output factors: x first, then each basis entry | len(basis) + 1 entries |

- **Result:** `None`, no unit. `coeffs[0] * x + sum(coeffs[i+1] * basis[i])` is approximately zero. `coeffs[0]` is positive. The function does not add 1 to your basis.

- **Errors:** `InvalidInputError` (`ValueError`): `x` or a basis entry is not finite, or a length or factor limit is invalid. Correct that input. `NoValueError` (`ArithmeticError`): no relation is found within the bounds, the relation does not use `x`, or arithmetic overflows. Change the basis or increase search limits. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import math

import pyrmathexpmath as rm

coeffs = [0] * 3
rm.identify_linear(0.5 + 2 * math.pi, [1.0, math.pi], 10, 100, coeffs)
print(coeffs)
```

```text
[2, -1, -4]
```

- **Method:** It runs PSLQ on x followed by the caller-supplied basis entries.

### `lll_reduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

- **Call:**

```text
lll_reduce(basis: list[int], dim: int) -> int
lll_reduce_f32(basis: list[int], dim: int) -> int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `basis` | `list[int]` | None | Vectors stored one row after another | 1 to 8 independent rows; abs(entry) <= 2^20 |
| `dim` | `int` | None | Entries per vector | 1 to 8; divides len(basis) |

- **Result:** `int`, no unit: the number of swaps. `basis` receives the shorter vectors and spans the same lattice.

- **Errors:** `InvalidInputError` (`ValueError`): `dim`, the shape or an entry violates the table. Correct the shape or entries. `NoValueError` (`ArithmeticError`): the vectors are dependent at the numerical threshold or an integer overflows. Use independent, smaller vectors. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

basis = [1, 0, 5, 1]
print(rm.lll_reduce(basis, 2), basis)
```

```text
0 [1, 0, 0, 1]
```

- **Method:** It uses LLL with delta = 3/4, checked integer updates and f64 Gram-Schmidt steps.

### `hermite_normal_form`

- **In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

- **Call:**

```text
hermite_normal_form(a: list[int], cols: int) -> int
hermite_normal_form_f32(a: list[int], cols: int) -> int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `list[int]` | None | Matrix stored one row after another | 1 to 8 rows; abs(entry) <= 2^20 |
| `cols` | `int` | None | Number of columns | 1 to 8; divides len(a) |

- **Result:** `int`, no unit: the rank, or number of independent rows. `a` receives the Hermite row form. Nonzero rows come first. Each leading nonzero entry is positive. Entries above it range from 0 up to that entry, excluding it.

- **Errors:** `InvalidInputError` (`ValueError`): the shape, column count or an entry violates the table. Correct that input. `NoValueError` (`ArithmeticError`): an integer step overflows signed 64-bit range. Use smaller entries. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

a = [2, 4, 4, -6]
print(rm.hermite_normal_form(a, 2), a)
```

```text
2 [2, 4, 0, 14]
```

- **Method:** It uses Euclid row steps, positive leading entries and reduction of the rows above them.

### `smith_normal_form`

- **In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

- **Call:**

```text
smith_normal_form(a: list[int], cols: int, diag: list[int]) -> int
smith_normal_form_f32(a: list[int], cols: int, diag: list[int]) -> int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `list[int]` | None | Matrix stored one row after another | 1 to 8 rows; abs(entry) <= 2^20 |
| `cols` | `int` | None | Number of columns | 1 to 8; divides len(a) |
| `diag` | `list[int]` | None | Output diagonal factors | At least min(rows, cols) entries |

- **Result:** `int`, no unit: the rank. `diag` receives positive factors through the rank, followed by zeros through `min(rows, cols)`. Each positive factor divides the next one. Extra slots stay unchanged. `a` is scratch space and is overwritten.

- **Errors:** `InvalidInputError` (`ValueError`): the shape, column count or an entry violates the table. Correct that input. `NoValueError` (`ArithmeticError`): an integer step overflows signed 64-bit range. Use smaller entries. `InvalidInputError` (`ValueError`): `diag` is too short. Supply the required entries. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

a, diag = [2, 4, 4, -6], [0] * 2
print(rm.smith_normal_form(a, 2, diag), diag)
```

```text
2 [2, 14]
```

- **Method:** It uses Euclid steps on rows and columns to build the Smith diagonal.

### `integer_kernel`

- **In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

- **Call:**

```text
integer_kernel(a: list[int], cols: int, kernel: list[int]) -> int
integer_kernel_f32(a: list[int], cols: int, kernel: list[int]) -> int
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `list[int]` | None | Matrix stored one row after another | At least 1 row; rows + cols <= 8; abs(entry) <= 2^20 |
| `cols` | `int` | None | Number of columns | At least 1; divides len(a) |
| `kernel` | `list[int]` | None | Output vectors stored one row after another | At least cols * cols entries |

- **Result:** `int`, no unit: the number `d` of independent output vectors. The first `d * cols` entries of `kernel` give vectors `v` with `A v = 0`. Remaining entries are zero. `a` stays unchanged.

- **Errors:** `InvalidInputError` (`ValueError`): the matrix shape, entries or output length violates the table. Correct those inputs. `NoValueError` (`ArithmeticError`): an integer step overflows signed 64-bit range. Use smaller entries. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

kernel = [0] * 4
print(rm.integer_kernel([2, 3], 2, kernel), kernel)
```

```text
1 [3, -2, 0, 0]
```

- **Method:** It uses the Hermite form of the transposed matrix beside an identity matrix.

### `solve_integer`

- **In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

- **Call:**

```text
solve_integer(a: list[int], cols: int, b: list[int], x: list[int]) -> None
solve_integer_f32(a: list[int], cols: int, b: list[int], x: list[int]) -> None
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `list[int]` | None | Matrix stored one row after another | At least 1 row; rows + cols <= 8; abs(entry) <= 2^20 |
| `cols` | `int` | None | Number of columns | At least 1; divides len(a) |
| `b` | `list[int]` | None | Right side of A x = b | One entry per row; abs(entry) <= 2^20 |
| `x` | `list[int]` | None | Output solution vector | At least cols entries |

- **Result:** `None`, no unit. The first `cols` entries of `x` give one integer solution of `A x = b`. Remaining entries are zero. `a` and `b` stay unchanged.

- **Errors:** `InvalidInputError` (`ValueError`): a shape, input entry or output length violates the table. Correct those inputs. `NoValueError` (`ArithmeticError`): no integer solution exists or an integer step overflows. Check that the equation has an integer solution, or use smaller entries. See [Errors](#errors) for `OverflowError`, `TypeError` and unexpected failures.

- **Example:**

```python
import pyrmathexpmath as rm

x = [0] * 2
rm.solve_integer([2, 3], 2, [1], x)
print(x)
```

```text
[2, -1]
```

- **Method:** It uses Hermite form and checked substitution, with free coordinates set to zero.

## Errors

A failed calculation raises a subclass of `ExpmathError` (`Exception`).

| Exception | Built-in base | Cause and action |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An argument is invalid. Correct the named input. |
| `NoValueError` | `ArithmeticError` | No result exists within the method or number limits. Check the equation, scale or search bounds. |
| `PanicError` | `ArithmeticError` | An unexpected internal failure occurred. Report the call on the issues page. |
| `NullPointerError` | `ValueError` | An internal argument was missing. Report the call on the issues page. |
| `UnknownError` | `Exception` | An unrecognized failure occurred. Report the call on the issues page. |
| `OverflowError` | `ArithmeticError` | A Python integer does not fit its parameter type. Use an integer within range. |
| `TypeError` | `Exception` | A Python type or call argument is wrong. Follow the signature. |
| `LibraryNotFoundError` | `OSError` | The package cannot load. Reinstall a wheel for your platform or use the Python guide. |

Only `ExpmathError` and its subclasses have the calculation error attributes below.
An output list can hold partial results after a failed call. Use it only after success.

```python
import pyrmathexpmath as rm

try:
    rm.pell(4)
except rm.ExpmathError as error:
    print(error.status, error.kind, error.kind_name)
    print(error.name, error.reason, error.position)
    print(error.expected, error.found, error.index)
    print(error.expected_value, error.found_value)
```

```text
257 1 invalid_input
n must not be a perfect square 0
None None None
None None
```

| Attribute | Meaning |
| --- | --- |
| `status` | Integer failure code. |
| `kind`, `kind_name` | Integer error category and its name. |
| `name` | Input or field to correct. |
| `reason` | Explanation of the failure. |
| `position` | Zero-based argument position, or `None` when absent. |
| `expected`, `found`, `index` | Optional integer details; currently `None`. |
| `expected_value`, `found_value` | Optional number details; currently `None`. |

## Number types

- Float arguments are Python `float` values. The usual names calculate in f64, with about 15 decimal digits.
- The `_f32` names round float inputs and results to f32, with about 7 decimal digits. They still return Python `float` values.
- Integer arguments and results are Python `int` values. The package never narrows an integer silently.
- Signed 64-bit integers range from `-2^63` to `2^63 - 1`. Unsigned 64-bit integers range from 0 to `2^64 - 1`.
- Integer lists use signed 64-bit entries, except `sqrt_cf` terms and `pell_general` pairs, which use unsigned 64-bit entries.
- Counts use nonnegative integers. Search step limits and `k` fit unsigned 32-bit integers.
- `NaN` means a value that is not a number. Finite values exclude `NaN` and positive or negative infinity.
- Powers in this text use mathematical notation. In Python code, write `2**31`, not `2^31`.

## Accuracy

The validation report records more than 1,000 checked values for each of f64 and f32.
The checks compare results with exact Python arithmetic or mpmath at 60 digits,
with independent calculations, and with numpy or scipy at float64.
Integer results are exact within the stated ranges.
Each float check has its own bound based on machine spacing and the size of the result.
Machine spacing, called `eps`, is `2^-52` for f64 and `2^-23` for f32.
The scale is the reference result size, or the largest reference factor in a polynomial list.
The largest recorded error is in `pade`: about 1,399 times `eps * scale` in f64,
and about 158.5 times `eps * scale` in f32.
These are measured errors for the checked cases, not a bound for every input.
PSLQ and recognition results are candidates at the input precision. They are not proofs.
Read the [validation report](https://github.com/ricemath/ricemath-expmath/blob/main/docs/validation-report.json) for the numbers.

## Release notes

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-11)

- First Python release on PyPI. Install it with `pip install pyrmathexpmath`.
- The package provides a checked example in the Python guide.

Read the [full changelog](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

## Help

Report a problem or ask for help on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).
The [Python guide](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python.md) gives technical setup details.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
