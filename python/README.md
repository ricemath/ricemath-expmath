# pyrmathexpmath

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

This is the Python package of the library. It works with Python 3.11 or later. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathexpmath
```

- Python 3.11 or later is required.
- The wheel is one file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- The package has no dependency.

Import the package like this:

```python
import pyrmathexpmath as rm
```

Read the [install guide](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-notes.md).

## Quick start

This program gets a result. It finds the best fraction for pi with a denominator of at most 113:

```python
import math

import pyrmathexpmath as rm

print(rm.best_rational(math.pi, 113))
```

The program prints:

```text
(355, 113)
```

This program shows an error. 9 is a perfect square, so `pell` cannot solve the equation:

```python
import pyrmathexpmath as rm

try:
    rm.pell(9)
except rm.InvalidInputError as error:
    print(error)
```

The program prints:

```text
invalid_input: n: must not be a perfect square
```

## Functions

Each function has an `_f32` form with the same arguments. It rounds in f32 (about 7 digits). The plain form works in f64 (about 15 digits). An output list is a list that the call fills in place. A scalar output is returned: one value, or a tuple when there are two or more.

Not in this language: constant, constant_dd

The package does not have the constant functions of the Rust library.

**Continued fractions:** [`cf_terms`](#cf_terms), [`convergents`](#convergents), [`cf_value`](#cf_value), [`sqrt_cf`](#sqrt_cf), [`quadratic_cf`](#quadratic_cf)

**Rational approximation:** [`best_rational`](#best_rational), [`rational_within`](#rational_within), [`simplest_between`](#simplest_between), [`farey_neighbors`](#farey_neighbors)

**Pell equations:** [`pell`](#pell), [`pell_negative`](#pell_negative), [`pell_nth`](#pell_nth), [`pell_general`](#pell_general), [`pell_general_next`](#pell_general_next)

**Padé approximants and series:** [`pade`](#pade), [`pade_eval`](#pade_eval), [`series_reciprocal`](#series_reciprocal), [`series_exp`](#series_exp), [`series_log`](#series_log)

**Integer relations and recognition:** [`pslq`](#pslq), [`find_poly`](#find_poly), [`identify_linear`](#identify_linear)

**Integer lattices and matrices:** [`lll_reduce`](#lll_reduce), [`hermite_normal_form`](#hermite_normal_form), [`smith_normal_form`](#smith_normal_form), [`integer_kernel`](#integer_kernel), [`solve_integer`](#solve_integer)

### `cf_terms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:** `cf_terms(x: float, terms: list[int]) -> tuple[int, bool]`. The `_f32` form is `cf_terms_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | number to expand | finite; 0, or size from 2^-62 up to (not including) 2^62 |
  | `terms` | `list[int]` | none | list that the call fills in place | at least 1 entry |

- **Result:** A tuple `(count, complete)`: `count` is the number of terms written (int). `complete` is `True` when the list holds the whole expansion, and `False` when the list was too short.
- **Errors:** `InvalidInputError` (also a `ValueError`): `x` is not finite, `terms` is empty, or `x` is outside the size limit. Give a finite `x` of allowed size and a non-empty list. `NoValueError` (also an `ArithmeticError`): a term does not fit in a 64-bit integer.
- **Example:**

```python
import pyrmathexpmath as rm

terms = [0] * 6
print(rm.cf_terms(0.75, terms), terms)
```

The program prints:

```text
(3, True) [0, 1, 3, 0, 0, 0]
```

- **Method:** It takes the exact binary fraction of `x` and applies Euclid division steps with 128-bit integers.

### `convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:** `convergents(terms: list[int], p: list[int], q: list[int]) -> None`. The `_f32` form is `convergents_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `list[int]` | none | continued-fraction terms | at least 1 entry; after the first, each term is 1 or more |
  | `p` | `list[int]` | none | list for the numerators | one entry for each term |
  | `q` | `list[int]` | none | list for the denominators | one entry for each term |

- **Result:** Nothing (`None`). The lists `p` and `q` hold the fractions p/q, one for each term.
- **Errors:** `InvalidInputError` (also a `ValueError`): `terms` is empty, a term after the first is below 1, or `p` or `q` has the wrong length. Correct the lists. `NoValueError` (also an `ArithmeticError`): a number does not fit in a 64-bit integer.
- **Example:**

```python
import pyrmathexpmath as rm

