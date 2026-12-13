# C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

This page describes the C library `capi/`. It is a thin C layer over the Rust crate. It has no formulas of its own, and each result has the bits of the corresponding Rust result. The Rust core has no unsafe code. Unsafe code is only at the C boundary.

## Install

The C library is in this repository. It is in no package registry. Build the static and shared libraries from a checkout, in the repository root:

```sh
cargo build --release -p ricemath-expmath-capi
```

- You need a Rust toolchain and a C compiler. Linux is the platform that the gate tests.
- The header is `capi/include/ricemath_expmath.h`. The import line is `#include "ricemath_expmath.h"`. The header also works in C++: it has `extern "C"` guards.

Compile a caller named `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and select its directory at run time:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_expmath_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

A program that gets a result:

```c
#include <stdio.h>
#include "ricemath_expmath.h"

int main(void) {
    int64_t p;
    uint32_t q;
    rm_expmath_error_detail detail;
    int32_t rc = rm_expmath_best_rational(3.141592653589793, 200, &p, &q, &detail);
    if (rc != RM_EXPMATH_OK) {
        printf("error %d: %s\n", (int)rc, detail.reason);
        return 1;
    }
    printf("%lld/%u\n", (long long)p, (unsigned)q);
    return 0;
}
```

```text
355/113
```

A program that shows an error:

```c
#include <stdio.h>
#include "ricemath_expmath.h"

int main(void) {
    uint64_t x, y;
    rm_expmath_error_detail detail;
    int32_t rc = rm_expmath_pell(4, &x, &y, &detail);
    if (rc != RM_EXPMATH_OK) {
        printf("code %d, kind %s, %s: %s\n", (int)rc, rm_expmath_error_kind_name(rc), detail.field, detail.reason);
        return 0;
    }
    return 1;
}
```

```text
code 257, kind invalid_input, n: must not be a perfect square
```

A longer C99 program, [capi/examples/example.c](https://github.com/ricemath/ricemath-expmath/blob/main/capi/examples/example.c), prints:

<!-- expected output of capi/examples/example.c -->
```text
pi: 3.1415926535897931
pi dd: 3.1415926535897931 1.2246467991473532e-16
cf: 8 0 3 7 15 1 292 1 1 1
rational: 355/113
pell: 1766319049 226153980
poly: -2 0 1
pi f32: 3.14159274
error: 257 1 invalid_input 0 n: must not be a perfect square
```

## Functions

`rm_expmath_<function>` is the `double` form. Append `_f32` for the `float` form. `constant_dd`, `convergents`, `sqrt_cf`, `pell` and `lll_reduce` have one form. The table shows the arguments in order, without the last argument `detail`. Every function returns an `int32_t` result code.

| Function | C arguments | Successful outputs |
| --- | --- | --- |
| [`cf_terms`](#cf_terms) | `double x, int64_t *terms, size_t terms_len, size_t *out_n, int32_t *out_complete` | the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short. |
| [`convergents`](#convergents) | `const int64_t *terms, size_t terms_len, int64_t *p, size_t p_len, int64_t *q, size_t q_len` | nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term. |
| [`cf_value`](#cf_value) | `const int64_t *terms, size_t terms_len, double *out` | the value as `f32` or `f64`, as you choose. |
| [`best_rational`](#best_rational) | `double x, uint32_t max_den, int64_t *out_p, uint32_t *out_q` | the numerator and the denominator, as a pair of whole numbers. |
| [`rational_within`](#rational_within) | `double x, double tol, int64_t *out_p, uint32_t *out_q` | the numerator and the denominator, as a pair of whole numbers. |
| [`sqrt_cf`](#sqrt_cf) | `uint64_t n, uint64_t *terms, size_t terms_len, uint64_t *out_a0, size_t *out_period` | the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period. |
| [`pell`](#pell) | `uint64_t n, uint64_t *out_x, uint64_t *out_y` | the pair (x, y), the smallest solution with y above 0. |
| [`pade`](#pade) | `const double *c, size_t c_len, double *num, size_t num_len, double *den, size_t den_len, double *work, size_t work_len` | nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1. |
| [`pade_eval`](#pade_eval) | `const double *num, size_t num_len, const double *den, size_t den_len, double x, double *out` | the value of the top divided by the bottom at `x`. |
| [`pslq`](#pslq) | `const double *x, size_t x_len, int64_t max_coeff, uint32_t max_iter, int64_t *rel, size_t rel_len, uint32_t *out` | the count of steps that the search took. `rel` holds the whole-number factors. |
| [`lll_reduce`](#lll_reduce) | `int64_t *basis, size_t basis_len, size_t dim, uint32_t *out` | the count of swaps made. `basis` holds the reduced vectors. |
| [`constant`](#constant) | `int32_t c, double *out` | the constant as `f32` or `f64`, as you choose. |
| [`constant_dd`](#constant_dd) | `int32_t c, double *out_hi, double *out_lo` | two `f64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`. |
| [`find_poly`](#find_poly) | `double x, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len` | nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2. |
| [`identify_linear`](#identify_linear) | `double x, const double *basis, size_t basis_len, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len` | nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero. |
| [`hermite_normal_form`](#hermite_normal_form) | `int64_t *a, size_t a_len, size_t cols, size_t *out` | the rank. The matrix `a` holds the staircase form. |
| [`smith_normal_form`](#smith_normal_form) | `int64_t *a, size_t a_len, size_t cols, int64_t *diag, size_t diag_len, size_t *out` | the rank and the invariant factors. |
| [`integer_kernel`](#integer_kernel) | `const int64_t *a, size_t a_len, size_t cols, int64_t *kernel, size_t kernel_len, size_t *out` | the dimension of the kernel, and the rows of its basis. |
| [`solve_integer`](#solve_integer) | `const int64_t *a, size_t a_len, size_t cols, const int64_t *b, size_t b_len, int64_t *x, size_t x_len` | the whole-number solution. |
| [`series_reciprocal`](#series_reciprocal) | `const double *f, size_t f_len, double *out, size_t out_len` | the first factors of 1/f, from the lowest power up. |
| [`series_exp`](#series_exp) | `const double *f, size_t f_len, double *out, size_t out_len` | the first factors of exp(f), from the lowest power up. |
| [`series_log`](#series_log) | `const double *f, size_t f_len, double *out, size_t out_len` | the first factors of log(f), from the lowest power up. |
| [`quadratic_cf`](#quadratic_cf) | `int64_t p, int64_t q, uint64_t d, int64_t *terms, size_t terms_len, size_t *out_k, size_t *out_period` | the length of the non-repeating part, the length of the repeating part, and the terms (cut to the list length). |
| [`pell_negative`](#pell_negative) | `uint64_t n, uint64_t *out_x, uint64_t *out_y` | the pair (x, y), the smallest solution. |
| [`pell_nth`](#pell_nth) | `uint64_t n, uint32_t k, uint64_t *out_x, uint64_t *out_y` | the pair (x, y) of the k-th solution. |
| [`pell_general`](#pell_general) | `uint64_t n, int64_t c, uint64_t *out, size_t out_len, size_t *out_count` | the count of pairs, and the pairs (x, y). The count is the full count, even when the list is short. |
| [`pell_general_next`](#pell_general_next) | `uint64_t n, uint64_t x, uint64_t y, uint64_t *out_x, uint64_t *out_y` | the next pair (x, y). |
| [`farey_neighbors`](#farey_neighbors) | `int64_t p, uint32_t q, uint32_t n, int64_t *left_num, uint32_t *left_den, int64_t *right_num, uint32_t *right_den` | the left fraction and the right fraction. |
| [`simplest_between`](#simplest_between) | `int64_t p1, uint32_t q1, int64_t p2, uint32_t q2, int64_t *out_p, uint32_t *out_q` | the numerator and the denominator of the simplest fraction. |

Each example below is the body of `main`. The program starts with `#include <stdio.h>`, `#include <inttypes.h>` and `#include "ricemath_expmath.h"`. It declares `rm_expmath_error_detail detail;` and `int32_t rc;` first. An example prints the text that follows it.

