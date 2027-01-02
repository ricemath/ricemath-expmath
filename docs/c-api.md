# ricemath-expmath, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

## Prebuilt archives

Prebuilt archives are on the releases page: https://github.com/ricemath/ricemath-expmath/releases
Each archive holds the C header, the shared library, the static library and the licence files.
The archive name is `ricemath-expmath-capi-<version>-<target>.tar.gz`.
On Windows, the archive name ends in `.zip`.

The supported targets are:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

The archives are:

| Archive | Processor | Use |
| --- | --- | --- |
| `ricemath-expmath-capi-<version>-<target>` | Any processor of the target (baseline) | Normal archive. Recommended. |
| `ricemath-expmath-capi-<version>-<target>-x86-64-v3` | x86-64-v3 | Linux and Windows on x86-64 only. |
| `ricemath-expmath-capi-<version>-<target>-x86-64-v4` | x86-64-v4 | Linux and Windows on x86-64 only. |

The target `aarch64-pc-windows-msvc` (Windows on ARM64) has the normal archive only.
The x86-64-v3 and x86-64-v4 archives give the same result bits as the normal archive.
They are built without fused multiply-add. A program from such an archive stops on a processor below its level.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The end of the text lists the levels that the processor supports.
If a release text says that an archive was built and not run, the build machine had no processor of that level, so the archive was not tested.

Each release has a file named `SHA256SUMS.txt`.
Download it with the archive. Then check the archive:

```sh
sha256sum -c SHA256SUMS.txt
```

## Install

Build from a checkout. The C library is in this repository, with no package registry release.
Use Rust 1.85 or later and a C99 compiler. The header also works in C++.
The commands below target Linux. They build static and shared libraries.
A bare-metal ARM build is described in Technical notes.
Other platform link commands are not supplied here.

```sh
git clone https://github.com/ricemath/ricemath-expmath.git
cd ricemath-expmath
cargo build --release -p ricemath-expmath-capi
```