p = [0] * 4
q = [0] * 4
rm.convergents([3, 7, 15, 1], p, q)
print(p, q)
```

The program prints:

```text
[3, 22, 333, 355] [1, 7, 106, 113]
```

- **Method:** Each new numerator and denominator is the term times the last one, plus the one before.

### `cf_value`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:** `cf_value(terms: list[int]) -> float`. The `_f32` form is `cf_value_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `list[int]` | none | continued-fraction terms | at least 1 entry; after the first, each term is 1 or more |

- **Result:** A `float`: the number that the terms stand for (no unit).
- **Errors:** `InvalidInputError` (also a `ValueError`): `terms` is empty or a term after the first is below 1. `NoValueError` (also an `ArithmeticError`): the value is not finite.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.cf_value([3, 7, 15, 1]))
```

The program prints:

```text
3.1415929203539825
```

- **Method:** It works from the last term back to the first, with one division for each term.

### `sqrt_cf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:** `sqrt_cf(n: int, terms: list[int]) -> tuple[int, int]`. The `_f32` form is `sqrt_cf_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the whole number | 0 to 2^64 minus 1 |
  | `terms` | `list[int]` | none | list that the call fills with the repeating terms | may be empty or short |

- **Result:** A tuple `(first, period)`: the first term and the length of the repeating part. A perfect square gives period 0 and leaves `terms` as it was. The call writes at most one full period.
- **Errors:** None. A short `terms` list only means that some terms are not written.
- **Example:**

```python
import pyrmathexpmath as rm

terms = [0] * 4
print(rm.sqrt_cf(7, terms), terms)
```

The program prints:

```text
(2, 4) [1, 1, 1, 4]
```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `quadratic_cf`

- **In plain words:** Gives the continued fraction of a number of the form (p + √d) / q, such as the golden ratio (1 + √5) / 2. The terms repeat after a while. Use it when you need the exact terms of a quadratic number.
- **Call:** `quadratic_cf(p: int, q: int, d: int, terms: list[int]) -> tuple[int, int]`. The `_f32` form is `quadratic_cf_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `int` | none | whole part of the top of (p + √d) / q | size up to 2^20 |
  | `q` | `int` | none | bottom of (p + √d) / q | not 0; size up to 2^20; q must divide d − p² |
  | `d` | `int` | none | number under the square root | not a perfect square; up to 2^40 |
  | `terms` | `list[int]` | none | list that the call fills in place |  |

- **Result:** A tuple `(pre, period)`: the count of terms before the repeating part, and the length of the repeating part. `terms` holds the terms.
- **Errors:** `InvalidInputError` (also a `ValueError`): `d` is a perfect square or too large, `q` is 0 or does not divide d − p², or a value is over its limit. Change the inputs to meet the limits.
- **Example:**

```python
import pyrmathexpmath as rm

terms = [0] * 4
print(rm.quadratic_cf(1, 2, 5, terms), terms)
```

The program prints:

```text
(0, 1) [1, 0, 0, 0]
```

- **Method:** It runs the exact complete-quotient steps with 128-bit integers and finds the repeat with cycle detection.

### `best_rational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:** `best_rational(x: float, max_den: int) -> tuple[int, int]`. The `_f32` form is `best_rational_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | number to approximate | finite; 0, or size from 2^-30 up to (not including) 2^30 |
  | `max_den` | `int` | none | largest denominator allowed | 1 up to 2^31 |

- **Result:** A tuple `(numerator, denominator)` of integers.
- **Errors:** `InvalidInputError` (also a `ValueError`): `x` is not finite, `max_den` is outside 1 to 2^31, or `x` is outside the size limit. Correct the value.
- **Example:**