### `cf_terms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:**

  ```c
  int32_t rm_expmath_cf_terms(double x, int64_t *terms, size_t terms_len, size_t *out_n, int32_t *out_complete, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_cf_terms_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `double` | none | the number to expand (`f32` or `f64`, no unit). | It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. |
  | `terms` | `int64_t *` | none | an empty list that the function fills. Output; you own the storage. | Not null. It must have room for at least 1 term. |
  | `terms_len` | `size_t` | count | The number of entries of `terms`. | whole number, 0 or more |
  | `out_n` | `size_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_complete` | `int32_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.. In words: the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t t[4];
  size_t n, i;
  int32_t done;
  rc = rm_expmath_cf_terms(0.75, t, 4, &n, &done, &detail);
  printf("%d %zu %d", (int)rc, n, (int)done);
  for (i = 0; i < n; i++) printf(" %lld", (long long)t[i]);
  printf("\n");
  ```

  ```text
  0 3 1 0 1 3
  ```

- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### `convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:**

  ```c
  int32_t rm_expmath_convergents(const int64_t *terms, size_t terms_len, int64_t *p, size_t p_len, int64_t *q, size_t q_len, rm_expmath_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `const int64_t *` | none | the continued-fraction terms (whole numbers). Input; you own it. | Not null. It must hold at least 1 term. After the first term, each term must be 1 or more. |
  | `terms_len` | `size_t` | count | The number of entries of `terms`. | whole number, 0 or more |
  | `p` | `int64_t *` | none | a list for the numerators. Output; you own the storage. | Not null. It must have one entry for each term. |
  | `p_len` | `size_t` | count | The number of entries of `p`. | whole number, 0 or more |
  | `q` | `int64_t *` | count | a list for the denominators. Output; you own the storage. | Not null. It must have one entry for each term. |
  | `q_len` | `size_t` | count | The number of entries of `q`. | whole number, 0 or more |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.. In words: nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t t[3] = {3, 7, 15}, p[3], q[3];
  size_t i;
  rc = rm_expmath_convergents(t, 3, p, 3, q, 3, &detail);
  printf("%d", (int)rc);
  for (i = 0; i < 3; i++) printf(" %lld/%lld", (long long)p[i], (long long)q[i]);
  printf("\n");
  ```

  ```text
  0 3/1 22/7 333/106
  ```

- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### `cf_value`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:**

  ```c
  int32_t rm_expmath_cf_value(const int64_t *terms, size_t terms_len, double *out, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_cf_value_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `const int64_t *` | none | the continued-fraction terms (whole numbers). Input; you own it. | Not null. It must hold at least 1 term. After the first term, each term must be 1 or more. |
  | `terms_len` | `size_t` | count | The number of entries of `terms`. | whole number, 0 or more |
  | `out` | `double *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the value as `f32` or `f64`, as you choose.. In words: the value as `f32` or `f64`, as you choose.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `terms` is empty or has a term below 1 after the first; or the value is not finite. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t t[4] = {3, 7, 15, 1};
  double v;
  rc = rm_expmath_cf_value(t, 4, &v, &detail);
  printf("%d %.17g\n", (int)rc, v);
  ```

  ```text
  0 3.1415929203539825
  ```

- **Method:** It works from the last term back to the first, with one division for each term.

### `best_rational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:**

  ```c
  int32_t rm_expmath_best_rational(double x, uint32_t max_den, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_best_rational_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `double` | none | the number to approximate (`f32` or `f64`, no unit). | It must be finite. |
  | `max_den` | `uint32_t` | count | the largest denominator allowed (whole number). | It must be from 1 up to 2^31. |
  | `out_p` | `int64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_q` | `uint32_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the numerator and the denominator, as a pair of whole numbers.. In words: the numerator and the denominator, as a pair of whole numbers.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t p;
  uint32_t q;
  rc = rm_expmath_best_rational(3.141592653589793, 200, &p, &q, &detail);
  printf("%d %lld/%u\n", (int)rc, (long long)p, (unsigned)q);
  ```

  ```text
  0 355/113
  ```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### `rational_within`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:**

  ```c
  int32_t rm_expmath_rational_within(double x, double tol, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_rational_within_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `double` | none | the number to approximate (`f32` or `f64`, no unit). | It must be finite. |
  | `tol` | `double` | none | the largest error that you accept, same type as `x`. | It must be finite and from 2^-30 to 2^30. |
  | `out_p` | `int64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_q` | `uint32_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the numerator and the denominator, as a pair of whole numbers.. In words: the numerator and the denominator, as a pair of whole numbers.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t p;
  uint32_t q;
  rc = rm_expmath_rational_within(3.141592653589793, 0.001, &p, &q, &detail);
  printf("%d %lld/%u\n", (int)rc, (long long)p, (unsigned)q);
  ```

  ```text
  0 201/64
  ```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

### `sqrt_cf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:**

  ```c
  int32_t rm_expmath_sqrt_cf(uint64_t n, uint64_t *terms, size_t terms_len, uint64_t *out_a0, size_t *out_period, rm_expmath_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `uint64_t` | count | the whole number (0 to 2^64 minus 1). | none |
  | `terms` | `uint64_t *` | none | a list that the function fills with the repeating terms. Output; you own the storage. | Not null. It may be empty or short. |
  | `terms_len` | `size_t` | count | The number of entries of `terms`. | whole number, 0 or more |
  | `out_a0` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_period` | `size_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.. In words: the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.
- **Errors:** No core error. A null pointer gives kind 3 (`null_pointer`). Pass a non-null pointer.
- **Example:**

  ```c
  uint64_t t[4], a0;
  size_t period, i;
  rc = rm_expmath_sqrt_cf(7, t, 4, &a0, &period, &detail);
  printf("%d %llu %zu", (int)rc, (unsigned long long)a0, period);
  for (i = 0; i < period; i++) printf(" %llu", (unsigned long long)t[i]);
  printf("\n");
  ```

  ```text
  0 2 4 1 1 1 4
  ```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:**

  ```c
  int32_t rm_expmath_pell(uint64_t n, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `uint64_t` | count | the whole number in the equation (0 to 2^64 minus 1). | It must not be a perfect square. |
  | `out_x` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_y` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the pair (x, y), the smallest solution with y above 0.. In words: the pair (x, y), the smallest solution with y above 0.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  uint64_t x, y;
  rc = rm_expmath_pell(61, &x, &y, &detail);
  printf("%d %llu %llu\n", (int)rc, (unsigned long long)x, (unsigned long long)y);
  ```

  ```text
  0 1766319049 226153980
  ```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:**

  ```c
  int32_t rm_expmath_pade(const double *c, size_t c_len, double *num, size_t num_len, double *den, size_t den_len, double *work, size_t work_len, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_pade_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `const double *` | none | the series factors, from the lowest power up (`f32` or `f64`, no unit). Input; you own it. | Not null. It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. |
  | `c_len` | `size_t` | count | The number of entries of `c`. | whole number, 0 or more |
  | `num` | `double *` | none | a list for the top polynomial. Output; you own the storage. | Not null. It must not be empty. |
  | `num_len` | `size_t` | count | The number of entries of `num`. | whole number, 0 or more |
  | `den` | `double *` | none | a list for the bottom polynomial. Output; you own the storage. | Not null. It must not be empty. |
  | `den_len` | `size_t` | count | The number of entries of `den`. | whole number, 0 or more |
  | `work` | `double *` | none | a scratch list. Output; you own the storage. | Not null. It needs at least M times (M + 1) entries. |
  | `work_len` | `size_t` | count | The number of entries of `work`. | whole number, 0 or more |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.. In words: nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  double c[3] = {1, 1, 0.5}, num[2], den[2], work[2];
  rc = rm_expmath_pade(c, 3, num, 2, den, 2, work, 2, &detail);
  printf("%d %.17g %.17g | %.17g %.17g\n", (int)rc, num[0], num[1], den[0], den[1]);
  ```

  ```text
  0 1 0.5 | 1 -0.5
  ```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `pade_eval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:**

  ```c
  int32_t rm_expmath_pade_eval(const double *num, size_t num_len, const double *den, size_t den_len, double x, double *out, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_pade_eval_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `num` | `const double *` | none | the top polynomial factors, from the lowest power up. Input; you own it. | Not null. It must be finite and not empty. |
  | `num_len` | `size_t` | count | The number of entries of `num`. | whole number, 0 or more |
  | `den` | `const double *` | none | the bottom polynomial factors, from the lowest power up. Input; you own it. | Not null. It must be finite and not empty. |
  | `den_len` | `size_t` | count | The number of entries of `den`. | whole number, 0 or more |
  | `x` | `double` | none | the point (same type, no unit). | It must be finite. |
  | `out` | `double *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the value of the top divided by the bottom at `x`.. In words: the value of the top divided by the bottom at `x`.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  double num[2] = {1, 0.5}, den[2] = {1, -0.5}, v;
  rc = rm_expmath_pade_eval(num, 2, den, 2, 0.5, &v, &detail);
  printf("%d %.17g\n", (int)rc, v);
  ```

  ```text
  0 1.6666666666666667
  ```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:**

  ```c
  int32_t rm_expmath_pslq(const double *x, size_t x_len, int64_t max_coeff, uint32_t max_iter, int64_t *rel, size_t rel_len, uint32_t *out, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_pslq_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *` | none | the numbers (`f32` or `f64`, no unit). Input; you own it. | Not null. There must be 2 to 8, all finite. |
  | `x_len` | `size_t` | count | The number of entries of `x`. | whole number, 0 or more |
  | `max_coeff` | `int64_t` | none | the largest whole-number factor that you accept. | It must be 1 or more. |
  | `max_iter` | `uint32_t` | count | the most steps that the search may take (whole number). | none |
  | `rel` | `int64_t *` | none | a list for the answer. Output; you own the storage. | Not null. It must have one entry for each number in `x`. |
  | `rel_len` | `size_t` | count | The number of entries of `rel`. | whole number, 0 or more |
  | `out` | `uint32_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the count of steps that the search took. `rel` holds the whole-number factors.. In words: the count of steps that the search took. `rel` holds the whole-number factors.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  double x[3] = {0.6931471805599453, 1.0986122886681098, 1.791759469228055};
  int64_t rel[3];
  uint32_t steps;
  size_t i;
  rc = rm_expmath_pslq(x, 3, 1000, 1000, rel, 3, &steps, &detail);
  printf("%d", (int)rc);
  for (i = 0; i < 3; i++) printf(" %lld", (long long)rel[i]);
  printf("\n");
  ```

  ```text
  0 1 1 -1
  ```

- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### `lll_reduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:**

  ```c
  int32_t rm_expmath_lll_reduce(int64_t *basis, size_t basis_len, size_t dim, uint32_t *out, rm_expmath_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `basis` | `int64_t *` | none | the vectors, one after the other, as whole numbers. Output; you own the storage. | Not null. Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. |
  | `basis_len` | `size_t` | count | The number of entries of `basis`. | whole number, 0 or more |
  | `dim` | `size_t` | count | the length of each vector. | It must be from 1 to 8. |
  | `out` | `uint32_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the count of swaps made. `basis` holds the reduced vectors.. In words: the count of swaps made. `basis` holds the reduced vectors.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t b[4] = {201, 37, 1648, 297};
  uint32_t swaps;
  size_t i;
  rc = rm_expmath_lll_reduce(b, 4, 2, &swaps, &detail);
  printf("%d", (int)rc);
  for (i = 0; i < 4; i++) printf(" %lld", (long long)b[i]);
  printf("\n");
  ```

  ```text
  0 1 32 40 1
  ```

- **Method:** It runs the LLL method with exact whole numbers.

### `constant`

- **In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.
- **Call:**

  ```c
  int32_t rm_expmath_constant(int32_t c, double *out, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_constant_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `int32_t` | none | the name of the constant, from the list | none |
  | `out` | `double *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the constant as `f32` or `f64`, as you choose.. In words: the constant as `f32` or `f64`, as you choose.
- **Errors:** No core error. A null pointer gives kind 3 (`null_pointer`). Pass a non-null pointer.
- **Example:**

  ```c
  double v;
  rc = rm_expmath_constant(RM_EXPMATH_CONSTANT_E, &v, &detail);
  printf("%d %.17g\n", (int)rc, v);
  ```

  ```text
  0 2.7182818284590451
  ```

- **Method:** It reads a table of values that were set once, and rounds to the type that you choose.

### `constant_dd`

- **In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.
- **Call:**

  ```c
  int32_t rm_expmath_constant_dd(int32_t c, double *out_hi, double *out_lo, rm_expmath_error_detail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `int32_t` | none | the name of the constant, from the list `Constant` (see `constant`). | none |
  | `out_hi` | `double *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_lo` | `double *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: two `f64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`.. In words: two `f64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`.
- **Errors:** No core error. A null pointer gives kind 3 (`null_pointer`). Pass a non-null pointer.
- **Example:**

  ```c
  double hi, lo;
  rc = rm_expmath_constant_dd(RM_EXPMATH_CONSTANT_PI, &hi, &lo, &detail);
  printf("%d %.17g %.17g\n", (int)rc, hi, lo);
  ```

  ```text
  0 3.1415926535897931 1.2246467991473532e-16
  ```

- **Method:** It reads a table of values that were set once. `hi` is the nearest `f64` and `lo` is the rest.

### `find_poly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:**

  ```c
  int32_t rm_expmath_find_poly(double x, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_find_poly_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `double` | none | the number (`f32` or `f64`, no unit). | It must be finite. |
  | `max_coeff` | `int64_t` | none | the largest factor that you accept. | It must be 1 or more. |
  | `max_iter` | `uint32_t` | count | the most steps that the search may take (whole number). | none |
  | `coeffs` | `int64_t *` | none | a list for the factors, from the lowest power up. Output; you own the storage. | Not null. It must have 2 to 8 entries. The length sets the highest power plus 1. |
  | `coeffs_len` | `size_t` | count | The number of entries of `coeffs`. | whole number, 0 or more |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.. In words: nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t c[3];
  size_t i;
  rc = rm_expmath_find_poly(1.4142135623730951, 100, 1000, c, 3, &detail);
  printf("%d", (int)rc);
  for (i = 0; i < 3; i++) printf(" %lld", (long long)c[i]);
  printf("\n");
  ```

  ```text
  0 -2 0 1
  ```

- **Method:** It runs PSLQ on the powers of `x`.

### `identify_linear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:**

  ```c
  int32_t rm_expmath_identify_linear(double x, const double *basis, size_t basis_len, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_identify_linear_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `double` | none | the number (`f32` or `f64`, no unit). | It must be finite. |
  | `basis` | `const double *` | none | the known numbers. Input; you own it. | Not null. There must be 1 to 7, all finite. |
  | `basis_len` | `size_t` | count | The number of entries of `basis`. | whole number, 0 or more |
  | `max_coeff` | `int64_t` | none | the largest factor that you accept. | It must be 1 or more. |
  | `max_iter` | `uint32_t` | count | the most steps that the search may take (whole number). | none |
  | `coeffs` | `int64_t *` | none | a list for the factors. Output; you own the storage. | Not null. It must have one entry for `x` and one for each known number, so 2 to 8 entries. |
  | `coeffs_len` | `size_t` | count | The number of entries of `coeffs`. | whole number, 0 or more |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.. In words: nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  double basis[1] = {3.141592653589793};
  int64_t c[2];
  size_t i;
  rc = rm_expmath_identify_linear(6.783185307179586, basis, 1, 100, 1000, c, 2, &detail);
  printf("%d", (int)rc);
  for (i = 0; i < 2; i++) printf(" %lld", (long long)c[i]);
  printf("\n");
  ```

  ```text
  2 140728027118624 0
  ```

- **Method:** It runs PSLQ on `x`, the number 1 and the known numbers.

### `hermite_normal_form`

- **In plain words:** Brings a grid of whole numbers to a staircase form that has the same rows in its span, and tells you the rank. Use it when you want a standard form of an integer matrix.
- **Call:**

  ```c
  int32_t rm_expmath_hermite_normal_form(int64_t *a, size_t a_len, size_t cols, size_t *out, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_hermite_normal_form_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `int64_t *` | none | the matrix, row by row (whole numbers). Output; you own the storage. | Not null |
  | `a_len` | `size_t` | count | The number of entries of `a`. | whole number, 0 or more |
  | `cols` | `size_t` | count | the number of columns (count). | none |
  | `out` | `size_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the rank. The matrix `a` holds the staircase form.. In words: the rank. The matrix `a` holds the staircase form.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t a[4] = {2, 4, 6, 8};
  size_t rank, i;
  rc = rm_expmath_hermite_normal_form(a, 4, 2, &rank, &detail);
  printf("%d %zu", (int)rc, rank);
  for (i = 0; i < 4; i++) printf(" %lld", (long long)a[i]);
  printf("\n");
  ```

  ```text
  0 2 2 0 0 4
  ```

- **Method:** It uses exact whole-number row operations.

### `smith_normal_form`

- **In plain words:** Reduces a grid of whole numbers to its diagonal form and gives the invariant factors. Use it to see the structure of an integer matrix.
- **Call:**

  ```c
  int32_t rm_expmath_smith_normal_form(int64_t *a, size_t a_len, size_t cols, int64_t *diag, size_t diag_len, size_t *out, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_smith_normal_form_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `int64_t *` | none | the matrix, row by row (whole numbers). Output; you own the storage. | Not null |
  | `a_len` | `size_t` | count | The number of entries of `a`. | whole number, 0 or more |
  | `cols` | `size_t` | count | the number of columns (count). | none |
  | `diag` | `int64_t *` | none | See the plain words above. Output; you own the storage. | Not null |
  | `diag_len` | `size_t` | count | the number of diagonal entries to write (count). | none |
  | `out` | `size_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the rank and the invariant factors.. In words: the rank and the invariant factors.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t a[4] = {2, 4, 6, 8}, d[2];
  size_t rank, i;
  rc = rm_expmath_smith_normal_form(a, 4, 2, d, 2, &rank, &detail);
  printf("%d %zu", (int)rc, rank);
  for (i = 0; i < 2; i++) printf(" %lld", (long long)d[i]);
  printf("\n");
  ```

  ```text
  0 2 2 4
  ```

- **Method:** It uses exact whole-number row and column operations.

### `integer_kernel`

- **In plain words:** Finds whole-number vectors that the matrix turns into zero. Use it to find whole-number solutions of a system that has zero on the right side.
- **Call:**

  ```c
  int32_t rm_expmath_integer_kernel(const int64_t *a, size_t a_len, size_t cols, int64_t *kernel, size_t kernel_len, size_t *out, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_integer_kernel_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `const int64_t *` | none | the matrix, row by row (whole numbers). Input; you own it. | Not null |
  | `a_len` | `size_t` | count | The number of entries of `a`. | whole number, 0 or more |
  | `cols` | `size_t` | count | the number of columns (count). | none |
  | `kernel` | `int64_t *` | none | See the plain words above. Output; you own the storage. | Not null |
  | `kernel_len` | `size_t` | count | the size of the list for the kernel (count). | It must be at least cols times cols. |
  | `out` | `size_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the dimension of the kernel, and the rows of its basis.. In words: the dimension of the kernel, and the rows of its basis.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t a[3] = {1, 1, 1}, k[9];
  size_t rank, i;
  rc = rm_expmath_integer_kernel(a, 3, 3, k, 9, &rank, &detail);
  printf("%d %zu", (int)rc, rank);
  for (i = 0; i < 9; i++) printf(" %lld", (long long)k[i]);
  printf("\n");
  ```

  ```text
  0 2 1 0 -1 0 1 -1 0 0 0
  ```

- **Method:** It uses exact whole-number elimination.

### `solve_integer`

- **In plain words:** Finds whole numbers x that solve the linear system A x = b. Use it when only whole-number answers count.
- **Call:**

  ```c
  int32_t rm_expmath_solve_integer(const int64_t *a, size_t a_len, size_t cols, const int64_t *b, size_t b_len, int64_t *x, size_t x_len, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_solve_integer_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `const int64_t *` | none | the matrix, row by row (whole numbers). Input; you own it. | Not null |
  | `a_len` | `size_t` | count | The number of entries of `a`. | whole number, 0 or more |
  | `cols` | `size_t` | count | the number of columns (count). | none |
  | `b` | `const int64_t *` | none | the right side (whole numbers). Input; you own it. | Not null |
  | `b_len` | `size_t` | count | The number of entries of `b`. | whole number, 0 or more |
  | `x` | `int64_t *` | none | See the plain words above. Output; you own the storage. | Not null |
  | `x_len` | `size_t` | count | the length of the answer (count). | none |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the whole-number solution.. In words: the whole-number solution.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t a[4] = {1, 0, 0, 1}, b[2] = {3, 4}, x[2];
  size_t i;
  rc = rm_expmath_solve_integer(a, 4, 2, b, 2, x, 2, &detail);
  printf("%d", (int)rc);
  for (i = 0; i < 2; i++) printf(" %lld", (long long)x[i]);
  printf("\n");
  ```

  ```text
  0 3 4
  ```

- **Method:** It uses exact whole-number elimination.

### `series_reciprocal`

- **In plain words:** Gives the first terms of 1 divided by a power series. Use it to invert a series that you know by its factors.
- **Call:**

  ```c
  int32_t rm_expmath_series_reciprocal(const double *f, size_t f_len, double *out, size_t out_len, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_series_reciprocal_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `const double *` | none | the series factors, from the lowest power up (finite). Input; you own it. | Not null. `f[0]` must not be 0. The output length must be from 1 to 32, and `f` needs at least that many entries. |
  | `f_len` | `size_t` | count | The number of entries of `f`. | whole number, 0 or more |
  | `out` | `double *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_len` | `size_t` | count | The number of entries of `out`. | whole number, 0 or more |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the first factors of 1/f, from the lowest power up.. In words: the first factors of 1/f, from the lowest power up.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: the output length is outside 1 to 32, `f` is too short or not finite, `f[0]` is 0, or a result is not finite. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  double f[4] = {1, -1, 0, 0}, o[4];
  rc = rm_expmath_series_reciprocal(f, 4, o, 4, &detail);
  printf("%d %.17g %.17g %.17g %.17g\n", (int)rc, o[0], o[1], o[2], o[3]);
  ```

  ```text
  0 1 1 1 1
  ```

- **Method:** It uses the recurrence for the inverse of a power series.

### `series_exp`

- **In plain words:** Gives the first terms of e to the power of a power series. Use it when you need the series of an exponential.
- **Call:**

  ```c
  int32_t rm_expmath_series_exp(const double *f, size_t f_len, double *out, size_t out_len, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_series_exp_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `const double *` | none | the series factors, from the lowest power up (finite). Input; you own it. | Not null. The output length must be from 1 to 32, and `f` needs at least that many entries. |
  | `f_len` | `size_t` | count | The number of entries of `f`. | whole number, 0 or more |
  | `out` | `double *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_len` | `size_t` | count | The number of entries of `out`. | whole number, 0 or more |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the first factors of exp(f), from the lowest power up.. In words: the first factors of exp(f), from the lowest power up.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: the output length is outside 1 to 32, `f` is too short or not finite, or a result is not finite. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  double f[4] = {0, 1, 0, 0}, o[4];
  rc = rm_expmath_series_exp(f, 4, o, 4, &detail);
  printf("%d %.17g %.17g %.17g %.17g\n", (int)rc, o[0], o[1], o[2], o[3]);
  ```

  ```text
  0 1 1 0.5 0.16666666666666666
  ```

- **Method:** It uses the recurrence for the exponential of a power series.

### `series_log`

- **In plain words:** Gives the first terms of the natural logarithm of a power series. Use it when you need the series of a logarithm.
- **Call:**

  ```c
  int32_t rm_expmath_series_log(const double *f, size_t f_len, double *out, size_t out_len, rm_expmath_error_detail *detail);
  ```

  Single precision: `rm_expmath_series_log_f32` has the same arguments. Each `double` becomes `float`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `const double *` | none | the series factors, from the lowest power up (finite). Input; you own it. | Not null. `f[0]` must be above 0. The output length must be from 1 to 32, and `f` needs at least that many entries. |
  | `f_len` | `size_t` | count | The number of entries of `f`. | whole number, 0 or more |
  | `out` | `double *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_len` | `size_t` | count | The number of entries of `out`. | whole number, 0 or more |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the first factors of log(f), from the lowest power up.. In words: the first factors of log(f), from the lowest power up.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: the output length is outside 1 to 32, `f` is too short or not finite, `f[0]` is not above 0, or a result is not finite. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  double f[4] = {1, 1, 0, 0}, o[4];
  rc = rm_expmath_series_log(f, 4, o, 4, &detail);
  printf("%d %.17g %.17g %.17g %.17g\n", (int)rc, o[0], o[1], o[2], o[3]);
  ```

  ```text
  0 0 1 -0.5 0.33333333333333331
  ```

- **Method:** It uses the recurrence for the logarithm of a power series.

### `quadratic_cf`

- **In plain words:** Gives the continued fraction of (p + the square root of d) divided by q. Use it to see the pattern of a quadratic irrational number.
- **Call:**

  ```c
  int32_t rm_expmath_quadratic_cf(int64_t p, int64_t q, uint64_t d, int64_t *terms, size_t terms_len, size_t *out_k, size_t *out_period, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_quadratic_cf_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `int64_t` | none | whole numbers of the formula. | none |
  | `q` | `int64_t` | count | whole numbers of the formula. | none |
  | `d` | `uint64_t` | none | the whole number under the root. | none |
  | `terms` | `int64_t *` | none | See the plain words above. Output; you own the storage. | Not null |
  | `terms_len` | `size_t` | count | how many terms to write (count). | none |
  | `out_k` | `size_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_period` | `size_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the length of the non-repeating part, the length of the repeating part, and the terms (cut to the list length).. In words: the length of the non-repeating part, the length of the repeating part, and the terms (cut to the list length).
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t t[4];
  size_t k, period, i;
  rc = rm_expmath_quadratic_cf(0, 1, 7, t, 4, &k, &period, &detail);
  printf("%d %zu %zu", (int)rc, k, period);
  for (i = 0; i < 4; i++) printf(" %lld", (long long)t[i]);
  printf("\n");
  ```

  ```text
  0 1 4 2 1 1 1
  ```

- **Method:** It uses exact whole-number steps of the continued fraction.

### `pell_negative`

- **In plain words:** Solves x times x minus n times y times y equal to minus 1 with the smallest whole numbers. Use it for the negative Pell equation.
- **Call:**

  ```c
  int32_t rm_expmath_pell_negative(uint64_t n, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_pell_negative_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `uint64_t` | count | the whole number in the equation (0 to 2^64 minus 1). | none |
  | `out_x` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_y` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the pair (x, y), the smallest solution.. In words: the pair (x, y), the smallest solution.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: `n` is a perfect square, or the equation has no solution for `n`. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  uint64_t x, y;
  rc = rm_expmath_pell_negative(13, &x, &y, &detail);
  printf("%d %llu %llu\n", (int)rc, (unsigned long long)x, (unsigned long long)y);
  ```

  ```text
  0 18 5
  ```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents.

### `pell_nth`

- **In plain words:** Gives the k-th positive solution of the Pell equation. Use it when you need more than the smallest solution.
- **Call:**

  ```c
  int32_t rm_expmath_pell_nth(uint64_t n, uint32_t k, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_pell_nth_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `uint64_t` | count | the whole number in the equation. | none |
  | `k` | `uint32_t` | count | which solution you want (count). | none |
  | `out_x` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_y` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the pair (x, y) of the k-th solution.. In words: the pair (x, y) of the k-th solution.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  uint64_t x, y;
  rc = rm_expmath_pell_nth(2, 2, &x, &y, &detail);
  printf("%d %llu %llu\n", (int)rc, (unsigned long long)x, (unsigned long long)y);
  ```

  ```text
  0 17 12
  ```

- **Method:** It builds the solution from the smallest one with exact whole numbers.

### `pell_general`

- **In plain words:** Finds whole-number solutions of x times x minus n times y times y equal to c. Use it when the right side is not 1.
- **Call:**

  ```c
  int32_t rm_expmath_pell_general(uint64_t n, int64_t c, uint64_t *out, size_t out_len, size_t *out_count, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_pell_general_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `uint64_t` | count | the whole number in the equation. | none |
  | `c` | `int64_t` | none | the right side (whole number). | It must satisfy 0 < c times c < n. |
  | `out` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_len` | `size_t` | count | how many pairs the function may write (count). | none |
  | `out_count` | `size_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the count of pairs, and the pairs (x, y). The count is the full count, even when the list is short.. In words: the count of pairs, and the pairs (x, y). The count is the full count, even when the list is short.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  uint64_t out[4];
  size_t count;
  rc = rm_expmath_pell_general(7, 2, out, 2, &count, &detail);
  printf("%d %zu %llu,%llu %llu,%llu\n", (int)rc, count, (unsigned long long)out[0], (unsigned long long)out[1], (unsigned long long)out[2], (unsigned long long)out[3]);
  ```

  ```text
  0 1 3,1 140735301992224,0
  ```

- **Method:** It searches the classes of solutions with exact whole-number steps.

### `pell_general_next`

- **In plain words:** Gives the next solution of the equation in the same class as a solution that you have. Use it to walk along the solutions.
- **Call:**

  ```c
  int32_t rm_expmath_pell_general_next(uint64_t n, uint64_t x, uint64_t y, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_pell_general_next_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `uint64_t` | count | the whole number in the equation. | none |
  | `x` | `uint64_t` | none | a solution that you have (whole numbers). | none |
  | `y` | `uint64_t` | none | a solution that you have (whole numbers). | none |
  | `out_x` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_y` | `uint64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the next pair (x, y).. In words: the next pair (x, y).
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  uint64_t x, y;
  rc = rm_expmath_pell_general_next(2, 3, 2, &x, &y, &detail);
  printf("%d %llu %llu\n", (int)rc, (unsigned long long)x, (unsigned long long)y);
  ```

  ```text
  0 17 12
  ```

- **Method:** It multiplies by the smallest solution of the Pell equation.

### `farey_neighbors`

- **In plain words:** Gives the two fractions next to p/q in the Farey list of order n. Use it to find the closest fractions on each side when the bottom number is bounded.
- **Call:**

  ```c
  int32_t rm_expmath_farey_neighbors(int64_t p, uint32_t q, uint32_t n, int64_t *left_num, uint32_t *left_den, int64_t *right_num, uint32_t *right_den, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_farey_neighbors_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `int64_t` | none | the numerator (whole number). | none |
  | `q` | `uint32_t` | count | the denominator (count). | none |
  | `n` | `uint32_t` | count | the order of the list (count). | none |
  | `left_num` | `int64_t *` | none | See the plain words above. Output; you own the storage. | Not null |
  | `left_den` | `uint32_t *` | none | See the plain words above. Output; you own the storage. | Not null |
  | `right_num` | `int64_t *` | none | See the plain words above. Output; you own the storage. | Not null |
  | `right_den` | `uint32_t *` | none | See the plain words above. Output; you own the storage. | Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the left fraction and the right fraction.. In words: the left fraction and the right fraction.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t ln, rn;
  uint32_t ld, rd;
  rc = rm_expmath_farey_neighbors(1, 2, 5, &ln, &ld, &rn, &rd, &detail);
  printf("%d %lld/%u %lld/%u\n", (int)rc, (long long)ln, (unsigned)ld, (long long)rn, (unsigned)rd);
  ```

  ```text
  0 2/5 3/5
  ```

- **Method:** It uses the extended Euclid algorithm.

### `simplest_between`

- **In plain words:** Gives the fraction with the smallest bottom number that lies strictly between two fractions. Use it to find the simplest fraction in an interval.
- **Call:**

  ```c
  int32_t rm_expmath_simplest_between(int64_t p1, uint32_t q1, int64_t p2, uint32_t q2, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
  ```

  `rm_expmath_simplest_between_f32` has the same arguments. This function uses only whole numbers.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1` | `int64_t` | none | the first fraction (numerator, denominator). | none |
  | `q1` | `uint32_t` | count | the first fraction (numerator, denominator). | none |
  | `p2` | `int64_t` | none | the second fraction. | none |
  | `q2` | `uint32_t` | count | the second fraction. | none |
  | `out_p` | `int64_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `out_q` | `uint32_t *` | none | Where the function writes a result. Output; you own the storage. | Not null. Not null |
  | `detail` | `rm_expmath_error_detail *` | none | Where the library writes the error detail. | May be null. If it is not null, the library writes it. |

- **Result:** `int32_t` result code. 0 is success. On success: the numerator and the denominator of the simplest fraction.. In words: the numerator and the denominator of the simplest fraction.
- **Errors:** Kind 1 (`invalid_input`) or 2 (`no_value`). Cause: an argument is outside its domain. The `reason` text says which one. The code also holds the position of the argument. A null pointer gives kind 3. `detail->field` and `detail->reason` name the argument and the cause. Correct that argument.
- **Example:**

  ```c
  int64_t p;
  uint32_t q;
  rc = rm_expmath_simplest_between(1, 3, 1, 2, &p, &q, &detail);
  printf("%d %lld/%u\n", (int)rc, (long long)p, (unsigned)q);
  ```

  ```text
  0 2/5
  ```

- **Method:** It follows the continued fractions of both ends until they differ.

Three more functions have no `detail` argument:

- `int32_t rm_expmath_error_kind(int32_t code)` gives the low byte of a result code.
- `const char *rm_expmath_error_kind_name(int32_t code)` gives the name of the kind, or `unknown`.
- `const char *rm_expmath_version(void)` gives the core version string.

The strings are static and end with 0. Do not free them.

## Errors

Success is 0. An error is `kind + 256 * (position + 1)`. `position` is the zero-based position in the C parameter list. Inputs, lengths and output pointers all count. If no parameter applies, the code is the kind alone.
`code / 256 - 1` gives the position when the code has one. Example: `rm_expmath_pell(4, &x, &y, &detail)` rejects the perfect square `n`. The kind is 1 and `n` is parameter 0, so the code is 1 + 256 * (0 + 1) = 257.

| Kind | Name | Macro | When |
| --- | --- | --- | --- |
| 0 | `ok` | `RM_EXPMATH_OK` | The call worked. |
| 1 | `invalid_input` | `RM_EXPMATH_INVALID_INPUT` | An argument is outside its domain. Correct it. |
| 2 | `no_value` | `RM_EXPMATH_NO_VALUE` | No result exists, or it is not finite. |
| 3 | `null_pointer` | `RM_EXPMATH_NULL_POINTER` | A pointer is null. Pass a non-null pointer. |
| 4 | `panic` | `RM_EXPMATH_PANIC` | The library caught an internal error. |
| 5 | `unknown_error` | `RM_EXPMATH_UNKNOWN_ERROR` | An error of an unknown kind. |

### How to read the error detail

The reason and the name of the argument come back in the struct `rm_expmath_error_detail` that you pass as the last argument. The struct has 208 bytes:

| Member | C type | Meaning |
| --- | --- | --- |
| `code` | `int32_t` | The complete result code. |
| `set` | `uint32_t` | Validity bits. The library sets none of them today. |
| `expected`, `found`, `index` | `uint64_t` | Numeric fields. They stay 0. |
| `expected_value`, `found_value` | `double` | Numeric fields. They stay 0. |
| `field` | `char[32]` | The name of the argument, or empty. For a null pointer, the C pointer name. |
| `reason` | `char[128]` | The cause in words. |

`field` and `reason` are UTF-8, end with 0 and have zero bytes after the text. The fixed reasons are `the pointer is null`, `must be 0 to 11 (an RM_EXPMATH_CONSTANT_* code)` for a bad constant code, and `the library had an internal error` for a caught panic.

A null `detail` is allowed and never gives a null pointer error. If it is not null, the library writes the whole struct once for every call (all zero on success) and never reads it. It keeps no pointer to it. Use one struct for each call in progress.
Check the result code before you read the outputs. After an error, an output list can hold partial results. A single output value stays as it was.

The library keeps no state: there is no `last_error` function, and it does not allocate memory. Calls with different output storage and different detail structs can run at the same time.

## Number types

| Rust | C |
| --- | --- |
| `f64` | `double` |
| `f32` | `float` |
| `i64` | `int64_t` |
| `u64` | `uint64_t` |
| `u32` | `uint32_t` |
| `usize` | `size_t` |
| `bool` | `int32_t`, 0 or 1 |
| `Constant` | `int32_t`, an `RM_EXPMATH_CONSTANT_*` code |

The twelve constant codes are `RM_EXPMATH_CONSTANT_` followed by: `PI` 0, `E` 1, `LN2` 2, `LN10` 3, `SQRT2` 4, `SQRT3` 5, `GOLDEN_RATIO` 6, `EULER_GAMMA` 7, `CATALAN` 8, `ZETA3` 9, `KHINCHIN` 10, `GLAISHER` 11.

### Pointers and memory

- A list is a pointer followed by its length `<name>_len`. A length counts elements, not bytes.
- Every pointer argument except `detail` must not be null, even when the length is 0. An empty list is a non-null pointer with length 0. The first null pointer in parameter order gives kind 3 at its position, before any other check.
- A pointer must be aligned and valid for its length. Output storage must be writable. A buffer must fit in `isize` bytes. Buffers, outputs and the detail struct must not overlap.
- You own all storage. The library does not allocate and does not keep a pointer after the call.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-expmath/blob/main/docs/validation-report.json) compares the library with other tools. It has 1,235 rows for `f64` and 1,103 rows for `f32`.
Each row is one result. The tools are exact Python arithmetic or mpmath at 60 digits, independent calculations, and numpy or scipy at 64 bits.
Whole-number results are exact in every row. For a float result, the report gives the error in units of `eps * scale`. `eps` is the step between floats, and `scale` is the size of the result.
The largest error is in `pade`: 1.399e3 for `f64` and 1.585e2 for `f32`. Every other function has a smaller error.
A result of `pslq`, `find_poly` or `identify_linear` is a strong hint at the input precision. It is not a proof.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

### Unreleased

- Plain-language pages for the library and for each function, with a tested example for each function.

### 0.1.1 (2026-12-08)

- The C library: a static library, a shared library, a `no_std` static library, error codes without hidden state, caller-owned error details and the header `capi/include/ricemath_expmath.h`. Build it from a checkout.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

The header is generated by `python3 -I tools/gen_capi.py`. The gate checks it with `--check`.
The page examples run in the gate with `node --test capi/tests/page_examples.mjs`.

### no_std static library

Install the target as a toolchain setup step, then build:

```sh
cargo rustc --release -p ricemath-expmath-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The result is `target/thumbv7em-none-eabihf/release/libricemath_expmath_capi.a`.
Use the same header and link from firmware without `-ldl -lpthread -lm`.
The panic handler loops forever. Firmware must link only one Rust static library.
With `std`, a caught Rust panic returns kind `panic`. Without `std` there is no unwinding.
The gate builds this library when the target is installed, and it always compiles the `no_std` code on the host.
