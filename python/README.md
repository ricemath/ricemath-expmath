# pyrmathexpmath

This package calculates continued fractions, rational approximations, Pell equation solutions and Padé approximants.
It also finds PSLQ integer relations and reduces lattice bases with LLL.
It is for Python users who do engineering and scientific calculations.
PSLQ uses the Ferguson–Bailey–Arno algorithm, and LLL uses the Lenstra–Lenstra–Lovász algorithm.
Float functions work at f64 and at f32 (the `_f32` names).

## Install

```sh
pip install pyrmathexpmath
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python-notes.md).

## Example

```python
import math

import pyrmathexpmath as rm

print(rm.best_rational(math.pi, 113))
print(rm.pell(61))
terms = [0] * 4
print(rm.cf_terms(math.pi, terms), terms)
```

The program prints these lines:

```text
(355, 113)
(1766319049, 226153980)
(4, False) [3, 7, 15, 1]
```

## What you can calculate

Each name has an `_f32` form that rounds in f32.

- Continued fractions: `cf_terms`, `convergents`, `cf_value`, `sqrt_cf`, `quadratic_cf`.
- Rational approximation: `best_rational`, `rational_within`, `simplest_between`, `farey_neighbors`.
- Pell equations: `pell`, `pell_negative`, `pell_nth`, `pell_general`, `pell_general_next`.
- Padé approximants and series: `pade`, `pade_eval`, `series_reciprocal`, `series_exp`, `series_log`.
- Integer relations: `pslq`, `find_poly`, `identify_linear`.
- Integer lattices and matrices: `lll_reduce`, `hermite_normal_form`, `smith_normal_form`, `integer_kernel`, `solve_integer`.

An output buffer is a list that the call fills in place.
A scalar output is returned: one value, or a tuple when there are two or more.

## Errors and number types

A failed call raises a subclass of `ExpmathError`.

- `InvalidInputError` (also a `ValueError`): an argument is not valid.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result cannot be represented.
- `PanicError` (also an `ArithmeticError`), `NullPointerError` (also a `ValueError`) and `UnknownError`.

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
Float arguments are Python floats.
Integer arguments are Python integers.
A Python integer that does not fit its C type raises `OverflowError`.
The package never narrows an integer.

## Accuracy

The validation report records more than 1,000 rows for each of f64 and f32.
Three routes check the rows: exact Python arithmetic or mpmath at 60 digits, independent calculations, and numpy or scipy at float64.
Integer results are exact.
Float bounds are row-specific multiples of `eps * scale`.
PSLQ and recognition results are candidates at the input precision.
They are not proofs.
Read the [validation report](https://github.com/ricemath/ricemath-expmath/blob/main/docs/validation-report.json) for the numbers.

## Rust core

The package calls the Rust crate `ricemath-expmath` (https://crates.io/crates/ricemath-expmath).
The [Python guide](https://github.com/ricemath/ricemath-expmath/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