```python
import math

import pyrmathexpmath as rm

print(rm.best_rational(math.pi, 100))
```

The program prints:

```text
(311, 99)
```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and picks the closest.

### `rational_within`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:** `rational_within(x: float, tol: float) -> tuple[int, int]`. The `_f32` form is `rational_within_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | number to approximate | finite; 0, or size from 2^-30 up to (not including) 2^30 |
  | `tol` | `float` | same as x | largest error that you accept | finite; 2^-30 to 2^30 |

- **Result:** A tuple `(numerator, denominator)` of integers.
- **Errors:** `InvalidInputError` (also a `ValueError`): `x` or `tol` is not finite, `tol` is outside 2^-30 to 2^30, or `x` is outside the size limit. Correct the value.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.rational_within(0.333, 0.01))
```

The program prints:

```text
(1, 3)
```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with continued-fraction steps.

### `simplest_between`

- **In plain words:** Finds the simplest fraction that lies strictly between two fractions. Use it when you need the fraction with the smallest bottom number in a range.
- **Call:** `simplest_between(p1: int, q1: int, p2: int, q2: int) -> tuple[int, int]`. The `_f32` form is `simplest_between_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1, q1` | `int, int` | none | lower end p1/q1 of the range | size up to 2^31; q1 above 0 |
  | `p2, q2` | `int, int` | none | upper end p2/q2 of the range | size up to 2^31; q2 above 0; the upper end is above the lower end |

- **Result:** A tuple `(numerator, denominator)`: the fraction with the smallest denominator strictly between the two ends.
- **Errors:** `InvalidInputError` (also a `ValueError`): an end is over its limit, or the ends are not in order. Give the lower end first.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.simplest_between(1, 3, 1, 2))
```

The program prints:

```text
(2, 5)
```

- **Method:** It reduces the interval with integer parts and reciprocal steps.

### `farey_neighbors`

- **In plain words:** Finds the two fractions that are next to a fraction in the Farey list. The Farey list holds all fractions up to a largest bottom number, in order. Use it to see the nearest simple fractions on each side.
- **Call:** `farey_neighbors(p: int, q: int, n: int) -> tuple[tuple[int, int], tuple[int, int]]`. The `_f32` form is `farey_neighbors_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p, q` | `int, int` | none | the fraction p/q, in lowest terms | size of p up to 2^31; q up to n |
  | `n` | `int` | none | largest denominator | up to 2^31 |

- **Result:** A pair of fractions `((p_left, q_left), (p_right, q_right))`: the neighbor below and the neighbor above p/q among all fractions with denominator up to `n`.
- **Errors:** `InvalidInputError` (also a `ValueError`): p/q is not in lowest terms, or a value is over its limit. Reduce the fraction and meet the limits.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.farey_neighbors(1, 2, 5))
```

The program prints:

```text
((2, 5), (3, 5))
```

- **Method:** It uses the extended Euclid method to find neighbors with determinant 1.

### `pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:** `pell(n: int) -> tuple[int, int]`. The `_f32` form is `pell_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number in the equation | 0 to 2^64 minus 1; not a perfect square |

- **Result:** A tuple `(x, y)`: the smallest solution with y above 0.
- **Errors:** `InvalidInputError` (also a `ValueError`): `n` is a perfect square (this includes 0 and 1). Give another `n`. `NoValueError` (also an `ArithmeticError`): x or y does not fit in a 64-bit integer.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pell(61))
```

The program prints:

```text
(1766319049, 226153980)
```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `pell_negative`

- **In plain words:** Solves the Pell equation with minus 1: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to −1. Some n have no answer.
- **Call:** `pell_negative(n: int) -> tuple[int, int]`. The `_f32` form is `pell_negative_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number in the equation x² − n·y² = −1 | 0 to 2^64 minus 1; not a perfect square |

- **Result:** A tuple `(x, y)`: the smallest solution of x² − n·y² = −1.
- **Errors:** `InvalidInputError` (also a `ValueError`): `n` is a perfect square. `NoValueError` (also an `ArithmeticError`): the equation has no solution (the period of the square root is even), or a number does not fit in 64 bits.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pell_negative(13))
```

