# ricemath.expmath, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

Here you call it from MATLAB or Octave, as the package `ricemath.expmath`. Each call runs the Rust code of the library through the C library and one MEX gateway (a compiled file that MATLAB and Octave load).

## Install

This package is in this repository only. It is not on File Exchange, not an Octave package source, and in no other registry. You build it from a checkout of the repository.

- **Supported versions:** Octave 8 or later; MATLAB with the `-R2018a` MEX interface (R2018a or later). MATLAB needs your own licence.
- **Platforms:** the commands below are for Linux. Change the linker libraries and the output suffix for other platforms. The MEX file matches the platform and the Octave or MATLAB version that built it.
- **You need:** Cargo, Python 3, and Octave with `mkoctfile`, or MATLAB with a C compiler.

### Build with Octave

From the repository root, with Cargo, Python 3, Octave and `mkoctfile` installed:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-expmath-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_expmath_mex.mex
```

In Octave, from the same directory:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/pkg');
run('matlab/examples/example.m');
archive = build_pkg(fullfile(tempdir(), 'ricemath-package'), ...
                    fullfile(pwd(), 'target/matlab/ricemath_expmath_mex.mex'));
pkg('install', '-local', archive);
```

`build_pkg` stages the helper sources, generated namespace, MEX, DESCRIPTION,
an INDEX from `gen_mex.py --list`, both licence files, and the required
COPYING file (a copy of LICENSE-MIT) under `out_dir`.
It rejects output inside the checkout and removes its temporary staging folder.
Python 3 is needed for the build inventory; the installed package needs neither
Python nor the checkout. Remove checkout paths before loading the package:

```octave
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
pkg('load', 'ricemath-expmath');
r = ricemath.expmath.best_rational(0.5, 10);
pkg('unload', 'ricemath-expmath');
pkg('uninstall', '-local', 'ricemath-expmath');
```

### Build with MATLAB

Build the C static library with Cargo as above. On Linux, in MATLAB:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_expmath_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_expmath_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adapt linker libraries and output suffixes for other platforms. MATLAB requires
the owner's licence. MATLAB compilation and `checkcode` are owner steps (D54),
not run by the gate. Octave package management is for Octave only.

**Import line.** Add the folders to the path, then call the functions with the prefix `ricemath.expmath`:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

After `pkg install`, use `pkg load ricemath-expmath` instead.

## Quick start

The first program gets results. The second part of the same program shows an error. It prints:

```matlab
% Typical calls through the MATLAB/Octave namespace.
% Copyright (c) 2026 Kevin J. Rice
pi_value = ricemath.expmath.constant(0);
fprintf('pi: %.12g\n', pi_value);
fraction = ricemath.expmath.best_rational(pi_value, 1000);
fprintf('rational: %.12g/%.12g\n', double(fraction.out_p), double(fraction.out_q));
solution = ricemath.expmath.pell(61);
fprintf('pell: %.12g %.12g\n', double(solution.out_x), double(solution.out_y));
approximation = ricemath.expmath.pade([1, 1, 0.5], 2, 2);
fprintf('pade numerator: %.12g %.12g\n', approximation.num);
fprintf('pade denominator: %.12g %.12g\n', approximation.den);
polynomial = ricemath.expmath.find_poly(2, 10, 100, 2);
fprintf('polynomial: %.12g %.12g\n', double(polynomial));
[unused, err] = ricemath.expmath.pell(4);
fprintf('error: %.12g %s %s: %s\n', double(err.status), err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
pi: 3.14159265359
rational: 355/113
pell: 1766319049 226153980
pade numerator: 1 0.5
pade denominator: 1 -0.5
polynomial: -2 1
error: 257 invalid_input n: must not be a perfect square
```

A program that catches the error with `try` and `catch`:

<!-- example quick_error -->
```matlab
try
    ricemath.expmath.pell(4)
catch e
    disp(e.identifier)
    disp(e.message)
end
```
```text
ricemath:expmath:invalid_input
invalid input n: must not be a perfect square
```

## Functions

All calls use the `ricemath.expmath` namespace. Arguments have no unit: they are plain numbers, counts or iterations. `varargin` is an optional last argument: a struct with explicit buffer lengths, for example `struct('terms_len', 1)` for a shorter `sqrt_cf` period. It can also hold `precision = 32` to choose single precision. Buffer outputs are columns. Flatten a matrix by rows with `reshape(A.', [], 1)`.

