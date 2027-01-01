# C library

The C99 interface is declared in `include/ricemath_expmath.h`.
See [the C API page](../docs/c-api.md) for installation and the function contracts.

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