The program prints:

```text
(18, 5)
```

- **Method:** It takes the convergent before the last term of an odd period of the continued fraction of the square root.

### `pell_nth`

- **In plain words:** Gives the k-th solution of the Pell equation x times x minus n times y times y equal to 1. Use it to get larger solutions in order.
- **Call:** `pell_nth(n: int, k: int) -> tuple[int, int]`. The `_f32` form is `pell_nth_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number in the equation x² − n·y² = 1 | not a perfect square |
  | `k` | `int` | none | which solution to give; 1 is the smallest | 1 or more |

- **Result:** A tuple `(x, y)`: the k-th positive solution.
- **Errors:** `InvalidInputError` (also a `ValueError`): `n` is a perfect square or `k` is 0. `NoValueError` (also an `ArithmeticError`): the answer does not fit in 64 bits. Use a smaller `k`.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pell_nth(7, 2))
```

The program prints:

```text
(127, 48)
```

- **Method:** It multiplies the smallest solution by itself `k` times in the quadratic ring, with checked arithmetic.

### `pell_general`

- **In plain words:** Solves x times x minus n times y times y equal to c for a small c. It gives the basic solutions. Use `pell_general_next` to get the next ones.
- **Call:** `pell_general(n: int, c: int, out: list[tuple[int, int]]) -> int`. The `_f32` form is `pell_general_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number in the equation x² − n·y² = c | 2 or more; not a perfect square |
  | `c` | `int` | none | the right side | not 0; c² below n |
  | `out` | `list[tuple[int, int]]` | none | list that the call fills with pairs (x, y) | may be short |

- **Result:** An `int`: the full count of basic solutions. `out` holds as many pairs as it has room for.
- **Errors:** `InvalidInputError` (also a `ValueError`): `n` is a perfect square or below 2, or `c` is 0 or has c² not below `n`. `NoValueError` (also an `ArithmeticError`): a number does not fit in 64 bits.
- **Example:**

```python
import pyrmathexpmath as rm

out = [(0, 0)] * 4
print(rm.pell_general(7, 2, out), out)
```

The program prints:

```text
1 [(3, 1), (0, 0), (0, 0), (0, 0)]
```

- **Method:** It checks the convergents of the square root of `n` through one or two periods and keeps the exact solutions.

### `pell_general_next`

- **In plain words:** Takes one solution of x times x minus n times y times y equal to c and gives the next one with the same c.
- **Call:** `pell_general_next(n: int, x: int, y: int) -> tuple[int, int]`. The `_f32` form is `pell_general_next_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number in the equation | not a perfect square |
  | `x, y` | `int, int` | none | a known solution | y above 0 |

- **Result:** A tuple `(x, y)`: the next solution of the same class.
- **Errors:** `InvalidInputError` (also a `ValueError`): `n` is a perfect square or `y` is not above 0. `NoValueError` (also an `ArithmeticError`): the answer does not fit in 64 bits.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pell_general_next(7, 3, 1))
```

The program prints:

```text
(45, 17)
```

- **Method:** It multiplies the solution by the smallest solution of the Pell equation.

### `pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:** `pade(c: list[float], num: list[float], den: list[float], work: list[float]) -> None`. The `_f32` form is `pade_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `list[float]` | none | series factors, lowest power first | at least L + M + 1 finite entries |
  | `num` | `list[float]` | none | list for the top polynomial; length is L + 1 | not empty |
  | `den` | `list[float]` | none | list for the bottom polynomial; length is M + 1 | not empty |
  | `work` | `list[float]` | none | scratch list | at least M × (M + 1) entries |

- **Result:** Nothing (`None`). `num` and `den` hold the factors, lowest power first. The first entry of `den` is 1.
- **Errors:** `InvalidInputError` (also a `ValueError`): `num` or `den` is empty, `c` is too short or not finite, or `work` is too short. `NoValueError` (also an `ArithmeticError`): the equations have no single answer, or an answer is not finite.
- **Example:**

```python
import pyrmathexpmath as rm