| Function | Call | Result |
|---|---|---|
| [`ricemath.expmath.cf_terms`](#ricemathexpmathcf_terms) | `ricemath.expmath.cf_terms(x, terms_len, varargin)` | terms, out_n, out_complete |
| [`ricemath.expmath.convergents`](#ricemathexpmathconvergents) | `ricemath.expmath.convergents(terms, varargin)` | p, q |
| [`ricemath.expmath.cf_value`](#ricemathexpmathcf_value) | `ricemath.expmath.cf_value(terms, varargin)` | Floating scalar value |
| [`ricemath.expmath.best_rational`](#ricemathexpmathbest_rational) | `ricemath.expmath.best_rational(x, max_den)` | out_p, out_q |
| [`ricemath.expmath.rational_within`](#ricemathexpmathrational_within) | `ricemath.expmath.rational_within(x, tol)` | out_p, out_q |
| [`ricemath.expmath.farey_neighbors`](#ricemathexpmathfarey_neighbors) | `ricemath.expmath.farey_neighbors(p, q, n)` | left_num, left_den, right_num, right_den |
| [`ricemath.expmath.simplest_between`](#ricemathexpmathsimplest_between) | `ricemath.expmath.simplest_between(p1, q1, p2, q2)` | out_p, out_q |
| [`ricemath.expmath.sqrt_cf`](#ricemathexpmathsqrt_cf) | `ricemath.expmath.sqrt_cf(n, varargin)` | terms, out_a0, out_period |
| [`ricemath.expmath.quadratic_cf`](#ricemathexpmathquadratic_cf) | `ricemath.expmath.quadratic_cf(p, q, d, varargin)` | terms, out_k, out_period |
| [`ricemath.expmath.pell`](#ricemathexpmathpell) | `ricemath.expmath.pell(n)` | out_x, out_y |
| [`ricemath.expmath.pell_negative`](#ricemathexpmathpell_negative) | `ricemath.expmath.pell_negative(n)` | out_x, out_y |
| [`ricemath.expmath.pell_nth`](#ricemathexpmathpell_nth) | `ricemath.expmath.pell_nth(n, k)` | out_x, out_y |
| [`ricemath.expmath.pell_general`](#ricemathexpmathpell_general) | `ricemath.expmath.pell_general(n, c, varargin)` | out, out_count |
| [`ricemath.expmath.pell_general_next`](#ricemathexpmathpell_general_next) | `ricemath.expmath.pell_general_next(n, x, y)` | out_x, out_y |
| [`ricemath.expmath.pade`](#ricemathexpmathpade) | `ricemath.expmath.pade(c, num_len, den_len, varargin)` | num, den |
| [`ricemath.expmath.pade_eval`](#ricemathexpmathpade_eval) | `ricemath.expmath.pade_eval(num, den, x, varargin)` | Floating scalar value |
| [`ricemath.expmath.series_reciprocal`](#ricemathexpmathseries_reciprocal) | `ricemath.expmath.series_reciprocal(f, out_len, varargin)` | Floating coefficient column for 1/f |
| [`ricemath.expmath.series_exp`](#ricemathexpmathseries_exp) | `ricemath.expmath.series_exp(f, out_len, varargin)` | Floating coefficient column for exp(f) |
| [`ricemath.expmath.series_log`](#ricemathexpmathseries_log) | `ricemath.expmath.series_log(f, out_len, varargin)` | Floating coefficient column for log(f) |
| [`ricemath.expmath.pslq`](#ricemathexpmathpslq) | `ricemath.expmath.pslq(x, max_coeff, max_iter, varargin)` | rel, out |
| [`ricemath.expmath.lll_reduce`](#ricemathexpmathlll_reduce) | `ricemath.expmath.lll_reduce(basis, dim, varargin)` | basis, out |
| [`ricemath.expmath.hermite_normal_form`](#ricemathexpmathhermite_normal_form) | `ricemath.expmath.hermite_normal_form(a, cols, varargin)` | a, out |
| [`ricemath.expmath.smith_normal_form`](#ricemathexpmathsmith_normal_form) | `ricemath.expmath.smith_normal_form(a, cols, varargin)` | a, diag, out |
| [`ricemath.expmath.integer_kernel`](#ricemathexpmathinteger_kernel) | `ricemath.expmath.integer_kernel(a, cols, varargin)` | kernel, out |
| [`ricemath.expmath.solve_integer`](#ricemathexpmathsolve_integer) | `ricemath.expmath.solve_integer(a, cols, b, varargin)` | Integer solution column |
| [`ricemath.expmath.constant`](#ricemathexpmathconstant) | `ricemath.expmath.constant(c)` | Floating array with broadcast input shape |
| [`ricemath.expmath.constant_dd`](#ricemathexpmathconstant_dd) | `ricemath.expmath.constant_dd(c)` | out_hi, out_lo |
| [`ricemath.expmath.find_poly`](#ricemathexpmathfind_poly) | `ricemath.expmath.find_poly(x, max_coeff, max_iter, coeffs_len, varargin)` | Integer coefficient column, increasing powers |
| [`ricemath.expmath.identify_linear`](#ricemathexpmathidentify_linear) | `ricemath.expmath.identify_linear(x, basis, max_coeff, max_iter, varargin)` | Integer relation column on [x, basis...] |
| [`ricemath.expmath.version`](#ricemathexpmathversion) | `ricemath.expmath.version()` | char row, the version of the C library |

### `ricemath.expmath.cf_terms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:** `ricemath.expmath.cf_terms(x, terms_len, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single`, scalar | none | Finite real | zero or 2^-62 <= |x| < 2^62. |
| `terms_len` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Length of the output list (a count) | integer >= 1 (maximum 16777214). |

- **Result:** A struct: `terms` (int64 column), `out_n` (uint64, count of terms), `out_complete` (logical).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number.
- **Example:**

<!-- example cf_terms -->
```matlab
r = ricemath.expmath.cf_terms(3.5, 5)
```
```text
r =

  scalar structure containing the fields:

    terms =

      3
      2

    out_n = 2
    out_complete = 1

```

- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### `ricemath.expmath.convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:** `ricemath.expmath.convergents(terms, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | numeric vector (`double`, or `int64` for values above 2^53) | none | Integer range | nonempty; entries after the first >= 1, row by row. |

- **Result:** A struct: `p` and `q` (int64 columns, one entry for each term).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number.
- **Example:**

<!-- example convergents -->
```matlab
r = ricemath.expmath.convergents([1 2 2])
```
```text
r =

  scalar structure containing the fields:

    p =

      1
      3
      7

    q =

      1
      2
      5


```

- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### `ricemath.expmath.cf_value`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:** `ricemath.expmath.cf_value(terms, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | numeric vector (`double`, or `int64` for values above 2^53) | none | Integer range | nonempty; entries after the first >= 1, row by row. |

- **Result:** One number: `double`, or `single` for a `single` input.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `terms` is empty or has a term below 1 after the first; or the value is not finite.
- **Example:**

<!-- example cf_value -->
```matlab
r = ricemath.expmath.cf_value([1 2 2])
```
```text
r = 1.4000
```

- **Method:** It works from the last term back to the first, with one division for each term.

### `ricemath.expmath.best_rational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:** `ricemath.expmath.best_rational(x, max_den)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single`, scalar | none | Finite real | zero or 2^-30 <= magnitude < 2^30. |
| `max_den` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Denominator bound | integer 1 through 2^31. |

- **Result:** A struct: `out_p` (int64), `out_q` (uint32).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Example:**

<!-- example best_rational -->
```matlab
r = ricemath.expmath.best_rational(3.14159265, 100)
```
```text
r =

  scalar structure containing the fields:

    out_p = 311
    out_q = 99

```

With a `single` input:

<!-- example best_rational_single -->
```matlab
r = ricemath.expmath.best_rational(single(3.14159265), 100)
class(r.out_p)
```
```text
r =

  scalar structure containing the fields:

    out_p = 311
    out_q = 99

ans = int64
```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### `ricemath.expmath.rational_within`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:** `ricemath.expmath.rational_within(x, tol)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single`, scalar | none | Finite real | zero or 2^-30 <= magnitude < 2^30. |
| `tol` | `double` or `single`, scalar | none | Finite tolerance | 2^-30 through 2^30. |

- **Result:** A struct: `out_p` (int64), `out_q` (uint32).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Example:**

<!-- example rational_within -->
```matlab
r = ricemath.expmath.rational_within(3.14159265, 0.002)
```
```text
r =

  scalar structure containing the fields:

    out_p = 22
    out_q = 7

```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

### `ricemath.expmath.farey_neighbors`

- **In plain words:** Gives the two fractions next to a fraction p/q when you list, in order, all fractions with a bottom number up to n. Use it to see which simple fractions surround a fraction.
- **Call:** `ricemath.expmath.farey_neighbors(p, q, n)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Integer | magnitude at most 2^31; coprime to q. |
| `q` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Denominator | integer 1 through 2^31. |
| `n` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Order | integer q through 2^31. |

- **Result:** A struct: `left_num`, `left_den`, `right_num`, `right_den`.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `q` is outside 1 to 2^31; `p` is outside the allowed size or shares a factor with `q`; or `n` is below `q` or above 2^31.
- **Example:**

<!-- example farey_neighbors -->
```matlab
r = ricemath.expmath.farey_neighbors(2, 5, 10)
```
```text
r =

  scalar structure containing the fields:

    left_num = 3
    left_den = 8
    right_num = 3
    right_den = 7

```

- **Method:** It uses the exact whole-number rules of the Farey sequence of order `n`.

### `ricemath.expmath.simplest_between`

- **In plain words:** Finds the fraction with the smallest bottom number that lies strictly between two fractions. If a whole number is inside the range, it gives the whole number nearest to zero. Use it to find the simplest fraction in a range.
- **Call:** `ricemath.expmath.simplest_between(p1, q1, p2, q2)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p1` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Reduced left numerator | magnitude at most 2^31. |
| `q1` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Left denominator | integer 1 through 2^31. |
| `p2` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Reduced right numerator | magnitude at most 2^31. |
| `q2` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Right denominator | integer 1 through 2^31. |

- **Result:** A struct: `out_p`, `out_q`.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when a denominator is outside 1 to 2^31; a numerator is outside the allowed size or a fraction is not reduced; or the left end is not below the right end.
- **Example:**

<!-- example simplest_between -->
```matlab
r = ricemath.expmath.simplest_between(1, 3, 1, 2)
```
```text
r =

  scalar structure containing the fields:

    out_p = 2
    out_q = 5

```

- **Method:** It uses the continued-fraction steps on the two ends of the range.

### `ricemath.expmath.sqrt_cf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:** `ricemath.expmath.sqrt_cf(n, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Integer | including squares and zero. |

- **Result:** A struct: `terms` (uint64 column, the terms written), `out_a0`, `out_period`. With the default length, one full period is written.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when it never fails. A short `terms` list only means that some terms are not written.
- **Example:**

<!-- example sqrt_cf -->
```matlab
r = ricemath.expmath.sqrt_cf(7)
```
```text
r =

  scalar structure containing the fields:

    terms =

      1
      1
      1
      4

    out_a0 = 2
    out_period = 4

```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `ricemath.expmath.quadratic_cf`

- **In plain words:** Gives the continued fraction of (p + the square root of d) / q. The terms repeat after a start part. Use it for square-root numbers that are not whole numbers over 1.
- **Call:** `ricemath.expmath.quadratic_cf(p, q, d, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Integer | magnitude at most 2^20. |
| `q` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Nonzero integer | magnitude at most 2^20; divides d - p*p. |
| `d` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Nonsquare integer | at most 2^40. |

- **Result:** A struct: `terms` (int64 column), `out_k` (length of the start part), `out_period`.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `d` is a perfect square or above 2^40; `q` is zero or its size is above 2^20; `p` has a size above 2^20; or `q` does not divide d minus p times p.
- **Example:**

<!-- example quadratic_cf -->
```matlab
r = ricemath.expmath.quadratic_cf(0, 1, 2)
```
```text
r =

  scalar structure containing the fields:

    terms =

      1
      2

    out_k = 1
    out_period = 1

```

- **Method:** It uses exact 128-bit whole-number steps and stops when a step repeats.

### `ricemath.expmath.pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:** `ricemath.expmath.pell(n)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Nonsquare integer. | none |

- **Result:** A struct: `out_x`, `out_y` (uint64).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number.
- **Example:**

<!-- example pell -->
```matlab
r = ricemath.expmath.pell(61)
```
```text
r =

  scalar structure containing the fields:

    out_x = 1766319049
    out_y = 226153980

```

To catch the error with `try` and `catch`:

<!-- example pell_catch -->
```matlab
try
    ricemath.expmath.pell(4)
catch e
    disp(e.identifier)
    disp(e.message)
end
```
```text
ricemath:expmath:invalid_input
invalid input n: must not be a perfect square
```

To get the error as a value, ask for two outputs:

<!-- example pell_two_outputs -->
```matlab
[r, err] = ricemath.expmath.pell(4);
disp(isempty(r))
disp(err.kind_name)
disp(err.field)
disp(err.reason)
```
```text
1
invalid_input
n
must not be a perfect square
```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `ricemath.expmath.pell_negative`

- **In plain words:** Solves the negative Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to -1. Some values of n have no solution.
- **Call:** `ricemath.expmath.pell_negative(n)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Nonsquare integer. | none |

- **Result:** A struct: `out_x`, `out_y` (uint64).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `n` is a perfect square (input error); or the equation has no solution for `n`, or the solution does not fit in a 64-bit whole number (no result).
- **Example:**

<!-- example pell_negative -->
```matlab
r = ricemath.expmath.pell_negative(2)
```
```text
r =

  scalar structure containing the fields:

    out_x = 1
    out_y = 1

```

- **Method:** It runs the continued fraction of the square root of `n` and uses the convergent before the last term of an odd period.

### `ricemath.expmath.pell_nth`

- **In plain words:** Gives the k-th solution of the Pell equation x times x minus n times y times y equal to 1. Solution 1 is the smallest one.
- **Call:** `ricemath.expmath.pell_nth(n, k)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Nonsquare integer. | none |
| `k` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Positive integer index. | none |

- **Result:** A struct: `out_x`, `out_y` (uint64).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `n` is a perfect square, or `k` is 0 (input errors); or a result does not fit in a 64-bit whole number (no result).
- **Example:**

<!-- example pell_nth -->
```matlab
r = ricemath.expmath.pell_nth(2, 2)
```
```text
r =

  scalar structure containing the fields:

    out_x = 17
    out_y = 12

```

- **Method:** It raises the smallest solution to the power `k` with checked 128-bit whole numbers.

### `ricemath.expmath.pell_general`

- **In plain words:** Lists the basic whole-number solutions of x times x minus n times y times y equal to c, for a small c. Use it when the right side is not 1.
- **Call:** `ricemath.expmath.pell_general(n, c, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Nonsquare integer | at least 2. |
| `c` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Integer | 0 < c*c < n. |

- **Result:** A struct: `out` (the pairs), `out_count` (the number of basic solutions).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `n` is a perfect square or below 2, or `c` is 0 or has c times c not below `n` (input errors); or the smallest Pell solution does not fit in a 64-bit whole number (no result).
- **Example:**

<!-- example pell_general -->
```matlab
r = ricemath.expmath.pell_general(13, -3)
```
```text
r =

  scalar structure containing the fields:

    out =

        7
        2
      137
       38

    out_count = 2

```

- **Method:** It checks the convergents of the square root of `n` over one or two periods.

### `ricemath.expmath.pell_general_next`

- **In plain words:** Gives the next solution of the same class as a solution of x times x minus n times y times y equal to c. Use it to walk to larger solutions.
- **Call:** `ricemath.expmath.pell_general_next(n, x, y)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Nonsquare integer | at least 2. |
| `x` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Solution coordinate. | none |
| `y` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Positive solution coordinate. | none |

- **Result:** A struct: `out_x`, `out_y` (uint64).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `n` is a perfect square or below 2, or `y` is 0 (input errors); or a result does not fit in a 64-bit whole number (no result).
- **Example:**

<!-- example pell_general_next -->
```matlab
r = ricemath.expmath.pell_general_next(2, 1, 1)
```
```text
r =

  scalar structure containing the fields:

    out_x = 7
    out_y = 5

```

- **Method:** It multiplies x + y times the square root of n by the smallest Pell solution.

### `ricemath.expmath.pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:** `ricemath.expmath.pade(c, num_len, den_len, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `double` or `single`, vector | none | Finite coefficients in increasing powers | at least num + den - 1. |
| `num_len` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Length of the output list (a count) | positive integer. |
| `den_len` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Length of the output list (a count) | positive integer. |

- **Result:** A struct: `num` and `den` (floating columns, lowest power first; `den(1)` is 1).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite.
- **Example:**

<!-- example pade -->
```matlab
r = ricemath.expmath.pade([1 1 0.5], 2, 2)
```
```text
r =

  scalar structure containing the fields:

    num =

       1.0000
       0.5000

    den =

       1.0000
      -0.5000


```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `ricemath.expmath.pade_eval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:** `ricemath.expmath.pade_eval(num, den, x, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `num` | `double` or `single`, vector | none | Nonempty finite coefficients | increasing powers. |
| `den` | `double` or `single`, vector | none | Nonempty finite coefficients | increasing powers. |
| `x` | `double` or `single`, scalar | none | Finite evaluation point. | none |

- **Result:** One number: `double`, or `single` for a `single` input.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite.
- **Example:**

<!-- example pade_eval -->
```matlab
r = ricemath.expmath.pade_eval([1 0.5], [1 -0.5], 0.5)
```
```text
r = 1.6667
```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `ricemath.expmath.series_reciprocal`

- **In plain words:** Gives the first terms of the power series of 1 divided by a power series. Use it to invert a series before `pade`.
- **Call:** `ricemath.expmath.series_reciprocal(f, out_len, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `double` or `single`, vector | none | Finite Taylor coefficients | at least out entries; unused entries are ignored. |
| `out_len` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Length of the output list (a count) | integer 1 through 32. |

- **Result:** A floating column of coefficients of 1/f, lowest power first.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when the output length is outside 1 to 32, or `f` has too few terms, a value that is not finite, or a first term of 0 (input errors); or an output value is not finite (no result).
- **Example:**

<!-- example series_reciprocal -->
```matlab
r = ricemath.expmath.series_reciprocal([1 -1 0], 3)
```
```text
r =

   1
   1
   1

```

- **Method:** It uses the rule g0 = 1/f0 and gi = minus the sum of fk times g(i-k), divided by f0.

### `ricemath.expmath.series_exp`

- **In plain words:** Gives the first terms of the power series of e raised to a power series. Use it to build the series of an exponential.
- **Call:** `ricemath.expmath.series_exp(f, out_len, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `double` or `single`, vector | none | Finite Taylor coefficients | at least out entries; unused entries are ignored. |
| `out_len` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Length of the output list (a count) | integer 1 through 32. |

- **Result:** A floating column of coefficients of exp(f), lowest power first.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when the output length is outside 1 to 32, or `f` has too few terms or a value that is not finite (input errors); or an output value is not finite (no result).
- **Example:**

<!-- example series_exp -->
```matlab
r = ricemath.expmath.series_exp([0 1 0], 3)
```
```text
r =

   1.0000
   1.0000
   0.5000

```

- **Method:** It uses the rule g0 = exp(f0) and gi = the sum of k times fk times g(i-k), divided by i.

### `ricemath.expmath.series_log`

- **In plain words:** Gives the first terms of the power series of the natural logarithm of a power series. Use it to build the series of a logarithm.
- **Call:** `ricemath.expmath.series_log(f, out_len, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `double` or `single`, vector | none | Finite Taylor coefficients | at least out entries; unused entries are ignored. |
| `out_len` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Length of the output list (a count) | integer 1 through 32. |

- **Result:** A floating column of coefficients of log(f), lowest power first.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when the output length is outside 1 to 32, or `f` has too few terms, a value that is not finite, or a first term that is not above 0 (input errors); or an output value is not finite (no result).
- **Example:**

<!-- example series_log -->
```matlab
r = ricemath.expmath.series_log([1 1 0], 3)
```
```text
r =

        0
   1.0000
  -0.5000

```

- **Method:** It uses the rule g0 = ln(f0) and a sum over the earlier terms, divided by f0.

### `ricemath.expmath.pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:** `ricemath.expmath.pslq(x, max_coeff, max_iter, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single`, vector | none | Finite range of 2 through 8 entries. | none |
| `max_coeff` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Positive integer. | none |
| `max_iter` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Iteration limit | integer. |

- **Result:** A struct: `rel` (int64 column of factors), `out` (the count of steps).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps.
- **Example:**

<!-- example pslq -->
```matlab
r = ricemath.expmath.pslq([log(2) log(3) log(6)], 10, 1000)
```
```text
r =

  scalar structure containing the fields:

    rel =

       1
       1
      -1

    out = 1

```

- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### `ricemath.expmath.lll_reduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:** `ricemath.expmath.lll_reduce(basis, dim, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `basis` | numeric vector (`double`, or `int64` for values above 2^53) | none | Integer range | row by row; 1 to 8 vectors, |entry| <= 2^20. |
| `dim` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Vector dimension | integer from 1 to 8; must divide the entry count. |

- **Result:** A struct: `basis` (the reduced vectors, int64 column, row by row), `out` (the count of swaps).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows.
- **Example:**

<!-- example lll_reduce -->
```matlab
r = ricemath.expmath.lll_reduce([1 0 5 1], 2)
```
```text
r =

  scalar structure containing the fields:

    basis =

      1
      0
      0
      1

    out = 0

```

- **Method:** It runs the LLL method with exact whole numbers.

### `ricemath.expmath.hermite_normal_form`

- **In plain words:** Rewrites a small whole-number matrix in Hermite normal form: a staircase form that you reach with whole-number row steps. Use it to get one standard form for the rows of a matrix.
- **Call:** `ricemath.expmath.hermite_normal_form(a, cols, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | numeric vector (`double`, or `int64` for values above 2^53) | none | Matrix | row by row; 1 through 8 rows and columns; magnitude <= 2^20. |
| `cols` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Column count | integer 1 through 8. |

- **Result:** A struct: `a` (the matrix, int64 column, row by row), `out` (the rank).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `cols` is outside 1 to 8; the length of the matrix is not a multiple of `cols`; there are more than 8 rows; an entry is above 2^20 in size (input errors); or a number overflows (no result).
- **Example:**

<!-- example hermite_normal_form -->
```matlab
r = ricemath.expmath.hermite_normal_form([2 4 4 -6], 2)
```
```text
r =

  scalar structure containing the fields:

    a =

       2
       4
       0
      14

    out = 2

```

- **Method:** It uses Euclid steps on pairs of rows, makes each pivot positive and reduces the entries above it.

### `ricemath.expmath.smith_normal_form`

- **In plain words:** Finds the Smith normal form of a small whole-number matrix: the diagonal numbers, each of which divides the next one. Use it to learn the structure of the matrix.
- **Call:** `ricemath.expmath.smith_normal_form(a, cols, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | numeric vector (`double`, or `int64` for values above 2^53) | none | Matrix | row by row; 1 through 8 rows and columns; magnitude <= 2^20. |
| `cols` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Column count | integer 1 through 8. |

- **Result:** A struct: `a` (the work matrix), `diag` (the diagonal), `out` (the rank).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `cols` is outside 1 to 8; the matrix shape or an entry is outside the limits; or the diagonal list is too short (input errors); or a number overflows (no result).
- **Example:**

<!-- example smith_normal_form -->
```matlab
r = ricemath.expmath.smith_normal_form([2 4 4 -6], 2)
```
```text
r =

  scalar structure containing the fields:

    a =

        2
        0
        0
      -14

    diag =

       2
      14

    out = 2

```

- **Method:** It picks the smallest entry as pivot, clears its row and column with Euclid steps, and repeats.

### `ricemath.expmath.integer_kernel`

- **In plain words:** Finds whole-number vectors x that give zero when the matrix multiplies them (A times x equals 0). Use it to find the whole-number solutions of a system with zero on the right.
- **Call:** `ricemath.expmath.integer_kernel(a, cols, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | numeric vector (`double`, or `int64` for values above 2^53) | none | Matrix | row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20. |
| `cols` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Column count | integer 1 through 8. |

- **Result:** A struct: `kernel` (int64 column), `out` (the number of kernel vectors).
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `cols` is 0; the matrix shape or an entry is outside the limits (rows plus columns must be 8 or less); or the output list is too short (input errors); or a number overflows (no result).
- **Example:**

<!-- example integer_kernel -->
```matlab
r = ricemath.expmath.integer_kernel([2 3], 2)
```
```text
r =

  scalar structure containing the fields:

    kernel =

       3
      -2

    out = 1

```

- **Method:** It reduces the matrix with whole-number row steps in the Hermite form of the transpose joined to the identity.

### `ricemath.expmath.solve_integer`

- **In plain words:** Finds one whole-number solution x of A times x equals b. Use it to solve a system that must have whole-number answers.
- **Call:** `ricemath.expmath.solve_integer(a, cols, b, varargin)`
- **Single precision:** the function has no float input, so `single` makes no difference.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | numeric vector (`double`, or `int64` for values above 2^53) | none | Matrix | row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20. |
| `cols` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Column count | integer 1 through 8. |
| `b` | numeric vector (`double`, or `int64` for values above 2^53) | none | Right-hand side range | one entry per row, magnitude <= 2^20. |

- **Result:** An int64 column: the solution `x`.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `cols` is 0; the matrix shape, `b` or an entry is outside the limits (input errors); or a number overflows, or no whole-number solution exists (no result).
- **Example:**

<!-- example solve_integer -->
```matlab
r = ricemath.expmath.solve_integer([2 3], 2, 1)
```
```text
r =

   2
  -1

```

- **Method:** It reduces the transpose of the matrix with whole-number steps and then back-substitutes; free values are 0.

### `ricemath.expmath.constant`

- **In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.
- **Call:** `ricemath.expmath.constant(c)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real number or array of whole numbers | none | Code of the constant | Whole number from 0 to 11: 0 Pi, 1 E, 2 Ln2, 3 Ln10, 4 Sqrt2, 5 Sqrt3, 6 GoldenRatio, 7 EulerGamma, 8 Catalan, 9 Zeta3, 10 Khinchin, 11 Glaisher |

- **Result:** A floating array with the shape of `c`: `double`, or `single` for a `single` input.
- **Errors:** `ricemath:expmath:invalid_input` when `c` is not a code from 0 to 11. Use a code from the list above.
- **Example:**

<!-- example constant -->
```matlab
r = ricemath.expmath.constant(0)
```
```text
r = 3.1416
```

An unknown code:

<!-- example constant_catch -->
```matlab
try
    ricemath.expmath.constant(99)
catch e
    disp(e.identifier)
    disp(e.message)
end
```
```text
ricemath:expmath:invalid_input
invalid input c: must be 0 to 11 (an RM_EXPMATH_CONSTANT_* code)
```

- **Method:** It reads a table of values that were set once, and rounds to the type that you choose.

### `ricemath.expmath.constant_dd`

- **In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.
- **Call:** `ricemath.expmath.constant_dd(c)`
- **Single precision:** none. The function always returns `double` values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real number or array of whole numbers | none | Code of the constant | Whole number from 0 to 11: 0 Pi, 1 E, 2 Ln2, 3 Ln10, 4 Sqrt2, 5 Sqrt3, 6 GoldenRatio, 7 EulerGamma, 8 Catalan, 9 Zeta3, 10 Khinchin, 11 Glaisher |

- **Result:** A struct: `out_hi` and `out_lo` (doubles). Add them to get the value.
- **Errors:** `ricemath:expmath:invalid_input` when `c` is not a code from 0 to 11. Use a code from the list above.
- **Example:**

<!-- example constant_dd -->
```matlab
r = ricemath.expmath.constant_dd(0)
```
```text
r =

  scalar structure containing the fields:

    out_hi = 3.1416
    out_lo = 1.2246e-16

```

- **Method:** It reads a table of values that were set once. `hi` is the nearest `f64` and `lo` is the rest.

### `ricemath.expmath.find_poly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:** `ricemath.expmath.find_poly(x, max_coeff, max_iter, coeffs_len, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single`, scalar | none | Finite real. | none |
| `max_coeff` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Positive integer. | none |
| `max_iter` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Iteration limit | integer. |
| `coeffs_len` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Length of the output list (a count) | integer 2 through 8. |

- **Result:** An int64 column: the coefficients, lowest power first.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits.
- **Example:**

<!-- example find_poly -->
```matlab
r = ricemath.expmath.find_poly(1.4142135623730951, 10, 100, 3)
```
```text
r =

  -2
   0
   1

```

- **Method:** It runs PSLQ on the powers of `x`.

### `ricemath.expmath.identify_linear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:** `ricemath.expmath.identify_linear(x, basis, max_coeff, max_iter, varargin)`
- **Single precision:** give a `single` input. The call then uses the `single` version, and the floating result has class `single`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single`, scalar | none | Finite real. | none |
| `basis` | `double` or `single`, vector | none | Finite range of 1 through 7 constants. | none |
| `max_coeff` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Positive integer. | none |
| `max_iter` | whole number (`double`, or `int64` or `uint64` above 2^53) | none | Iteration limit | integer. |

- **Result:** An int64 column: the factor of `x`, then the factor of each number in `basis`.
- **Errors:** Identifier `ricemath:expmath:invalid_input` or `ricemath:expmath:no_value`. The function fails when `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`.
- **Example:**

<!-- example identify_linear -->
```matlab
r = ricemath.expmath.identify_linear(6.783185307179586, [1 3.141592653589793], 10, 100)
```
```text
r =

   2
  -1
  -4

```

- **Method:** It runs PSLQ on `x`, the number 1 and the known numbers.

### `ricemath.expmath.version`

- **In plain words:** Gives the version of the C library that the binding calls.
- **Call:** `ricemath.expmath.version()`

**Inputs:**

None. The function takes no argument.

- **Result:** A char row with the version of the C library.
- **Errors:** None. The function cannot fail.
- **Example:**

<!-- example version -->
```matlab
r = ricemath.expmath.version()
```
```text
r = 0.1.1
```

- **Method:** It reads a text that the C library holds.

## Errors

- A call with one output, such as `r = ricemath.expmath.pell(4)`, throws an error. The identifier is `ricemath:expmath:invalid_input` (a wrong input) or `ricemath:expmath:no_value` (the input is valid but no result exists). Other identifiers end with `null_pointer`, `panic` or `unknown_error`. The message holds the reason of the core.
- A call with two outputs, such as `[r, err] = ricemath.expmath.pell(4)`, does not throw. `r` is empty. `err` is a struct with the fields `status`, `code`, `kind_name`, `field`, `reason` and `message`. On success `err` is empty.
- A wrong argument type (for example text instead of a number) throws `ricemath:expmath:invalid_input` even with two outputs.
- An error of an array result discards the whole result.
- Catch an error with `try ... catch e` and read `e.identifier` and `e.message` (see the `pell` example).
- `version()` has one output and cannot fail.

## Number types

- Floating inputs are `double` by default. One `single` input selects the single-precision call. Floating results then have class `single`.
- Whole-number results keep the class of the C library: `int64`, `uint64`, `uint32` or `int32`. `constant_dd` always returns `double`.
- A `double` holds whole numbers exactly up to 2^53. Above that, pass an `int64` or `uint64`.
- Scalar calls accept arrays of one shape or a scalar, and the scalar stretches to the shape. Functions with a list input take vectors, not batches of matrices.
- Padé coefficients are in increasing powers. The constant coefficient of the denominator is 1.
- Returned buffers are cut to the length of the result.

### Octave and MATLAB

- The package is the same. The Octave build uses `mkoctfile --mex`. The MATLAB build uses `mex -R2018a`.
- Octave 8 or later is tested here. `pkg install -local` and `pkg load ricemath-expmath` are Octave only.
- The way that a struct or number prints can differ between the two programs. The values are the same.
- MATLAB build and the `checkcode` check are not run by the tests of this repository.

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

## Accuracy

The binding does no mathematics of its own. It passes the arrays to the C library, which calls the Rust core. A test replays the results of the Rust core through the binding. It compares floating results by their IEEE bit pattern, whole numbers exactly, and errors by code and field. The largest difference between the binding and the core is 0: every result is equal bit for bit. The core itself was tested against exact whole-number values and high-precision values, in `double` and `single`. MATLAB and Octave functions such as `sin` are not the reference: the core uses its own library of math functions, so results are the same on every platform.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

- **Unreleased:** this page now has a section for every function, with plain words, call, inputs, result, errors, example and method.
- **0.1.1 (2026-12-08):** the C library that this package calls has 15 functions, and 10 of them work in `double` and `single`. The MATLAB and Octave package is not in a registry: build it from a checkout.
- **0.1.0 (2026-12-08):** first release of the Rust crate `ricemath-expmath`, with continued fractions, rational approximation, Pell equations, Padé approximants, integer relations, lattice reduction, constants and constant recognition.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The batch functions are in the Rust library only.

Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Technical notes

These notes are for people who maintain the binding.

Not published on File Exchange or as an Octave package. The `ricemath.expmath`
namespace calls the Rust core through the C library and one MEX gateway.
The binary package requires Octave 8 or later and matches the platform and Octave
ABI of its MEX file. It is built locally, not downloaded or published.

### Bits

The MEX passes typed arrays to the C library without reimplementing mathematics.
`test_replay.m` replays Rust fixture results, comparing floats by IEEE bit pattern,
integers exactly, and errors by code and detail fields. The gate produces the TSV
using the Rust `fixture_results` example and sets `RICEMATH_EXPMATH_RESULTS`.
Floating work stays in the Rust core using `libm`, including single precision;
native MATLAB transcendental functions are not the reference for equal bits.

### Lint and tests

`tools/gate.sh` checks generated files with
`python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style matlab`,
`mh_lint matlab` and `mh_metric --ci matlab` when installed, and lints the
gateway C with GCC, clang-tidy and cppcheck when available. It builds the MEX
with `mkoctfile --mex` and runs every `matlab/tests/test_*.m` through
`matlab/tests/run_tests.m`, including the fixture replay. After building the MEX,
run the focused checks with:

```sh
octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); test_docs(); test_pkg();"
```

`test_docs.m` checks the script block byte for byte and each output line, including
a negative test that changes an output line and requires its number in the error.
It also checks the API inventory. `test_pkg.m` builds and installs in a temporary
prefix and package list, loads the installed binding without checkout paths,
calls it, uninstalls it and removes temporary folders with `onCleanup`.
Package state is isolated in a child Octave process.
Lint exceptions require a reason and the smallest scope:
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`.
