# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (`ricemath-expmath-wasm`, not published) builds a WebAssembly module with a
plain C ABI: no wasm-bindgen and no import. One numbered call takes a list of f64 values and gives a list
of f64 values.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/` with the calls of 27 functions, this document | done |
| 2 | JavaScript wrapper | done |
| 3 | Gate step with the types check and the fixture replay | done |
| 4 | Document and example | done |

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

## JavaScript wrapper

`wasm/js/expmath.js` is an ES module for Node 22 and browsers. Its runtime exports are
`STATUS` (frozen C status kinds plus `BAD_CALL: 100`), `ExpmathError`, and `load`.
The adjacent hand-written `expmath.d.ts` declares the API and exports result types.
The private package has no dependencies or scripts.

`await load(source)` accepts an `ArrayBuffer`, an array-buffer view (including a Node
Buffer, respecting its offset and length), or a compiled `WebAssembly.Module`.
It performs no imports, network requests, or filesystem operations. The returned object
has exactly `version`, `exports` (raw module exports), `functionNames` (in module order),
`f64`, and `f32`. Each precision object has the same members. Function numbers are
looked up by name in `functionNames`.

Members take positional arguments in the order below. `call(name, args)` takes the
module's snake_case function name and an array of those same positional arguments,
including nested arrays for slices. Integers marked i64/u64 in the ABI table are
`bigint`; all other scalar inputs are numbers. Slices are ordinary readonly arrays.
Explicit lengths retain their ABI meaning; `b_len` and `num_len` must match their
respective slices. The wrapper performs no numerical calculations.

| Member | Arguments | Result |
| --- | --- | --- |
| `call` | name, args | same as named member |
| `cfTerms` | x, terms_len | { n, complete, terms } |
| `convergents` | terms | { p, q } |
| `cfValue` | terms | number |
| `lllReduce` | dim, basis | { swaps, basis } |
| `hermiteNormalForm` | cols, a | { rank, a } |
| `smithNormalForm` | cols, diag_len, a | { rank, diag, a } |
| `integerKernel` | cols, kernel_len, a | { rank, kernel } |
| `solveInteger` | cols, b_len, x_len, a, b | bigint array |
| `pade` | num_len, den_len, work_len, c | { num, den } |
| `padeEval` | x, num_len, num, den | number |
| `seriesReciprocal`, `seriesExp`, `seriesLog` | f | number array |
| `pslq` | max_coeff, max_iter, x | { iterations, rel } |
| `findPoly` | x, max_coeff, max_iter, coeffs_len | bigint array |
| `identifyLinear` | x, max_coeff, max_iter, basis | bigint array |
| `sqrtCf` | n, terms_len | { a0, period, terms } |
| `pell`, `pellNegative` | n | { x, y } |
| `quadraticCf` | p, q, d, terms_len | { n, period, terms } |
| `pellNth` | n, k | { x, y } |
| `pellGeneral` | n, c, out_len | { count, out: [{ x, y }, ...] } |
| `pellGeneralNext` | n, x, y | { x, y } |
| `fareyNeighbors` | p, q, n | { p1, q1, p2, q2 } |
| `simplestBetween` | p1, q1, p2, q2 | { p, q } |
| `bestRational` | x, max_den | { p, q } |
| `rationalWithin` | x, tol | { p, q } |

Results and their arrays are frozen copies, safe to keep after another call or memory
growth. Output arrays retain the full requested length, including unused entries;
`n`, `count`, or `period` describes the populated portion as specified by the core.
`ExpmathError` extends `Error`: `status` is the complete numeric C code, `code` is the
module's status name (`invalid_input`, `no_value`, or `bad_call`), `input` is the detail
field, and `reason` is the detail reason. Unknown names throw status 100 before any
module export is called. Wrapper argument type/range failures also throw status 100.

## Install from npm

```sh
npm install @ricemath/expmath
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/expmath.
The sections below tell how to build the module from source.

## Build

The owner installs the target once as a toolchain setup step:

```sh
rustup target add wasm32-unknown-unknown
```