num = [0.0] * 2
den = [0.0] * 2
rm.pade([1.0, 1.0, 0.5, 1 / 6, 1 / 24], num, den, [0.0] * 9)
print(num, den)
```

The program prints:

```text
[1.0, 0.5] [1.0, -0.5]
```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `pade_eval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:** `pade_eval(num: list[float], den: list[float], x: float) -> float`. The `_f32` form is `pade_eval_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `num` | `list[float]` | none | top polynomial factors, lowest power first | finite; not empty |
  | `den` | `list[float]` | none | bottom polynomial factors, lowest power first | finite; not empty |
  | `x` | `float` | none | the point | finite |

- **Result:** A `float`: the top divided by the bottom at `x`.
- **Errors:** `InvalidInputError` (also a `ValueError`): a list is empty, or a value is not finite. `NoValueError` (also an `ArithmeticError`): the bottom is zero at `x`, or the result is not finite.
- **Example:**

```python
import pyrmathexpmath as rm

print(rm.pade_eval([1.0, 0.5], [1.0, -0.5], 1.0))
```

The program prints:

```text
3.0
```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `series_reciprocal`

- **In plain words:** Gives the first factors of 1 divided by a power series. Use it to turn a sum of powers into its inverse.
- **Call:** `series_reciprocal(f: list[float], out: list[float]) -> None`. The `_f32` form is `series_reciprocal_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `list[float]` | none | series factors, lowest power first | finite; first entry not 0 |
  | `out` | `list[float]` | none | list for the result | 1 to 32 entries |

- **Result:** Nothing (`None`). `out` holds the first factors of 1/f.
- **Errors:** `InvalidInputError` (also a `ValueError`): `out` has a bad length, `f` is too short or not finite, or `f[0]` is 0. `NoValueError` (also an `ArithmeticError`): an answer is not finite.
- **Example:**

```python
import pyrmathexpmath as rm

out = [0.0] * 4
rm.series_reciprocal([1.0, -1.0, 0.0, 0.0], out)
print(out)
```

The program prints:

```text
[1.0, 1.0, 1.0, 1.0]
```

- **Method:** Each new factor comes from the sum of the earlier ones, divided by `f[0]`.

### `series_exp`

- **In plain words:** Gives the first factors of e raised to a power series. Use it to get the series of an exponential.
- **Call:** `series_exp(f: list[float], out: list[float]) -> None`. The `_f32` form is `series_exp_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `list[float]` | none | series factors, lowest power first | finite |
  | `out` | `list[float]` | none | list for the result | 1 to 32 entries |

- **Result:** Nothing (`None`). `out` holds the first factors of exp(f).
- **Errors:** `InvalidInputError` (also a `ValueError`): `out` has a bad length, or `f` is too short or not finite. `NoValueError` (also an `ArithmeticError`): an answer is not finite.
- **Example:**

```python
import pyrmathexpmath as rm

out = [0.0] * 4
rm.series_exp([0.0, 1.0, 0.0, 0.0], out)
print(out)
```

The program prints:

```text
[1.0, 1.0, 0.5, 0.16666666666666666]
```

- **Method:** It uses the rule that the derivative of exp(f) is f' times exp(f).

### `series_log`

- **In plain words:** Gives the first factors of the natural logarithm of a power series. Use it to get the series of a logarithm.
- **Call:** `series_log(f: list[float], out: list[float]) -> None`. The `_f32` form is `series_log_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `list[float]` | none | series factors, lowest power first | finite; first entry above 0 |
  | `out` | `list[float]` | none | list for the result | 1 to 32 entries |

- **Result:** Nothing (`None`). `out` holds the first factors of ln(f).
- **Errors:** `InvalidInputError` (also a `ValueError`): `out` has a bad length, `f` is too short or not finite, or `f[0]` is not above 0. `NoValueError` (also an `ArithmeticError`): an answer is not finite.
- **Example:**

```python
import pyrmathexpmath as rm

out = [0.0] * 4
rm.series_log([1.0, 1.0, 0.0, 0.0], out)
print(out)
```