Include `ricemath_expmath.h` in your program.
On Linux, compile a caller named `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and select its directory at run time:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_expmath_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names its short file name (`libricemath_expmath_capi.so` on Linux, `@rpath/libricemath_expmath_capi.dylib` on macOS), so a program finds it in a standard folder or through an rpath, not in the build folder.

## Quick start

Save this complete program as `prog.c` and use the compile command above:

```c
#include "ricemath_expmath.h"
#include <stdio.h>
#include <inttypes.h>
int main(void) {
    int64_t p;
    uint32_t q;
    rm_expmath_error_detail detail;
    int32_t code = rm_expmath_best_rational(3.14159, 1000, &p, &q, &detail);
    if (code != RM_EXPMATH_OK) {
        fprintf(stderr, "%s: %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("%" PRId64 "/%" PRIu32 "\n", p, q);
    return 0;
}
```

```text
355/113
```

This complete program shows an input error:

```c
#include "ricemath_expmath.h"
#include <stdio.h>
#include <inttypes.h>
int main(void) {
    uint64_t x = 0, y = 0;
    rm_expmath_error_detail detail;
    int32_t code = rm_expmath_pell(4, &x, &y, &detail);
    printf("%" PRId32 " %s %s: %s\n", code,
           rm_expmath_error_kind_name(code), detail.field, detail.reason);
    return code == RM_EXPMATH_OK;
}
```

```text
257 invalid_input n: must not be a perfect square
```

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

- **Finite:** a number that is neither NaN nor positive or negative infinity.
- **Matrix:** a grid of numbers in rows and columns. Row order stores one full row, then the next.
- **Coefficient:** a factor of a power in a polynomial or series. Increasing powers start with the constant term, then x, then x squared.
- **Coprime:** two whole numbers with no common factor above 1. A reduced fraction has a coprime numerator and denominator.
- **Singular system:** a set of equations with no unique solution.

## Functions


Function names below omit the common `rm_expmath_` prefix.
Each Call block gives the exact declaration from the header.
The input tables show the double form. In an `_f32` form, each double becomes float.
`T` in a result means double, or float for the `_f32` form.
Where an `_f32` declaration is shown, use it for single precision.
Integer-only `_f32` aliases have identical integer types and behavior.
All values have no physical unit. All storage belongs to the caller.
Function examples are fragments for `main`, with the three quick-start headers included.
They check the status before they read outputs. `NULL` disables error details.

[error_kind](#error_kind) | [error_kind_name](#error_kind_name) | [version](#version) | [constant](#constant) | [constant_dd](#constant_dd) | [cf_terms](#cf_terms) | [convergents](#convergents) | [cf_value](#cf_value) | [best_rational](#best_rational) | [rational_within](#rational_within) | [sqrt_cf](#sqrt_cf) | [pell](#pell) | [pade](#pade) | [pade_eval](#pade_eval) | [pslq](#pslq) | [lll_reduce](#lll_reduce) | [find_poly](#find_poly) | [identify_linear](#identify_linear) | [series_reciprocal](#series_reciprocal) | [series_exp](#series_exp) | [series_log](#series_log) | [hermite_normal_form](#hermite_normal_form) | [smith_normal_form](#smith_normal_form) | [integer_kernel](#integer_kernel) | [solve_integer](#solve_integer) | [pell_negative](#pell_negative) | [pell_nth](#pell_nth) | [pell_general_next](#pell_general_next) | [simplest_between](#simplest_between) | [farey_neighbors](#farey_neighbors) | [quadratic_cf](#quadratic_cf) | [pell_general](#pell_general)

### error_kind

**In plain words:** Reads the kind of error from a complete status code.

**Call:**

```c
int32_t rm_expmath_error_kind(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | `int32_t` | None | Full status code | Any int32_t value. |

**Result:** int32_t, the low byte of code.

**Errors:**

- None. No detail argument is used.

**Example:**

```c
printf("%" PRId32 "\n", rm_expmath_error_kind(257));
```

```text
1
```

**Method:** It takes the low byte of the status code.

### error_kind_name

**In plain words:** Gives the name of the kind of error in a complete status code.

**Call:**

```c
const char *rm_expmath_error_kind_name(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | `int32_t` | None | Full status code | Any int32_t value. |

**Result:** const char *, a static NUL-terminated name; unknown kinds give unknown. Do not free it.

**Errors:**

- None. No detail argument is used.

**Example:**

```c
printf("%s\n", rm_expmath_error_kind_name(257));
```

```text
invalid_input
```

**Method:** It maps the low byte to a fixed name.

### version

**In plain words:** Gives the version of the library that your program uses.

**Call:**

```c
const char *rm_expmath_version(void);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| None | void | None | No input | None |

**Result:** const char *, the static NUL-terminated core version string. Do not free it.

**Errors:**

- None. No detail argument is used.

**Example:**

```c
printf("%s\n", rm_expmath_version());
```

```text
0.1.2
```

**Method:** It returns the core version string.

### constant

**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.

**Call:**

```c
int32_t rm_expmath_constant(int32_t c, double *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_constant_f32(int32_t c, float *out, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `int32_t` | None | Constant code | Constant code 0 through 11. |
| `out` | `double *` | None | Output storage | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. `*out`: constant rounded to T. All outputs have no unit. Writable outputs: `out` (`double *`).

**Errors:**

- invalid_input: c is not a constant code from 0 through 11; use a listed code.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
double value;
if (rm_expmath_constant(RM_EXPMATH_CONSTANT_PI, &value, NULL) != RM_EXPMATH_OK) return 1;
printf("%.17g\n", value);
```

```text
3.1415926535897931
```

**Method:** It reads a table of values that were set once, and rounds to the type that you choose.

### constant_dd

**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

**Call:**

```c
int32_t rm_expmath_constant_dd(int32_t c, double *out_hi, double *out_lo, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `int32_t` | None | Constant code | Constant code 0 through 11. |
| `out_hi` | `double *` | None | Leading constant output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_lo` | `double *` | None | Constant remainder output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Double-double pair, hi and lo. All outputs have no unit. Writable outputs: `out_hi` (`double *`), `out_lo` (`double *`). Keep hi and lo separate to preserve the extra precision.

**Errors:**

- invalid_input: c is not a constant code from 0 through 11; use a listed code.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
double hi, lo;
if (rm_expmath_constant_dd(RM_EXPMATH_CONSTANT_PI, &hi, &lo, NULL) != RM_EXPMATH_OK) return 1;
printf("%.17g %.17g\n", hi, lo);
```

```text
3.1415926535897931 1.2246467991473532e-16
```

**Method:** It reads a table of values that were set once. `hi` is the nearest `f64` and `lo` is the rest.

### cf_terms

**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

**Call:**

```c
int32_t rm_expmath_cf_terms(double x, int64_t *terms, size_t terms_len, size_t *out_n, int32_t *out_complete, rm_expmath_error_detail *detail);
int32_t rm_expmath_cf_terms_f32(float x, int64_t *terms, size_t terms_len, size_t *out_n, int32_t *out_complete, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `double` | None | Value or solution coordinate | Finite; zero or 2^-62 <= abs(x) < 2^62. |
| `terms` | `int64_t *` | None | Continued-fraction terms | At least 1 entry. Caller owns the storage; must be non-null. |
| `terms_len` | `size_t` | None | Terms len | At least 1. |
| `out_n` | `size_t *` | None | Written term count | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_complete` | `int32_t *` | None | 1 if expansion ended, else 0 | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. First `*out_n` terms; complete is 1 if expansion ended, otherwise 0. All outputs have no unit. Writable outputs: `terms` (`int64_t *`), `out_n` (`size_t *`), `out_complete` (`int32_t *`).

**Errors:**

- invalid_input: x is nonfinite or terms is empty; provide a finite x and positive capacity.
- no_value: x is outside the exact range or a term overflows; use an x in range or another representation.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t terms[4]; size_t n; int32_t complete;
if (rm_expmath_cf_terms(3.14159, terms, 4, &n, &complete, NULL) != RM_EXPMATH_OK) return 1;
printf("%zu %" PRId32 " %" PRId64 " %" PRId64 " %" PRId64 " %" PRId64 "\n", n, complete, terms[0], terms[1], terms[2], terms[3]);
```

```text
4 0 3 7 15 1
```

**Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### convergents

**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

**Call:**

```c
int32_t rm_expmath_convergents(const int64_t *terms, size_t terms_len, int64_t *p, size_t p_len, int64_t *q, size_t q_len, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `terms` | `const int64_t *` | None | Continued-fraction terms | Nonempty; terms after the first are positive. Caller owns the storage; must be non-null. |
| `terms_len` | `size_t` | None | Terms len | Element count for terms, not bytes; must match valid storage. |
| `p` | `int64_t *` | None | Numerator or quadratic offset | Length equals terms length. Caller owns the storage; must be non-null. |
| `p_len` | `size_t` | None | Numerator count | Must equal terms_len. |
| `q` | `int64_t *` | None | Denominator or quadratic divisor | Length equals terms length. Caller owns the storage; must be non-null. |
| `q_len` | `size_t` | None | Denominator count | Must equal terms_len. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Numerators p and denominators q, one per term. All outputs have no unit. Writable outputs: `p` (`int64_t *`), `q` (`int64_t *`).

**Errors:**

- invalid_input: terms are empty or a later term is not positive, or output lengths differ; correct terms and lengths.
- no_value: a numerator or denominator overflows; shorten the expansion.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const int64_t terms[] = {3, 7, 15, 1}; int64_t p[4], q[4];
if (rm_expmath_convergents(terms, 4, p, 4, q, 4, NULL) != RM_EXPMATH_OK) return 1;
for (size_t i = 0; i < 4; ++i) printf("%" PRId64 "/%" PRId64 "\n", p[i], q[i]);
```

```text
3/1
22/7
333/106
355/113
```

**Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### cf_value

**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

**Call:**

```c
int32_t rm_expmath_cf_value(const int64_t *terms, size_t terms_len, double *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_cf_value_f32(const int64_t *terms, size_t terms_len, float *out, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `terms` | `const int64_t *` | None | Continued-fraction terms | Nonempty; terms after the first are positive. Caller owns the storage; must be non-null. |
| `terms_len` | `size_t` | None | Terms len | Element count for terms, not bytes; must match valid storage. |
| `out` | `double *` | None | Output storage | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. `*out`: continued-fraction value. All outputs have no unit. Writable outputs: `out` (`double *`).

**Errors:**

- invalid_input: terms are empty or a later term is not positive; correct the terms.
- no_value: the result is not finite; use smaller terms.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const int64_t terms[] = {3, 7, 15, 1}; double value;
if (rm_expmath_cf_value(terms, 4, &value, NULL) != RM_EXPMATH_OK) return 1;
printf("%.17g\n", value);
```

```text
3.1415929203539825
```

**Method:** It works from the last term back to the first, with one division for each term.

### best_rational

**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

**Call:**

```c
int32_t rm_expmath_best_rational(double x, uint32_t max_den, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
int32_t rm_expmath_best_rational_f32(float x, uint32_t max_den, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `double` | None | Value or solution coordinate | Finite; zero or 2^-30 <= abs(x) < 2^30. |
| `max_den` | `uint32_t` | None | Largest accepted denominator | 1 through 2^31. |
| `out_p` | `int64_t *` | None | Numerator output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_q` | `uint32_t *` | None | Denominator output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Nearest bounded-denominator fraction p/q. All outputs have no unit. Writable outputs: `out_p` (`int64_t *`), `out_q` (`uint32_t *`).

**Errors:**

- invalid_input: nonfinite x or max_den outside 1 through 2^31; correct them.
- no_value: nonzero x is outside the exact range; rescale x.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t p; uint32_t q;
if (rm_expmath_best_rational(3.14159, 1000, &p, &q, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRId64 "/%" PRIu32 "\n", p, q);
```

```text
355/113
```

**Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### rational_within

**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

**Call:**

```c
int32_t rm_expmath_rational_within(double x, double tol, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
int32_t rm_expmath_rational_within_f32(float x, float tol, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `double` | None | Value or solution coordinate | Finite; zero or 2^-30 <= abs(x) < 2^30. |
| `tol` | `double` | None | Accepted absolute error | Finite; 2^-30 through 2^30. |
| `out_p` | `int64_t *` | None | Numerator output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_q` | `uint32_t *` | None | Denominator output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Smallest-denominator fraction within tolerance. All outputs have no unit. Writable outputs: `out_p` (`int64_t *`), `out_q` (`uint32_t *`).

**Errors:**

- invalid_input: nonfinite x or tol, or tol outside its range; correct them.
- no_value: nonzero x is outside the exact range; rescale x.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t p; uint32_t q;
if (rm_expmath_rational_within(3.14159, 0.001, &p, &q, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRId64 "/%" PRIu32 "\n", p, q);
```

```text
201/64
```

**Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

### sqrt_cf

**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

**Call:**

```c
int32_t rm_expmath_sqrt_cf(uint64_t n, uint64_t *terms, size_t terms_len, uint64_t *out_a0, size_t *out_period, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `uint64_t` | None | Integer parameter | 0 through 2^64 - 1. |
| `terms` | `uint64_t *` | None | Continued-fraction terms | May be empty or short. Caller owns the storage; must be non-null. |
| `terms_len` | `size_t` | None | Terms len | May be zero; writes at most one period. |
| `out_a0` | `uint64_t *` | None | Integer part output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_period` | `size_t *` | None | Full repeating length | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Integer part a0, full period length; terms holds at most one period, truncated to buffer length. All outputs have no unit. Writable outputs: `terms` (`uint64_t *`), `out_a0` (`uint64_t *`), `out_period` (`size_t *`). Excludes the integer part. A square has period 0 and leaves terms unchanged. Short buffers still return the full period.

**Errors:**

- No numerical error for any valid uint64 value or short buffer.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
uint64_t terms[4], a0; size_t period;
if (rm_expmath_sqrt_cf(7, terms, 4, &a0, &period, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRIu64 " %zu\n", a0, period);
for (size_t i = 0; i < 4; ++i) printf("%" PRIu64 "\n", terms[i]);
```

```text
2 4
1
1
1
4
```

**Method:** It uses the exact integer steps of the continued fraction of a square root.

### pell

**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

**Call:**

```c
int32_t rm_expmath_pell(uint64_t n, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `uint64_t` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |
| `out_x` | `uint64_t *` | None | Solution x output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_y` | `uint64_t *` | None | Solution y output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Fundamental positive solution x, y of x² − n y² = 1. All outputs have no unit. Writable outputs: `out_x` (`uint64_t *`), `out_y` (`uint64_t *`).

**Errors:**

- invalid_input: n is a perfect square; choose nonsquare n.
- no_value: a solution coordinate overflows; choose another n or an external larger integer method.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
uint64_t x, y;
if (rm_expmath_pell(2, &x, &y, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRIu64 " %" PRIu64 "\n", x, y);
```

```text
3 2
```

**Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### pade

**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

**Call:**

```c
int32_t rm_expmath_pade(const double *c, size_t c_len, double *num, size_t num_len, double *den, size_t den_len, double *work, size_t work_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_pade_f32(const float *c, size_t c_len, float *num, size_t num_len, float *den, size_t den_len, float *work, size_t work_len, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `const double *` | None | Constant code or equation right side | At least num_len + den_len - 1 entries; used entries finite. Caller owns the storage; must be non-null. |
| `c_len` | `size_t` | None | C len | Element count for c, not bytes; must match valid storage. |
| `num` | `double *` | None | Numerator coefficients, increasing powers | Nonempty. Caller owns the storage; must be non-null. |
| `num_len` | `size_t` | None | Num len | At least 1. |
| `den` | `double *` | None | Denominator coefficients, increasing powers | Nonempty. Caller owns the storage; must be non-null. |
| `den_len` | `size_t` | None | Den len | At least 1. |
| `work` | `double *` | None | Scratch storage | At least (den_len - 1) * den_len entries. Caller owns the storage; must be non-null. |
| `work_len` | `size_t` | None | Work len | At least (den_len - 1) * den_len. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Numerator and denominator coefficients in increasing powers, den[0] = 1; work is scratch. All outputs have no unit. Writable outputs: `num` (`double *`), `den` (`double *`), `work` (`double *`).

**Errors:**

- invalid_input: empty num or den, short c or work, or a used c entry is not finite; correct coefficients and lengths.
- no_value: a singular system or nonfinite coefficients; change the degrees or input series.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const double c[] = {1, 1, 0.5}; double num[2], den[2], work[2];
if (rm_expmath_pade(c, 3, num, 2, den, 2, work, 2, NULL) != RM_EXPMATH_OK) return 1;
printf("%.17g %.17g / %.17g %.17g\n", num[0], num[1], den[0], den[1]);
```

```text
1 0.5 / 1 -0.5
```

**Method:** It solves a small set of linear equations by Gaussian elimination.

### pade_eval

**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

**Call:**

```c
int32_t rm_expmath_pade_eval(const double *num, size_t num_len, const double *den, size_t den_len, double x, double *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_pade_eval_f32(const float *num, size_t num_len, const float *den, size_t den_len, float x, float *out, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `num` | `const double *` | None | Numerator coefficients, increasing powers | Nonempty and finite. Caller owns the storage; must be non-null. |
| `num_len` | `size_t` | None | Num len | Must equal num.length. |
| `den` | `const double *` | None | Denominator coefficients, increasing powers | Nonempty and finite. Caller owns the storage; must be non-null. |
| `den_len` | `size_t` | None | Den len | Element count for den, not bytes; must match valid storage. |
| `x` | `double` | None | Value or solution coordinate | Finite. |
| `out` | `double *` | None | Output storage | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. `*out`: rational function at x. All outputs have no unit. Writable outputs: `out` (`double *`).

**Errors:**

- invalid_input: empty or nonfinite coefficients, or nonfinite x; correct them.
- no_value: denominator is zero or undefined, or the quotient is not finite; choose another x or coefficients.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const double num[] = {1, 0.5}, den[] = {1, -0.5}; double value;
if (rm_expmath_pade_eval(num, 2, den, 2, 0.5, &value, NULL) != RM_EXPMATH_OK) return 1;
printf("%.17g\n", value);
```

```text
1.6666666666666667
```

**Method:** It computes both polynomials with Horner's rule and divides.

### pslq

**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

**Call:**

```c
int32_t rm_expmath_pslq(const double *x, size_t x_len, int64_t max_coeff, uint32_t max_iter, int64_t *rel, size_t rel_len, uint32_t *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_pslq_f32(const float *x, size_t x_len, int64_t max_coeff, uint32_t max_iter, int64_t *rel, size_t rel_len, uint32_t *out, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `const double *` | None | Value or solution coordinate | 2 through 8 finite entries. Caller owns the storage; must be non-null. |
| `x_len` | `size_t` | None | X len | Element count for x, not bytes; must match valid storage. |
| `max_coeff` | `int64_t` | None | Largest accepted relation factor | 1 through 2^63 - 1. |
| `max_iter` | `uint32_t` | None | Search step limit | 0 through 2^32 - 1; zero allows only the initial relation check. |
| `rel` | `int64_t *` | None | Integer relation factors | Length equals x length. Caller owns the storage; must be non-null. |
| `rel_len` | `size_t` | None | Output capacity | Must equal x_len. |
| `out` | `uint32_t *` | None | Output storage | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Integer relation in rel; `*out`: iteration count. All outputs have no unit. Writable outputs: `rel` (`int64_t *`), `out` (`uint32_t *`).

**Errors:**

- invalid_input: wrong x or rel length, nonfinite x, or max_coeff below 1; correct them.
- no_value: no relation within the coefficient, norm or step bound, or numerical failure; change the bounds or inputs.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const double values[] = {1, 1.4142135623730951, 2}; int64_t rel[3]; uint32_t steps;
if (rm_expmath_pslq(values, 3, 100, 100, rel, 3, &steps, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRId64 " %" PRId64 " %" PRId64 "\n", rel[0], rel[1], rel[2]);
```

```text
2 0 -1
```

**Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### lll_reduce

**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

**Call:**

```c
int32_t rm_expmath_lll_reduce(int64_t *basis, size_t basis_len, size_t dim, uint32_t *out, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `basis` | `int64_t *` | None | Basis entries, in row order for a matrix | 1 through 8 independent rows of dim entries; abs(entry) <= 2^20. Caller owns the storage; must be non-null. |
| `basis_len` | `size_t` | None | Basis len | Element count for basis, not bytes; must match valid storage. |
| `dim` | `size_t` | None | Vector length | 1 through 8. |
| `out` | `uint32_t *` | None | Output storage | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Row-major basis reduced in place; `*out`: swap count. All outputs have no unit. Writable outputs: `basis` (`int64_t *`), `out` (`uint32_t *`).

**Errors:**

- invalid_input: invalid dimension, basis shape or entries above 2^20; correct them.
- no_value: dependent vectors or integer overflow; use independent, smaller vectors.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t basis[] = {1, 1, 1, 0}; uint32_t swaps;
if (rm_expmath_lll_reduce(basis, 4, 2, &swaps, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRIu32 "\n", swaps);
for (size_t i = 0; i < 4; ++i) printf("%" PRId64 "\n", basis[i]);
```

```text
1
0
-1
1
0
```

**Method:** It runs LLL with checked integer updates and f64 Gram-Schmidt steps.

### find_poly

**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

**Call:**

```c
int32_t rm_expmath_find_poly(double x, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_find_poly_f32(float x, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `double` | None | Value or solution coordinate | Finite. |
| `max_coeff` | `int64_t` | None | Largest accepted relation factor | 1 through 2^63 - 1. |
| `max_iter` | `uint32_t` | None | Search step limit | 0 through 2^32 - 1. |
| `coeffs` | `int64_t *` | None | Integer polynomial or relation factors | 2 through 8 entries. Caller owns the storage; must be non-null. |
| `coeffs_len` | `size_t` | None | Coeffs len | 2 through 8; degree is length minus 1. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Polynomial coefficients in increasing powers, last nonzero positive. All outputs have no unit. Writable outputs: `coeffs` (`int64_t *`).

**Errors:**

- invalid_input: nonfinite x, coefficient count outside 2 through 8 or max_coeff below 1; correct them.
- no_value: no relation within the search limits or nonfinite powers; change degree, bounds or x.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t coeffs[3];
if (rm_expmath_find_poly(1.4142135623730951, 100, 100, coeffs, 3, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRId64 " %" PRId64 " %" PRId64 "\n", coeffs[0], coeffs[1], coeffs[2]);
```

```text
-2 0 1
```

**Method:** It runs PSLQ on the powers of `x`.

### identify_linear

**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

**Call:**

```c
int32_t rm_expmath_identify_linear(double x, const double *basis, size_t basis_len, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_identify_linear_f32(float x, const float *basis, size_t basis_len, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `double` | None | Value or solution coordinate | Finite. |
| `basis` | `const double *` | None | Basis entries, in row order for a matrix | 1 through 7 finite entries. Caller owns the storage; must be non-null. |
| `basis_len` | `size_t` | None | Basis len | Element count for basis, not bytes; must match valid storage. |
| `max_coeff` | `int64_t` | None | Largest accepted relation factor | 1 through 2^63 - 1. |
| `max_iter` | `uint32_t` | None | Search step limit | 0 through 2^32 - 1. |
| `coeffs` | `int64_t *` | None | Integer polynomial or relation factors | Length equals basis length plus 1. Caller owns the storage; must be non-null. |
| `coeffs_len` | `size_t` | None | Output capacity | 2 through 8. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Relation on [x, basis...], coeffs[0] positive. All outputs have no unit. Writable outputs: `coeffs` (`int64_t *`).

**Errors:**

- invalid_input: nonfinite x or basis, basis length outside 1 through 7, wrong coefficient length or max_coeff below 1; correct them.
- no_value: no relation within bounds, or the relation omits x; use an independent basis or change the search bounds.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const double basis[] = {1, 3.141592653589793}; int64_t coeffs[3];
if (rm_expmath_identify_linear(6.783185307179586, basis, 2, 100, 100, coeffs, 3, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRId64 " %" PRId64 " %" PRId64 "\n", coeffs[0], coeffs[1], coeffs[2]);
```

```text
2 -1 -4
```

**Method:** It runs PSLQ on `x` followed by the caller's known numbers.

### series_reciprocal

**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

**Call:**

```c
int32_t rm_expmath_series_reciprocal(const double *f, size_t f_len, double *out, size_t out_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_series_reciprocal_f32(const float *f, size_t f_len, float *out, size_t out_len, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `const double *` | None | Series coefficients, increasing powers | At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be nonzero. Caller owns the storage; must be non-null. |
| `f_len` | `size_t` | None | F len | Element count for f, not bytes; must match valid storage. |
| `out` | `double *` | None | Output storage | 1 through 32 entries. Caller owns the storage; must be non-null. |
| `out_len` | `size_t` | None | Out len | 1 through 32. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. First out_len coefficients of 1/f. All outputs have no unit. Writable outputs: `out` (`double *`).

**Errors:**

- invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients.
- no_value: a computed coefficient is not finite; reduce the input magnitudes.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const double f[] = {1, -1, 0}; double out[3];
if (rm_expmath_series_reciprocal(f, 3, out, 3, NULL) != RM_EXPMATH_OK) return 1;
printf("%.17g %.17g %.17g\n", out[0], out[1], out[2]);
```

```text
1 1 1
```

**Method:** It uses the coefficient recurrence for a product equal to one.

### series_exp

**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

**Call:**

```c
int32_t rm_expmath_series_exp(const double *f, size_t f_len, double *out, size_t out_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_series_exp_f32(const float *f, size_t f_len, float *out, size_t out_len, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `const double *` | None | Series coefficients, increasing powers | At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. Caller owns the storage; must be non-null. |
| `f_len` | `size_t` | None | F len | Element count for f, not bytes; must match valid storage. |
| `out` | `double *` | None | Output storage | 1 through 32 entries. Caller owns the storage; must be non-null. |
| `out_len` | `size_t` | None | Out len | 1 through 32. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. First out_len coefficients of exp(f). All outputs have no unit. Writable outputs: `out` (`double *`).

**Errors:**

- invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients.
- no_value: a computed coefficient is not finite; reduce the input magnitudes.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const double f[] = {0, 1, 0}; double out[3];
if (rm_expmath_series_exp(f, 3, out, 3, NULL) != RM_EXPMATH_OK) return 1;
printf("%.17g %.17g %.17g\n", out[0], out[1], out[2]);
```

```text
1 1 0.5
```

**Method:** It uses the coefficient recurrence from the derivative of exp(f).

### series_log

**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

**Call:**

```c
int32_t rm_expmath_series_log(const double *f, size_t f_len, double *out, size_t out_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_series_log_f32(const float *f, size_t f_len, float *out, size_t out_len, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `const double *` | None | Series coefficients, increasing powers | At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be positive. Caller owns the storage; must be non-null. |
| `f_len` | `size_t` | None | F len | Element count for f, not bytes; must match valid storage. |
| `out` | `double *` | None | Output storage | 1 through 32 entries. Caller owns the storage; must be non-null. |
| `out_len` | `size_t` | None | Out len | 1 through 32. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. First out_len coefficients of log(f). All outputs have no unit. Writable outputs: `out` (`double *`).

**Errors:**

- invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients.
- no_value: a computed coefficient is not finite; reduce the input magnitudes.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const double f[] = {1, 1, 0}; double out[3];
if (rm_expmath_series_log(f, 3, out, 3, NULL) != RM_EXPMATH_OK) return 1;
printf("%.17g %.17g %.17g\n", out[0], out[1], out[2]);
```

```text
0 1 -0.5
```

**Method:** It uses the coefficient recurrence from f times the derivative of log(f).

### hermite_normal_form

**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

**Call:**

```c
int32_t rm_expmath_hermite_normal_form(int64_t *a, size_t a_len, size_t cols, size_t *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_hermite_normal_form_f32(int64_t *a, size_t a_len, size_t cols, size_t *out, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `int64_t *` | None | Matrix entries, row after row | 1 through 8 rows; abs(entry) <= 2^20. Caller owns the storage; must be non-null. |
| `a_len` | `size_t` | None | A len | Element count for a, not bytes; must match valid storage. |
| `cols` | `size_t` | None | Column count | 1 through 8. |
| `out` | `size_t *` | None | Output storage | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Rank in out; a overwritten. All outputs have no unit. Writable outputs: `a` (`int64_t *`), `out` (`size_t *`).

**Errors:**

- invalid_input: wrong shape or entry above 2^20; correct cols and a.
- no_value: integer overflow; use smaller entries.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t a[] = {2, 4, 0, 6}; size_t rank;
if (rm_expmath_hermite_normal_form(a, 4, 2, &rank, NULL) != RM_EXPMATH_OK) return 1;
printf("%zu\n", rank);
for (size_t i = 0; i < 4; ++i) printf("%" PRId64 "\n", a[i]);
```

```text
2
2
4
0
6
```

**Method:** It uses Euclid division on rows and makes each pivot positive.

### smith_normal_form

**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

**Call:**

```c
int32_t rm_expmath_smith_normal_form(int64_t *a, size_t a_len, size_t cols, int64_t *diag, size_t diag_len, size_t *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_smith_normal_form_f32(int64_t *a, size_t a_len, size_t cols, int64_t *diag, size_t diag_len, size_t *out, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `int64_t *` | None | Matrix entries, row after row | 1 through 8 rows; abs(entry) <= 2^20. Caller owns the storage; must be non-null. |
| `a_len` | `size_t` | None | A len | Element count for a, not bytes; must match valid storage. |
| `cols` | `size_t` | None | Column count | 1 through 8. |
| `diag` | `int64_t *` | None | Smith factors | At least min(rows, cols) entries. Caller owns the storage; must be non-null. |
| `diag_len` | `size_t` | None | Diag len | At least min(rows, cols). |
| `out` | `size_t *` | None | Output storage | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Rank and invariant factors; a is scratch. All outputs have no unit. Writable outputs: `a` (`int64_t *`), `diag` (`int64_t *`), `out` (`size_t *`).

**Errors:**

- invalid_input: wrong shape, large entries or short diag; correct the matrix and provide min(rows, cols) output entries.
- no_value: integer overflow; use smaller entries.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t a[] = {2, 4, 0, 6}, diag[2]; size_t rank;
if (rm_expmath_smith_normal_form(a, 4, 2, diag, 2, &rank, NULL) != RM_EXPMATH_OK) return 1;
printf("%zu %" PRId64 " %" PRId64 "\n", rank, diag[0], diag[1]);
```

```text
2 2 6
```

**Method:** It uses checked Euclid row and column steps.

### integer_kernel

**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

**Call:**

```c
int32_t rm_expmath_integer_kernel(const int64_t *a, size_t a_len, size_t cols, int64_t *kernel, size_t kernel_len, size_t *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_integer_kernel_f32(const int64_t *a, size_t a_len, size_t cols, int64_t *kernel, size_t kernel_len, size_t *out, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const int64_t *` | None | Matrix entries, row after row | Positive rows; rows + cols <= 8; abs(entry) <= 2^20. Caller owns the storage; must be non-null. |
| `a_len` | `size_t` | None | A len | Element count for a, not bytes; must match valid storage. |
| `cols` | `size_t` | None | Column count | Positive; rows + cols <= 8. |
| `kernel` | `int64_t *` | None | Kernel row vectors | At least cols * cols entries. Caller owns the storage; must be non-null. |
| `kernel_len` | `size_t` | None | Kernel len | At least cols * cols. |
| `out` | `size_t *` | None | Output storage | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Kernel dimension and row basis. All outputs have no unit. Writable outputs: `kernel` (`int64_t *`), `out` (`size_t *`). The rank output is the kernel dimension d; only the first d * cols kernel entries form the basis. The rest are zero.

**Errors:**

- invalid_input: wrong shape, large entries or short kernel; meet rows + cols <= 8 and provide cols squared entries.
- no_value: integer overflow; use smaller entries.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const int64_t a[] = {2, 3}; int64_t kernel[4]; size_t dimension;
if (rm_expmath_integer_kernel(a, 2, 2, kernel, 4, &dimension, NULL) != RM_EXPMATH_OK) return 1;
printf("%zu %" PRId64 " %" PRId64 "\n", dimension, kernel[0], kernel[1]);
```

```text
1 3 -2
```

**Method:** It uses Hermite form of the transposed matrix with an identity matrix.

### solve_integer

**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

**Call:**

```c
int32_t rm_expmath_solve_integer(const int64_t *a, size_t a_len, size_t cols, const int64_t *b, size_t b_len, int64_t *x, size_t x_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_solve_integer_f32(const int64_t *a, size_t a_len, size_t cols, const int64_t *b, size_t b_len, int64_t *x, size_t x_len, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const int64_t *` | None | Matrix entries, row after row | Positive rows; rows + cols <= 8; abs(entry) <= 2^20. Caller owns the storage; must be non-null. |
| `a_len` | `size_t` | None | A len | Element count for a, not bytes; must match valid storage. |
| `cols` | `size_t` | None | Column count | Positive; rows + cols <= 8. |
| `b` | `const int64_t *` | None | Right side of the matrix equation | One entry per row; abs(entry) <= 2^20. Caller owns the storage; must be non-null. |
| `b_len` | `size_t` | None | B len | Must equal the row count. |
| `x` | `int64_t *` | None | Value or solution coordinate | At least cols entries. Caller owns the storage; must be non-null. |
| `x_len` | `size_t` | None | X len | At least cols. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Integer solution in x. All outputs have no unit. Writable outputs: `x` (`int64_t *`).

**Errors:**

- invalid_input: wrong shape, large entries, wrong b length or short x; correct the listed limits.
- no_value: integer overflow or no integer solution; reduce entries or change the equation.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
const int64_t a[] = {2, 3}, b[] = {1}; int64_t x[2];
if (rm_expmath_solve_integer(a, 2, 2, b, 1, x, 2, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRId64 " %" PRId64 "\n", x[0], x[1]);
```

```text
2 -1
```

**Method:** It uses Hermite form and checked substitution.

### pell_negative

**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

**Call:**

```c
int32_t rm_expmath_pell_negative(uint64_t n, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
int32_t rm_expmath_pell_negative_f32(uint64_t n, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `uint64_t` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |
| `out_x` | `uint64_t *` | None | Solution x output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_y` | `uint64_t *` | None | Solution y output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Fundamental negative Pell solution. All outputs have no unit. Writable outputs: `out_x` (`uint64_t *`), `out_y` (`uint64_t *`).

**Errors:**

- invalid_input: n is square; choose nonsquare n.
- no_value: the period is even or a coordinate overflows; choose another n or a wider external method.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
uint64_t x, y;
if (rm_expmath_pell_negative(2, &x, &y, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRIu64 " %" PRIu64 "\n", x, y);
```

```text
1 1
```

**Method:** It uses the odd square-root period and its convergents.

### pell_nth

**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

**Call:**

```c
int32_t rm_expmath_pell_nth(uint64_t n, uint32_t k, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
int32_t rm_expmath_pell_nth_f32(uint64_t n, uint32_t k, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `uint64_t` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |
| `k` | `uint32_t` | None | Positive solution number | 1 through 2^32 - 1. |
| `out_x` | `uint64_t *` | None | Solution x output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_y` | `uint64_t *` | None | Solution y output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. kth positive Pell solution. All outputs have no unit. Writable outputs: `out_x` (`uint64_t *`), `out_y` (`uint64_t *`).

**Errors:**

- invalid_input: square n or k is zero; choose nonsquare n and positive k.
- no_value: a coordinate overflows; reduce k or choose another n.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
uint64_t x, y;
if (rm_expmath_pell_nth(2, 3, &x, &y, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRIu64 " %" PRIu64 "\n", x, y);
```

```text
99 70
```

**Method:** It raises the fundamental Pell unit to power k by repeated squaring.

### pell_general_next

**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

**Call:**

```c
int32_t rm_expmath_pell_general_next(uint64_t n, uint64_t x, uint64_t y, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
int32_t rm_expmath_pell_general_next_f32(uint64_t n, uint64_t x, uint64_t y, uint64_t *out_x, uint64_t *out_y, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `uint64_t` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |
| `x` | `uint64_t` | None | Value or solution coordinate | 0 through 2^64 - 1; residual and primitivity are not checked. |
| `y` | `uint64_t` | None | Solution coordinate | 1 through 2^64 - 1. |
| `out_x` | `uint64_t *` | None | Solution x output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_y` | `uint64_t *` | None | Solution y output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Next solution in the class. All outputs have no unit. Writable outputs: `out_x` (`uint64_t *`), `out_y` (`uint64_t *`).

**Errors:**

- invalid_input: square n or y is zero; use nonsquare n and positive y.
- no_value: the fundamental solution or successor overflows; choose smaller inputs.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
uint64_t x, y;
if (rm_expmath_pell_general_next(2, 1, 1, &x, &y, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRIu64 " %" PRIu64 "\n", x, y);
```

```text
7 5
```

**Method:** It multiplies the pair by the fundamental positive Pell unit.

### simplest_between

**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

**Call:**

```c
int32_t rm_expmath_simplest_between(int64_t p1, uint32_t q1, int64_t p2, uint32_t q2, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
int32_t rm_expmath_simplest_between_f32(int64_t p1, uint32_t q1, int64_t p2, uint32_t q2, int64_t *out_p, uint32_t *out_q, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p1` | `int64_t` | None | Left numerator | abs(p1) <= 2^31; coprime to q1. |
| `q1` | `uint32_t` | None | Left denominator | 1 through 2^31. |
| `p2` | `int64_t` | None | Right numerator | abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. |
| `q2` | `uint32_t` | None | Right denominator | 1 through 2^31. |
| `out_p` | `int64_t *` | None | Numerator output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_q` | `uint32_t *` | None | Denominator output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Simplest strictly interior fraction. All outputs have no unit. Writable outputs: `out_p` (`int64_t *`), `out_q` (`uint32_t *`).

**Errors:**

- invalid_input: bounds fail, fractions are not reduced or endpoints are not ordered; reduce and order them.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t p; uint32_t q;
if (rm_expmath_simplest_between(1, 3, 1, 2, &p, &q, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRId64 "/%" PRIu32 "\n", p, q);
```

```text
2/5
```

**Method:** It uses exact continued-fraction interval steps.

### farey_neighbors

**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

**Call:**

```c
int32_t rm_expmath_farey_neighbors(int64_t p, uint32_t q, uint32_t n, int64_t *left_num, uint32_t *left_den, int64_t *right_num, uint32_t *right_den, rm_expmath_error_detail *detail);
int32_t rm_expmath_farey_neighbors_f32(int64_t p, uint32_t q, uint32_t n, int64_t *left_num, uint32_t *left_den, int64_t *right_num, uint32_t *right_den, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int64_t` | None | Numerator or quadratic offset | abs(p) <= 2^31; coprime to q. |
| `q` | `uint32_t` | None | Denominator or quadratic divisor | 1 through 2^31. |
| `n` | `uint32_t` | None | Integer parameter | q through 2^31. |
| `left_num` | `int64_t *` | None | Left neighbor numerator | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `left_den` | `uint32_t *` | None | Left neighbor denominator | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `right_num` | `int64_t *` | None | Right neighbor numerator | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `right_den` | `uint32_t *` | None | Right neighbor denominator | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Left and right neighboring fractions. All outputs have no unit. Writable outputs: `left_num` (`int64_t *`), `left_den` (`uint32_t *`), `right_num` (`int64_t *`), `right_den` (`uint32_t *`).

**Errors:**

- invalid_input: bounds fail or p and q are not coprime; reduce the fraction and correct the bounds.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t p1, p2; uint32_t q1, q2;
if (rm_expmath_farey_neighbors(1, 2, 5, &p1, &q1, &p2, &q2, NULL) != RM_EXPMATH_OK) return 1;
printf("%" PRId64 "/%" PRIu32 " %" PRId64 "/%" PRIu32 "\n", p1, q1, p2, q2);
```

```text
2/5 3/5
```

**Method:** It uses a modular inverse and determinant-one neighboring fractions.

### quadratic_cf

**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

**Call:**

```c
int32_t rm_expmath_quadratic_cf(int64_t p, int64_t q, uint64_t d, int64_t *terms, size_t terms_len, size_t *out_k, size_t *out_period, rm_expmath_error_detail *detail);
int32_t rm_expmath_quadratic_cf_f32(int64_t p, int64_t q, uint64_t d, int64_t *terms, size_t terms_len, size_t *out_k, size_t *out_period, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int64_t` | None | Numerator or quadratic offset | abs(p) <= 2^20. |
| `q` | `int64_t` | None | Denominator or quadratic divisor | Nonzero; abs(q) <= 2^20; divides d - p*p. |
| `d` | `uint64_t` | None | Value under the square root | Nonsquare; at most 2^40. |
| `terms` | `int64_t *` | None | Continued-fraction terms | May be empty or short. Caller owns the storage; must be non-null. |
| `terms_len` | `size_t` | None | Terms len | May be zero; writes one prefix and period at most. |
| `out_k` | `size_t *` | None | Prefix length output | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `out_period` | `size_t *` | None | Full repeating length | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Prefix and period lengths; terms truncated to buffer. All outputs have no unit. Writable outputs: `terms` (`int64_t *`), `out_k` (`size_t *`), `out_period` (`size_t *`). Includes the integer part, then prefix and one period, truncated to terms_len. Unused entries remain unchanged.

**Errors:**

- invalid_input: square or large d, invalid p or q, or q does not divide d - p*p; correct those values.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
int64_t terms[2]; size_t prefix, period;
if (rm_expmath_quadratic_cf(0, 1, 2, terms, 2, &prefix, &period, NULL) != RM_EXPMATH_OK) return 1;
printf("%zu %zu %" PRId64 " %" PRId64 "\n", prefix, period, terms[0], terms[1]);
```

```text
1 1 1 2
```

**Method:** It uses exact complete quotients and cycle detection.

### pell_general

**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

**Call:**

```c
int32_t rm_expmath_pell_general(uint64_t n, int64_t c, uint64_t *out, size_t out_len, size_t *out_count, rm_expmath_error_detail *detail);
int32_t rm_expmath_pell_general_f32(uint64_t n, int64_t c, uint64_t *out, size_t out_len, size_t *out_count, rm_expmath_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `uint64_t` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |
| `c` | `int64_t` | None | Constant code or equation right side | 0 < c*c < n. |
| `out` | `uint64_t *` | None | Output storage | Storage for 2 * out_len uint64_t entries. Caller owns the storage; must be non-null. |
| `out_len` | `size_t` | None | Out len | Pair count; may be zero or short. |
| `out_count` | `size_t *` | None | Full primitive pair count | Non-null, aligned, valid storage; no overlap with other arguments. Caller owns the storage; must be non-null. |
| `detail` | `rm_expmath_error_detail *` | None | Optional error record | May be NULL; otherwise aligned, writable and separate. |

**Result:** `int32_t` status: 0 on success. Primitive pairs and full count. All outputs have no unit. Writable outputs: `out` (`uint64_t *`), `out_count` (`size_t *`). out_len counts pairs; out needs 2 * out_len entries. The count is full even with a short buffer. Unused pairs remain unchanged.

**Errors:**

- invalid_input: square n or c fails 0 < c*c < n; correct n or c.
- no_value: the fundamental solution or an intermediate value overflows; choose smaller inputs.
- All pointer arguments except detail can give null_pointer; supply non-null pointers even at length zero.
- A caught internal panic gives panic; report it.
- An unrecognized internal error gives unknown_error; report it. See Errors for numeric kinds and detail fields.

**Example:**

```c
uint64_t out[4]; size_t count;
if (rm_expmath_pell_general(13, -3, out, 2, &count, NULL) != RM_EXPMATH_OK) return 1;
printf("%zu\n", count);
for (size_t i = 0; i < 4; ++i) printf("%" PRIu64 "\n", out[i]);
```

```text
2
7
2
137
38
```

**Method:** It checks convergents below the fundamental positive Pell solution.

## Errors


Every pointer argument except `detail` must be non-null, even with length 0.
An empty buffer uses a non-null pointer with length 0. The first null pointer
in C parameter order gives kind 3 at its position, before every other check.
Non-null pointers must be aligned and valid for their lengths, output storage
must be writable, and buffer byte sizes must fit in `isize`. Buffers, scalar
outputs and the detail struct must not overlap another argument's storage.
Lengths count elements, not bytes. The caller owns and provides all storage.

Single output values are written only after a successful core call; an error
leaves them unchanged. After a core error, output and work buffers can hold
partial results written by the core; do not treat them as successful outputs.
Check the result code before reading outputs. The detail struct is written on
both success and failure as described below.


Success is 0. An error is `kind + 256 * (position + 1)`, where `position` is the
zero-based position in the C parameter list: inputs, lengths and output pointers
all count. If no parameter applies, the code is the kind alone.
Each core error name identifies a C parameter; a buffer name selects its pointer
position, not its length. `field` preserves the core name, while the code gives
the C argument position.

For example, `rm_expmath_pell(4, &x, &y, &detail)` rejects the perfect square n.
Its kind is 1 and n is parameter 0, so the code is `1 + 256 * (0 + 1) = 257`.
`code / 256 - 1` recovers the position when the code includes one.

| Kind | Name | Macro |
|---|---|---|
| 0 | `ok` | `RM_EXPMATH_OK` |
| 1 | `invalid_input` | `RM_EXPMATH_INVALID_INPUT` |
| 2 | `no_value` | `RM_EXPMATH_NO_VALUE` |
| 3 | `null_pointer` | `RM_EXPMATH_NULL_POINTER` |
| 4 | `panic` | `RM_EXPMATH_PANIC` |
| 5 | `unknown_error` | `RM_EXPMATH_UNKNOWN_ERROR` |

`rm_expmath_error_kind(int32_t code)` extracts the low byte.
`rm_expmath_error_kind_name(int32_t code)` takes the full code and returns its
kind name (or `unknown` for an unknown kind). `rm_expmath_version(void)` returns
the core version string. Returned strings are static, NUL-terminated and must
not be freed. These three functions have no detail argument.

With `std`, a caught Rust panic returns kind `panic`. Without `std` there is no
unwinding; the firmware panic behavior is described below.

### Caller-owned error detail

The reason and the core name come back only in the caller's detail struct.
`rm_expmath_error_detail` has size 208 bytes and this layout:

| Member | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

The `set` validity bits are `RM_EXPMATH_DETAIL_EXPECTED` (1),
`RM_EXPMATH_DETAIL_FOUND` (2), `RM_EXPMATH_DETAIL_INDEX` (4),
`RM_EXPMATH_DETAIL_EXPECTED_VALUE` (8) and `RM_EXPMATH_DETAIL_FOUND_VALUE` (16).
No error of this library sets any of these bits: `set` and all number fields
other than `code` stay 0. `code` contains the complete returned result code.

`field` is the core name for an invalid input, or empty when none applies;
for a null pointer it names that C pointer. `reason` is the core reason, or
fixed text: `the pointer is null` for null pointers,
`must be 0 to 11 (an RM_EXPMATH_CONSTANT_* code)` for a bad constant code,
and `the library had an internal error` for a caught panic.
Both arrays hold bounded UTF-8 with a 0 at the end and zero-filled trailing bytes.

A null `detail` is allowed and never causes a null pointer error. Otherwise the
library writes the whole struct once for every outcome (all zero on success)
and never reads it. It stores no pointer to it. Use one aligned, writable struct
for each call in progress, with no overlap with another argument.

The library is stateless: no `last_error` function, no stored error state and no
allocation. A caller that changes its thread between calls, such as .NET async
code or Java virtual threads, cannot get another call's error. Calls with
different output storage and separate detail structs can run at the same time.

## Number types

`double` is a 64-bit float with about 15 decimal digits.
`float` is a 32-bit float with about 7 decimal digits. Use `_f32` for this type.
`int64_t` ranges from -2^63 through 2^63 - 1.
`uint64_t` ranges from 0 through 2^64 - 1. `uint32_t` ranges from 0 through 2^32 - 1.
`size_t` is the host element-count type. `int32_t` holds a status code, constant code or boolean (0 or 1).
All values have no physical unit. There is no model struct.
Plain pairs use separate output pointers. Number forms also use `rm_ratio`, a struct with
`int64_t num` and `int64_t den`. A zero denominator is an error.


The `_ratio` form takes exact fractions for real inputs. The `_i64` form takes
`int64_t` for those inputs, and gives the same output type as `_ratio`.
An `int32_t` goes into `_i64` without loss. These entry points are necessary because
C silently converts an `int64_t` to `double`, including integers above 2^53.
Rounded forms reject an integer that `double` cannot hold exactly, including a
fraction that reduces to such an integer. Other fractions round once to `double`.
The rational approximation forms return a reduced `rm_ratio`; integer buffers and
counts keep their plain types. A result outside the signed 64-bit fraction range
is an error. Outputs stay unchanged on a conversion error.

```c
float single = 0;
double plain = 0;
rm_ratio fraction = {0, 1};
rm_ratio input = {11, 4};
if (rm_expmath_constant(1, &plain, NULL) != 0) return 1;
if (rm_expmath_constant_f32(1, &single, NULL) != 0) return 1;
printf("double %.6f; float %.6f\n", plain, (double)single);
if (rm_expmath_best_rational_ratio(input, 100, &fraction, NULL) != 0) return 1;
printf("ratio %" PRId64 "/%" PRId64 "\n", fraction.num, fraction.den);
if (rm_expmath_best_rational_i64(2, 100, &fraction, NULL) != 0) return 1;
printf("integer %" PRId64 "/%" PRId64 "\n", fraction.num, fraction.den);
```

```text
double 2.718282; float 2.718282
ratio 11/4
integer 2/1
```

List inputs need conversion storage to change their element type. The current
C binding has no caller conversion buffer, and the library does not allocate.
These forms are therefore unavailable; the existing `_f32` list forms use native
float slices. The batch API is available only in Rust.

| Function | Form | Reason |
| --- | --- | --- |
| `pade_eval_batch` | `f32` | The batch API has no C binding. |
| `pade_eval_batch` | `ratio` | The batch API has no C binding. |
| `pade_eval_batch` | `i64` | The batch API has no C binding. |
| `series_reciprocal_batch` | `f32` | The batch API has no C binding. |
| `identify_linear` | `ratio` | Real list inputs need caller conversion storage not present in this binding. |
| `identify_linear` | `i64` | Real list inputs need caller conversion storage not present in this binding. |
| `pade_eval` | `ratio` | Real list inputs need caller conversion storage not present in this binding. |
| `pade_eval` | `i64` | Real list inputs need caller conversion storage not present in this binding. |
| `pslq` | `ratio` | Real list inputs need caller conversion storage not present in this binding. |
| `pslq` | `i64` | Real list inputs need caller conversion storage not present in this binding. |

Declarations for the generated number forms:

```c
int32_t rm_expmath_cf_terms_ratio(rm_ratio x, int64_t *terms, size_t terms_len, size_t *out_n, int32_t *out_complete, rm_expmath_error_detail *detail);
int32_t rm_expmath_cf_terms_i64(int64_t x, int64_t *terms, size_t terms_len, size_t *out_n, int32_t *out_complete, rm_expmath_error_detail *detail);
int32_t rm_expmath_find_poly_ratio(rm_ratio x, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_find_poly_i64(int64_t x, int64_t max_coeff, uint32_t max_iter, int64_t *coeffs, size_t coeffs_len, rm_expmath_error_detail *detail);
int32_t rm_expmath_best_rational_ratio(rm_ratio x, uint32_t max_den, rm_ratio *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_best_rational_i64(int64_t x, uint32_t max_den, rm_ratio *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_rational_within_ratio(rm_ratio x, rm_ratio tol, rm_ratio *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_rational_within_i64(int64_t x, int64_t tol, rm_ratio *out, rm_expmath_error_detail *detail);
int32_t rm_expmath_constant_dd_f32(int32_t c, float *out_hi, float *out_lo, rm_expmath_error_detail *detail);
```

The twelve constant codes are:

| Suffix after `RM_EXPMATH_CONSTANT_` | Code |
|---|---|
| `PI` | 0 |
| `E` | 1 |
| `LN2` | 2 |
| `LN10` | 3 |
| `SQRT2` | 4 |
| `SQRT3` | 5 |
| `GOLDEN_RATIO` | 6 |
| `EULER_GAMMA` | 7 |
| `CATALAN` | 8 |
| `ZETA3` | 9 |
| `KHINCHIN` | 10 |
| `GLAISHER` | 11 |

## Accuracy

The C and JavaScript results are checked against the Rust results, bit for bit.
No bit differences are accepted in these binding comparisons.
The core tests compare exact integers and high-precision mpmath values.
They also compare float results with NumPy and SciPy values.
Integer results are exact within their stated ranges.
The largest measured scaled float error is in the Pade coefficients for exp: about 1399 times the float spacing for f64, and 158.5 times for f32.
Here spacing means 2^-52 for f64 or 2^-23 for f32, multiplied by the largest coefficient magnitude in that numerator or denominator.
These are measured errors for the checked inputs. They are not a bound for all inputs.
PSLQ and recognition return candidates. Check a relation before you rely on it.

## Release notes

### 0.1.1 (2026-12-08)

The C library provides static and shared libraries and a no_std static library.
Errors have status codes and caller-owned detail records, with no hidden error state.
The C library is distributed in this repository.

See the [full release notes](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

The batch functions are in the Rust library only.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Technical notes

The C layer has no formulas of its own. Results have the bits of the Rust results.
The Rust core has no unsafe code. Unsafe code is confined to the C boundary.
The header is generated by `python3 -I tools/gen_capi.py`; the gate checks it with `--check`.
There are 29 math functions. Twenty-four have f64/f32 forms or integer aliases.
There are also three status and version helpers.

### no_std static library


Install the target as a toolchain setup step, then build:

```sh
cargo rustc --release -p ricemath-expmath-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The result is `target/thumbv7em-none-eabihf/release/libricemath_expmath_capi.a`.
Use the same header and link from firmware without `-ldl -lpthread -lm`.
The panic handler loops forever; firmware must link only one Rust static library.
The gate requires this target and also compiles the no_std code on the host.


### Extended example

The C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-expmath/blob/main/capi/examples/example.c) prints:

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
