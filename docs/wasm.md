# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (`ricemath-expmath-wasm`, not published) builds a WebAssembly module with a
plain C ABI: no wasm-bindgen and no import. One numbered call takes a list of f64 values and gives a list
of f64 values.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/` with the calls of 27 functions, this document | done |
| 2 | JavaScript wrapper | not started |
| 3 | Gate step with the types check and the fixture replay | not started |
| 4 | Document and example | not started |

## Module ABI

Call order: `rm_expmath_wasm_args(count)` sizes the argument list and returns its address (0 above
16777216 values); the host writes `count` f64 values there; `rm_expmath_wasm_call(function)` (or
`rm_expmath_wasm_call_f32`, which rounds each float argument to f32) returns a status; then
`rm_expmath_wasm_result_ptr()` and `rm_expmath_wasm_result_len()` give the result list. An address is a
u32. Other exports: `rm_expmath_wasm_error_ptr`, `rm_expmath_wasm_function_count`,
`rm_expmath_wasm_function_name(function)`, `rm_expmath_wasm_status_name(status)`,
`rm_expmath_wasm_version`. Read a result before the next call: the lists are reused.

Status: 0 is success; a core error gives its code of the C library (`docs/c-api.md`: kind 1 or 2, plus 256
times the position of the argument by the Rust parameter names); 100 (`RM_EXPMATH_WASM_BAD_CALL`) is an
unknown function number, a wrong argument count or a list above 16777216 values. After a failure the result
list is empty. `rm_expmath_wasm_error_ptr()` is the address of one `RmExpmathErrorDetail` record of the C
library (`code`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`, `field[32]`,
`reason[128]`, C layout), set by the last call.

Values: an `i64` or `u64` travels as its bit pattern in an f64 slot (`f64::from_bits`; the wrapper gives
`BigInt`). A count, a `u32` and a length are plain numbers (whole, 0 or more). A float is a number.
A float result of the f32 call is widened to f64. A slice argument is the rest of the list; where a call has
two slices, the first has a length prefix. Output lengths are arguments (`*_len` below).

| No | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `cf_terms` | x, terms_len | n, complete (0 or 1), terms (i64) |
| 1 | `convergents` | terms (i64) | p (i64), q (i64), each as long as terms |
| 2 | `cf_value` | terms (i64) | value |
| 3 | `lll_reduce` | dim, basis (i64) | swaps, basis (i64) |
| 4 | `hermite_normal_form` | cols, a (i64) | rank, a (i64) |
| 5 | `smith_normal_form` | cols, diag_len, a (i64) | rank, diag (i64), a (i64) |
| 6 | `integer_kernel` | cols, kernel_len, a (i64) | rank, kernel (i64) |
| 7 | `solve_integer` | cols, b_len, x_len, a (i64), b (i64, last b_len) | x (i64) |
| 8 | `pade` | num_len, den_len, work_len, c | num, den |
| 9 | `pade_eval` | x, num_len, num, den | value |
| 10 | `series_reciprocal` | f | out, as long as f |
| 11 | `series_exp` | f | out, as long as f |
| 12 | `series_log` | f | out, as long as f |
| 13 | `pslq` | max_coeff (i64), max_iter, x | iterations, rel (i64), as long as x |
| 14 | `find_poly` | x, max_coeff (i64), max_iter, coeffs_len | coeffs (i64) |
| 15 | `identify_linear` | x, max_coeff (i64), max_iter, basis | coeffs (i64), basis length + 1 |
| 16 | `sqrt_cf` | n (u64), terms_len | a0 (u64), period, terms (u64) |
| 17 | `pell` | n (u64) | x (u64), y (u64) |
| 18 | `quadratic_cf` | p (i64), q (i64), d (u64), terms_len | n, period, terms (i64) |
| 19 | `pell_negative` | n (u64) | x (u64), y (u64) |
| 20 | `pell_nth` | n (u64), k | x (u64), y (u64) |
| 21 | `pell_general` | n (u64), c (i64), out_len | count, then out_len pairs x, y (u64) |
| 22 | `pell_general_next` | n (u64), x (u64), y (u64) | x (u64), y (u64) |
| 23 | `farey_neighbors` | p (i64), q, n | p1 (i64), q1, p2 (i64), q2 |
| 24 | `simplest_between` | p1 (i64), q1, p2 (i64), q2 | p (i64), q |
| 25 | `best_rational` | x, max_den | p (i64), q |
| 26 | `rational_within` | x, tol | p (i64), q |

The function numbers follow the 27 functions of the chain rows (module order of the table), not the 15
export lines of `capi/src/lib.rs`: the C library has no export for most of them.