The program prints:

```text
[0.0, 1.0, -0.5, 0.3333333333333333]
```

- **Method:** It uses the rule that f times the derivative of ln(f) is f'.

### `pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:** `pslq(x: Sequence[float], max_coeff: int, max_iter: int, rel: list[int]) -> int`. The `_f32` form is `pslq_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | none | the numbers | 2 to 8 finite values |
  | `max_coeff` | `int` | none | largest factor that you accept | 1 or more |
  | `max_iter` | `int` | none | most steps that the search may take | whole number |
  | `rel` | `list[int]` | none | list for the answer | one entry for each number in `x` |

- **Result:** An `int`: the count of steps that the search took. `rel` holds the whole-number factors. A result is a strong hint, not a proof.
- **Errors:** `InvalidInputError` (also a `ValueError`): `x` has fewer than 2 or more than 8 entries or a value that is not finite, `rel` has the wrong length, or `max_coeff` is below 1. `NoValueError` (also an `ArithmeticError`): no relation is found within `max_coeff` and `max_iter`. Raise the limits.
- **Example:**

```python
import math

import pyrmathexpmath as rm

rel = [0] * 3
steps = rm.pslq([math.log(2), math.log(3), math.log(6)], 1000, 1000, rel)
print(steps, rel)
```

The program prints:

```text
1 [1, 1, -1]
```

- **Method:** It runs the PSLQ search (Ferguson–Bailey–Arno), which reduces the numbers step by step until a relation shows.

### `find_poly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:** `find_poly(x: float, max_coeff: int, max_iter: int, coeffs: list[int]) -> None`. The `_f32` form is `find_poly_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | the number | finite |
  | `max_coeff` | `int` | none | largest factor that you accept | 1 or more |
  | `max_iter` | `int` | none | most steps that the search may take | whole number |
  | `coeffs` | `list[int]` | none | list for the factors, lowest power first | 2 to 8 entries |

- **Result:** Nothing (`None`). `coeffs` holds the factors. A result is a candidate, not a proof.
- **Errors:** `InvalidInputError` (also a `ValueError`): `x` is not finite, `coeffs` has a bad length, or `max_coeff` is below 1. `NoValueError` (also an `ArithmeticError`): no relation is found within the limits. Raise the limits.
- **Example:**

```python
import math

import pyrmathexpmath as rm

coeffs = [0] * 3
rm.find_poly(math.sqrt(2), 1000, 1000, coeffs)
print(coeffs)
```

The program prints:

```text
[-2, 0, 1]
```

- **Method:** It runs PSLQ on the powers of `x`.

### `identify_linear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:** `identify_linear(x: float, basis: Sequence[float], max_coeff: int, max_iter: int, coeffs: list[int]) -> None`. The `_f32` form is `identify_linear_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | the number | finite |
  | `basis` | `Sequence[float]` | none | the known numbers | 1 to 7 finite values |
  | `max_coeff` | `int` | none | largest factor that you accept | 1 or more |
  | `max_iter` | `int` | none | most steps that the search may take | whole number |
  | `coeffs` | `list[int]` | none | list for the factors | one entry for `x` and one for each known number |

- **Result:** Nothing (`None`). `coeffs` holds the factor of `x` first, then the factor of each known number. A result is a candidate, not a proof.
- **Errors:** `InvalidInputError` (also a `ValueError`): a value is not finite, `basis` or `coeffs` has a bad length, or `max_coeff` is below 1. `NoValueError` (also an `ArithmeticError`): no relation is found within the limits, or the relation does not use `x`.
- **Example:**

```python
import math

import pyrmathexpmath as rm

coeffs = [0] * 2
rm.identify_linear(3 * math.pi, [math.pi], 1000, 1000, coeffs)
print(coeffs)
```

The program prints:

```text
[1, -3]
```

- **Method:** It runs PSLQ on `x` and the known numbers.