From the repository root, build the module offline:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-expmath-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm`.
The JavaScript wrapper stays in `wasm/js/`; it has no build step.

## Use from Node

Use Node 22 or newer. Read the module bytes, then pass them to `load`:

```js
import { readFile } from 'node:fs/promises';
import { load } from './wasm/js/expmath.js';
const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm'));
console.log(m.f64.bestRational(0.5, 10)); // { p: 1n, q: 2 }
console.log(m.f32.pell(2n));             // { x: 3n, y: 2n }
```

Run this ES module from the repository root, or save it there with an `.mjs` extension.
The example below takes the module path as its first command-line argument.

## Rules

- Use one instance per thread. Each instance owns argument, result and error storage;
  calls on the same instance must not overlap. Call `load` separately in each worker.
- The module import list is empty: `WebAssembly.Module.imports(module)` returns `[]`.
  There are no WASI, JavaScript or other host imports. The wrapper instantiates with `{}`.
- `f32` calls round each float input to f32 before calculation and widen float results
  to JavaScript numbers. Integer arguments remain exact `bigint` values.
- Argument lists and individual length arguments have a limit of 16,777,216 values.
  Requests above the limit fail; numerical functions also retain their documented core limits.
- A Rust panic traps as a `WebAssembly.RuntimeError`. It is not an `ExpmathError`;
  ordinary input errors carry the status, code, input and reason described above.
- The JavaScript package has no dependencies. The Rust workspace member `ricemath-expmath-wasm`
  has publishing disabled.

## Example

The program [wasm/js/example.mjs](../wasm/js/example.mjs) calls members from four
modules, uses both precisions, and prints a core error with its details.
Every numerical result comes from the WebAssembly module.

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm
```

The gate compares its output with this block:

<!-- expected output of wasm/js/example.mjs -->
```text
cf: 2 false 2 1
rational: 1/2
pell: 3 2
pade: 1.6666666666666667
error: 257 invalid_input n: must not be a perfect square
```

## Tests and proof of equal bits

`tools/gate.sh` builds the module, checks declarations with `wasm/tests/check-types.mjs`, then runs
`wasm/examples/fixture_results.rs` and `wasm/tests/replay.mjs` under Node.
The step prints `SKIPPED:` when Node or the WebAssembly target is absent.
The native example includes nine fixture files. Each representable row emits tab-separated `R`, precision, function number,
file:line:case, argument bits, result bits, status, and detail field. Slots have 16 hex digits; `-` means an empty list or field.
`END` counts `R` rows. `S` identifies each omitted file:line, function, and case.
The replay checks 3,887 rows, every function number, status, detail field and every result bit
(including NaNs), with at most 20 differences printed. It rejects missing or duplicate rows and checks three named members
against `call` in both precisions. Type checks compare exports and declarations, precision objects and `Functions`, and privacy.

The unchanged ABI cannot represent 106 rows. These omissions are checked explicitly:

| Fixture file and physical lines | Reason; native test covering the case |
| --- | --- |
| `tests/fixtures/cases.tsv`: 509–510; `cases_f32.tsv`: 402–403 | Independent convergent output lengths; `tests/contfrac.rs::replay_f64_and_f32` |
| `tests/fixtures/cases.tsv`: 943, 995; `cases_f32.tsv`: 824, 863 | Short relation/coefficient buffers; `tests/pslq.rs::replay_f64_and_f32`, `tests/identify.rs::replay_f64_and_f32` |
| `tests/data/series.tsv`, `series_f32.tsv`: 140–143, 281–284, 421–424 | Independent input/output lengths; `tests/series.rs::replay_f64_and_f32` |
| `tests/data/kernel.tsv`: 83, 91 | Host-sized column count exceeds ABI limit; `tests/kernel.rs::replay_every_row` |
| `tests/fixtures/cases.tsv`: 1208–1243; `cases_f32.tsv`: 1076–1111 | Constants have no numbered ABI; `tests/constants.rs::replay_f64_and_f32` |