### `lll_reduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:** `lll_reduce(basis: list[int], dim: int) -> int`. The `_f32` form is `lll_reduce_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `basis` | `list[int]` | none | the vectors, one after the other; the call changes the list | 1 to 8 vectors that do not depend on each other; size of each entry up to 2^20 |
  | `dim` | `int` | none | length of each vector | 1 to 8 |

- **Result:** An `int`: the count of swaps made. `basis` holds the reduced vectors.
- **Errors:** `InvalidInputError` (also a `ValueError`): `dim` is outside 1 to 8, the length of `basis` does not fit, an entry is too large, or the vectors depend on each other (a zero vector too). `NoValueError` (also an `ArithmeticError`): a number overflows.
- **Example:**

```python
import pyrmathexpmath as rm

basis = [1, 1, 1, -1, 0, 2, 3, 5, 8]
print(rm.lll_reduce(basis, 3), basis)
```

The program prints:

```text
3 [0, 0, -1, 0, 1, 0, 1, 0, 0]
```

- **Method:** It runs the LLL method (Lenstra–Lenstra–Lovász) with exact integers.

### `hermite_normal_form`

- **In plain words:** Puts a small whole-number matrix into Hermite normal form, a simple staircase form that you get with whole-number row steps. Use it to find the rank and a clean basis.
- **Call:** `hermite_normal_form(a: list[int], cols: int) -> int`. The `_f32` form is `hermite_normal_form_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `list[int]` | none | matrix, row by row; the call changes the list | 1 to 8 rows; size of each entry up to 2^20 |
  | `cols` | `int` | none | number of columns | 1 to 8 |

- **Result:** An `int`: the rank of the matrix. `a` holds the Hermite normal form (a staircase form with positive pivots).
- **Errors:** `InvalidInputError` (also a `ValueError`): `cols` or the row count is outside 1 to 8, the length of `a` does not fit, or an entry is too large. `NoValueError` (also an `ArithmeticError`): a number overflows.
- **Example:**

```python
import pyrmathexpmath as rm

a = [2, 4, 6, 8]
print(rm.hermite_normal_form(a, 2), a)
```

The program prints:

```text
2 [2, 0, 0, 4]
```

- **Method:** It uses Euclid steps on pairs of rows for each column, then reduces the rows above each pivot.

### `smith_normal_form`

- **In plain words:** Finds the Smith normal form of a small whole-number matrix: a diagonal form where each number divides the next. Use it to see the structure of the matrix.
- **Call:** `smith_normal_form(a: list[int], cols: int, diag: list[int]) -> int`. The `_f32` form is `smith_normal_form_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `list[int]` | none | matrix, row by row; the call changes the list | 1 to 8 rows; size of each entry up to 2^20 |
  | `cols` | `int` | none | number of columns | 1 to 8 |
  | `diag` | `list[int]` | none | list for the diagonal | long enough for the diagonal |

- **Result:** An `int`: the rank of the matrix. `diag` holds the diagonal of the Smith normal form; each entry divides the next.
- **Errors:** `InvalidInputError` (also a `ValueError`): `cols` or the row count is outside 1 to 8, a list has the wrong length, or an entry is too large. `NoValueError` (also an `ArithmeticError`): a number overflows.
- **Example:**

```python
import pyrmathexpmath as rm

a = [2, 4, 6, 8]
diag = [0, 0]
print(rm.smith_normal_form(a, 2, diag), diag)
```

The program prints:

```text
2 [2, 4]
```

- **Method:** It picks the smallest entry as pivot, clears its row and column, and fixes divisibility.

### `integer_kernel`

- **In plain words:** Finds whole-number vectors v with the matrix times v equal to zero. These vectors are the integer kernel. Use it to find all whole-number relations in a set of equations.
- **Call:** `integer_kernel(a: list[int], cols: int, kernel: list[int]) -> int`. The `_f32` form is `integer_kernel_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `list[int]` | none | matrix, row by row | rows + columns at most 8; size of each entry up to 2^20 |
  | `cols` | `int` | none | number of columns | 1 or more |
  | `kernel` | `list[int]` | none | list for the kernel vectors, one after the other | at least cols × cols entries |

- **Result:** An `int`: the count of kernel vectors. `kernel` holds them, each `cols` long. Unused entries are 0.
- **Errors:** `InvalidInputError` (also a `ValueError`): a size or an entry is over its limit, or `kernel` is too short. `NoValueError` (also an `ArithmeticError`): a number overflows.
- **Example:**

```python
import pyrmathexpmath as rm

kernel = [0] * 9
print(rm.integer_kernel([1, 1, 1], 3, kernel), kernel)
```

The program prints:

```text
2 [1, 0, -1, 0, 1, -1, 0, 0, 0]
```

- **Method:** It reduces the transpose of the matrix, joined to an identity matrix, to Hermite form, and reads the kernel from the zero rows.

### `solve_integer`

- **In plain words:** Finds one whole-number solution of a set of linear equations. Use it when only whole numbers make sense.
- **Call:** `solve_integer(a: list[int], cols: int, b: list[int], x: list[int]) -> None`. The `_f32` form is `solve_integer_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `list[int]` | none | matrix, row by row | rows + columns at most 8; size of each entry up to 2^20 |
  | `cols` | `int` | none | number of columns | 1 or more |
  | `b` | `list[int]` | none | right side, one entry for each row | size of each entry up to 2^20 |
  | `x` | `list[int]` | none | list for the solution | one entry for each column |

- **Result:** Nothing (`None`). `x` holds one whole-number solution of the matrix times x equal to `b`.
- **Errors:** `InvalidInputError` (also a `ValueError`): a size or an entry is over its limit. `NoValueError` (also an `ArithmeticError`): no whole-number solution exists, or a number overflows.
- **Example:**

```python
import pyrmathexpmath as rm

x = [0, 0]
rm.solve_integer([2, 3], 2, [7], x)
print(x)
```

The program prints:

```text
[14, -7]
```

- **Method:** It uses the Hermite form of the matrix and exact forward substitution.

## Errors

A failed call raises a subclass of `ExpmathError`:

- `InvalidInputError` (also a `ValueError`): an argument is not valid. Correct the argument.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result cannot be represented or does not exist.
- `PanicError` (also an `ArithmeticError`), `NullPointerError` (also a `ValueError`) and `UnknownError`: these show a fault in the library. Report them.
- `OverflowError`: a Python integer does not fit its C type. The package never narrows an integer.

An `ExpmathError` has the attributes `status`, `kind`, `kind_name`, `name` (the argument at fault), `reason` and `position` (the zero-based argument number, or `None`).

```python
import pyrmathexpmath as rm

try:
    rm.best_rational(0.5, 0)
except rm.InvalidInputError as error:
    print(error.kind_name, error.name, error.reason, error.position)
except rm.NoValueError as error:
    print('no value', error.reason)
```

The program prints:

```text
invalid_input max_den must be in 1..=2^31 1
```

## Number types

- Float arguments and results are Python floats. The plain form works in f64. The `_f32` form rounds in f32.
- Integer arguments and results are Python integers. The limits are in the Inputs tables.
- Integers in a list or a tuple stay integers. The package never narrows them.

The [Python guide](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python.md) explains how the package works inside.

## Accuracy

The validation report compares more than 1,000 test cases for each of f64 and f32. Three independent ways check each case: exact Python arithmetic or mpmath at 60 digits, a second calculation by another method, and numpy or scipy at float64.

- Integer results are exact. They match the reference in every case.
- Float results stay inside a small multiple of `eps * scale`, where `eps` is the smallest step of the float type. The multiple is set for each function.
- PSLQ and recognition results are candidates at the input precision. They are not proofs.

Read the [validation report](https://github.com/ricemath/ricemath-expmath/blob/main/docs/validation-report.json) for the largest error of each function.

## Release notes

- **Unreleased:** plain-language pages for the library and for each function.
- **0.1.1 (2026-12-11):** the first release of `pyrmathexpmath` on PyPI. It has f64 and `_f32` functions for continued fractions, rational approximation, Pell equations, Padé approximants, PSLQ, LLL, and integer matrices, with one wheel for each platform.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
