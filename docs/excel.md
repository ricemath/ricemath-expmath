# Excel add-in

## Status

The Office.js add-in in `excel/` exposes 27 custom functions in the `EXPMATH`
namespace. Nothing is published: no AppSource listing and no npm package. Use the
local checkout. The XLL chain follows this Office.js chain; no XLL is supplied here.

## Functions

All arguments and results are unitless. Floating-point calculations use double
precision only (`f64`); there is no Excel `f32` selector. Parameters below are in
worksheet argument order. Ranges flatten row by row; coefficient ranges are in
increasing powers. Functions return dynamic arrays: keep adjacent cells free.

`i64` means -2^63 through 2^63 - 1; `u64` means 0 through 2^64 - 1; `u32` means
0 through 2^32 - 1. Supply large integer inputs as digit text (for example,
`"9007199254740993"`), since an Excel number may already have lost integer digits.
Integer outputs outside JavaScript's safe range, ±(2^53 - 1), are digit text.
Counts and capacities are numbers, not text. Unless a smaller limit is stated,
capacities are integers from 0 through 16,777,216; the wrapper also limits each
packed argument list to 16,777,216 values. A valid capacity does not guarantee that
a numerical result exists or fits in a 64-bit integer.

The argument descriptions follow `excel/generated/functions.json`, generated from
`excel/src/functions.ts`. The Rust column names the underlying core function.

| Excel name | Arguments (units and ranges) | Rust function |
| --- | --- | --- |
| `EXPMATH.CF_TERMS` | `x`: Unitless finite real: zero or 2^-62 <= &#124;x&#124; < 2^62; `terms`: Unitless output capacity, integer >= 1 (maximum 16777214). | `contfrac::cf_terms` |
| `EXPMATH.CONVERGENTS` | `terms`: Unitless i64 integer or digit-text range, nonempty; entries after the first >= 1, row by row; `p`: Unitless numerator output length, integer equal to the number of terms; `q`: Unitless denominator output length, integer equal to the number of terms. | `contfrac::convergents` |
| `EXPMATH.CF_VALUE` | `terms`: Unitless i64 integer or digit-text range, nonempty; entries after the first >= 1, row by row. | `contfrac::cf_value` |
| `EXPMATH.LLL_REDUCE` | `basis`: Unitless integer range, row by row; 1 to 8 vectors, &#124;entry&#124; <= 2^20; `dim`: Unitless vector dimension, integer from 1 to 8; must divide the entry count. | `lll::lll_reduce` |
| `EXPMATH.HERMITE_NORMAL_FORM` | `a`: Unitless i64 matrix, row by row; 1 through 8 rows and columns; magnitude <= 2^20; `cols`: Unitless column count, integer 1 through 8. | `lll::hermite_normal_form` |
| `EXPMATH.SMITH_NORMAL_FORM` | `a`: Unitless i64 matrix, row by row; 1 through 8 rows and columns; magnitude <= 2^20; `cols`: Unitless column count, integer 1 through 8; `diag`: Unitless diagonal capacity, integer at least min(rows, cols). | `lll::smith_normal_form` |
| `EXPMATH.INTEGER_KERNEL` | `a`: Unitless i64 matrix, row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20; `cols`: Unitless column count, integer 1 through 8; `kernel`: Unitless output capacity, integer at least cols * cols. | `lll::integer_kernel` |
| `EXPMATH.SOLVE_INTEGER` | `a`: Unitless i64 matrix, row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20; `cols`: Unitless column count, integer 1 through 8; `b`: Unitless i64 right-hand side range, one entry per row, magnitude <= 2^20; `x`: Unitless solution capacity, integer at least cols. | `lll::solve_integer` |
| `EXPMATH.PADE` | `c`: Unitless finite coefficients in increasing powers; at least num + den - 1; `num`: Unitless numerator capacity, positive integer; `den`: Unitless denominator capacity, positive integer; `work`: Unitless work capacity, integer at least den * (den - 1). | `pade::pade` |
| `EXPMATH.PADE_EVAL` | `num`: Unitless nonempty finite coefficients, increasing powers; `den`: Unitless nonempty finite coefficients, increasing powers; `x`: Unitless finite evaluation point. | `pade::pade_eval` |
| `EXPMATH.SERIES_RECIPROCAL` | `f`: Unitless finite Taylor coefficients, at least out entries; unused entries are ignored; `out`: Unitless output capacity, integer 1 through 32. | `pade::series_reciprocal` |
| `EXPMATH.SERIES_EXP` | `f`: Unitless finite Taylor coefficients, at least out entries; unused entries are ignored; `out`: Unitless output capacity, integer 1 through 32. | `pade::series_exp` |
| `EXPMATH.SERIES_LOG` | `f`: Unitless finite Taylor coefficients, at least out entries; unused entries are ignored; `out`: Unitless output capacity, integer 1 through 32. | `pade::series_log` |
| `EXPMATH.PSLQ` | `x`: Unitless finite range of 2 through 8 entries; `max_coeff`: Unitless positive i64 integer or digit text; `max_iter`: Unitless iteration limit, u32 integer; `rel`: Unitless relation capacity, integer equal to x length. | `pslq::pslq` |
| `EXPMATH.FIND_POLY` | `x`: Unitless finite real; `max_coeff`: Unitless positive i64 integer or digit text; `max_iter`: Unitless iteration limit, u32 integer; `coeffs`: Unitless coefficient capacity, integer 2 through 8. | `identify::find_poly` |
| `EXPMATH.IDENTIFY_LINEAR` | `x`: Unitless finite real; `basis`: Unitless finite range of 1 through 7 constants; `max_coeff`: Unitless positive i64 integer or digit text; `max_iter`: Unitless iteration limit, u32 integer; `coeffs`: Unitless output capacity, integer equal to basis length + 1. | `identify::identify_linear` |
| `EXPMATH.SQRT_CF` | `n`: Unitless u64 integer or digit text, including squares and zero; `terms`: Unitless output capacity, nonnegative integer. | `quadratic::sqrt_cf` |
| `EXPMATH.PELL` | `n`: Unitless nonsquare u64 integer or digit text. | `quadratic::pell` |
| `EXPMATH.PELL_NEGATIVE` | `n`: Unitless nonsquare u64 integer or digit text. | `quadratic::pell_negative` |
| `EXPMATH.QUADRATIC_CF` | `p`: Unitless i64 integer or digit text, magnitude at most 2^20; `q`: Unitless nonzero i64 integer or digit text, magnitude at most 2^20; divides d - p*p; `d`: Unitless nonsquare u64 integer or digit text, at most 2^40; `terms`: Unitless output capacity, nonnegative integer. | `quadratic::quadratic_cf` |
| `EXPMATH.PELL_NTH` | `n`: Unitless nonsquare u64 integer or digit text; `k`: Unitless positive u32 integer index. | `quadratic::pell_nth` |
| `EXPMATH.PELL_GENERAL` | `n`: Unitless nonsquare u64 integer or digit text, at least 2; `c`: Unitless i64 integer or digit text, 0 < c*c < n; `out`: Unitless output pair capacity, nonnegative integer. | `quadratic::pell_general` |
| `EXPMATH.PELL_GENERAL_NEXT` | `n`: Unitless nonsquare u64 integer or digit text, at least 2; `x`: Unitless u64 solution coordinate or digit text; `y`: Unitless positive u64 solution coordinate or digit text. | `quadratic::pell_general_next` |
| `EXPMATH.FAREY_NEIGHBORS` | `p`: Unitless i64 integer or digit text, magnitude at most 2^31; coprime to q; `q`: Unitless denominator, integer 1 through 2^31; `n`: Unitless order, integer q through 2^31. | `rational::farey_neighbors` |
| `EXPMATH.SIMPLEST_BETWEEN` | `p1`: Unitless reduced left numerator, i64 integer or digit text, magnitude at most 2^31; `q1`: Unitless left denominator, integer 1 through 2^31; `p2`: Unitless reduced right numerator, i64 integer or digit text, magnitude at most 2^31; `q2`: Unitless right denominator, integer 1 through 2^31. | `rational::simplest_between` |
| `EXPMATH.BEST_RATIONAL` | `x`: Unitless finite real, zero or 2^-30 <= magnitude < 2^30; `max_den`: Unitless denominator bound, integer 1 through 2^31. | `rational::best_rational` |
| `EXPMATH.RATIONAL_WITHIN` | `x`: Unitless finite real, zero or 2^-30 <= magnitude < 2^30; `tol`: Unitless finite tolerance, 2^-30 through 2^30. | `rational::rational_within` |

`SERIES_RECIPROCAL` requires a nonzero constant coefficient; `SERIES_LOG` requires
a positive constant coefficient. Both reject nonfinite coefficients in the used
prefix. `PADE_EVAL` fails when its denominator evaluates to zero.

Most array results spill into one row. Field order is:

- `CF_TERMS`: n, complete (TRUE/FALSE), terms; `CONVERGENTS`: all numerators,
  then all denominators; `SQRT_CF`: a0, period, terms; `QUADRATIC_CF`: n, period, terms.
- `LLL_REDUCE`: swaps, basis; normal forms: rank, then matrix (`SMITH_NORMAL_FORM`
  includes diagonal entries before the matrix); `INTEGER_KERNEL`: rank, kernel.
- `PADE`: numerator coefficients, then denominator coefficients; `PSLQ`:
  iterations, relation coefficients; Pell functions: x, y; `PELL_GENERAL`: count,
  then x, y for each output pair.
- `FAREY_NEIGHBORS`: p1, q1, p2, q2; rational approximations and
  `SIMPLEST_BETWEEN`: p, q.

`SOLVE_INTEGER`, the three `SERIES_*` functions, `FIND_POLY`, and `IDENTIFY_LINEAR`
spill into one column. Polynomial coefficients are in increasing powers;
`IDENTIFY_LINEAR` returns the x coefficient followed by basis coefficients.
`CF_VALUE` and `PADE_EVAL` return scalars. Capacity-sized results retain unused
entries: use n, period, or count to find the populated part. PSLQ and recognition
results are numerical candidates, not proofs.

## Errors

| Failure | Cell | Hover message |
| --- | --- | --- |
| Invalid input (`InvalidInput`, including adapter integer checks) | `#NUM!` | Input field and reason |
| No result (`NoValue`, including overflow or a failed search) | `#NUM!` | Input field, when present, and reason |
| Other wrapper status (including bad call) | `#VALUE!` | Input field and reason |

The adapter uses the low byte of the status to select the cell code. The shared
runtime creates a `CustomFunctions.Error`; its hover message is `field: reason`.
For example, `=EXPMATH.PELL(4)` gives `#NUM!`, with
`n: must not be a perfect square`. The runtime's factory also supports `#N/A`,
but no current status selects it. Unrelated JavaScript exceptions and WebAssembly
traps pass through the adapter; they do not receive this status mapping.

## How it works

The shared runtime page `excel/src/functions.html` loads Office.js and
`register.js`. On `Office.onReady`, registration loads the local wasm bytes,
calls `setEngine`, installs the Excel error factory, and associates every id with
its TypeScript adapter. The manifest sets the namespace to `EXPMATH` and requests
CustomFunctionsRuntime and SharedRuntime 1.1 with a long-lived shared runtime.

`excel/generated/functions.json` supplies names, parameters, types and descriptions
from JSDoc. Check it with `node excel/tools/addin.mjs functions-json --check`;
regenerate it with `node excel/tools/addin.mjs functions-json` after a deliberate
adapter documentation change. Do not edit generated metadata by hand.

Adapters call `wasm/js/expmath.js`, which marshals arguments to the Rust wasm
module. The numerical methods remain in Rust; the adapter does no numerical
approximation. The [wasm guide](wasm.md) describes the ABI and result bits. Float
results retain the wrapper's f64 bits; integer results are converted to safe
numbers or exact text. Node fixture replay checks the adapter results against
native Rust, including errors. The add-in has no runtime npm dependency.

## Build and sideload

Owner steps; these are not run by the gate as a sideload workflow. Use an Excel
host that supports the manifest's custom functions and shared runtime requirements.
The gate builds files locally but never serves them, uploads a manifest, or opens Excel.

1. Install Node 22 or newer, Rust, and the wasm target as owner toolchain setup:

   ```sh
   rustup target add wasm32-unknown-unknown
   ```

2. From the repository root, build the Rust module and copy it to the location
   consumed by the add-in builder (the gate also prepares this location):

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-expmath-wasm --target wasm32-unknown-unknown
   node --input-type=module -e 'import {mkdirSync,copyFileSync} from "node:fs"; mkdirSync("target/wasm",{recursive:true}); copyFileSync("target/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm","target/wasm/ricemath_expmath_wasm.wasm");'
   ```

3. Install the host lint/build tools using the prefix below, then put their
   `node_modules/.bin` on `PATH`. Build the browser files:

   ```sh
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   node excel/tools/addin.mjs build target/excel/dist
   ```

   This checks metadata and the manifest, emits JavaScript with relative `.js`
   imports, and copies the runtime page, wrapper, metadata, manifest and wasm.
   A `SKIPPED: wasm module has not been built` message means the build lacks the
   numerical module; complete step 2 before sideloading.

4. Serve `target/excel/dist` over HTTPS on `localhost:3000` using an owner-managed
   static server and a locally trusted certificate. Preserve the directory tree:
   the page is `/excel/src/functions.html`, the script is `/excel/src/register.js`,
   the metadata is `/excel/generated/functions.json`, and wasm is beside the script.
   The manifest URLs are sideload placeholders, not a hosted service.
5. In Excel, choose **Insert > Add-ins > Upload My Add-in**, then select
   `target/excel/dist/excel/manifest.xml`. Availability and menu wording depend on
   the host and its add-in policy. Enter `=EXPMATH.PELL(2)` in a clear cell to see
   a two-cell row. Hover an error cell to see the reason.
6. The online `office-addin-manifest validate` command is a separate owner check
   with network access; the gate runs only the repository's offline manifest
   check. No AppSource submission or npm publication is part of this workflow.

## Lint and tests

Owner setup installs tools outside the package, not runtime dependencies:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate uses this prefix, or the override `RICEMATH_JS_TOOLS`, and never runs
`npm install`. From the repository root, run `nice -n 10 tools/gate.sh`.
The Excel steps are:

- Check `functions.json` against JSDoc.
- Run `tsc --strict --noEmit` for the adapters and Node tests, with erasable syntax.
- Run ESLint with typescript-eslint strict checks and `prettier --check excel`.
  Exceptions must use `// eslint-disable-next-line <rule> -- <reason>` on the
  smallest necessary line; a missing rule or reason fails the gate.
- Check the manifest's structure, namespace and resources offline.
- Run every `excel/tests/*.test.ts` with `node --experimental-strip-types --test`,
  `RICEMATH_EXPMATH_WASM` naming the wasm module and `RICEMATH_EXPMATH_RESULTS`
  naming the native fixture replay. No Excel installation is needed. The tests
  check dispatch, all f64 fixture results, generated resources, build output,
  and the source and output of the example below. Output drift names the document line.
- Build the add-in into `target/excel/dist`.

Missing optional tools or the wasm target produce explicit `SKIPPED:` messages.
A successful complete gate ends with `GATE GREEN`. The gate does not test an
Excel UI session, HTTPS certificates, sideloading, or the online validator.

## Example

[excel/examples/example.ts](../excel/examples/example.ts) loads its first argument
as the wasm module and uses the same adapters as Excel. Five formulas cover five
modules; numerical cells are printed to 12 significant digits, with spill columns
separated by commas and spill rows by semicolons. These English-locale formulas
use commas for arguments; adjust separators for the Excel locale.

The last two rows show a core `#NUM!` and a `#VALUE!` transport diagnostic. The
transport diagnostic deliberately calls an unknown wrapper function through the
error mapper; it is not a worksheet formula. It demonstrates the error path
without an oversized allocation or a damaged wasm instance. Node uses the default
error factory's text; Excel uses the same code and message in an error cell.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_expmath_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (spill columns separated by commas; rows by semicolons)
=EXPMATH.CF_VALUE({1,2,2}) | 1.40000000000
=EXPMATH.BEST_RATIONAL(0.5,10) | 1.00000000000, 2.00000000000
=EXPMATH.PELL(2) | 3.00000000000, 2.00000000000
=EXPMATH.PADE_EVAL({1,0.5},{1,-0.5},0.5) | 1.66666666667
=EXPMATH.SERIES_EXP({0,1,0},3) | 1.00000000000; 1.00000000000; 0.500000000000
=EXPMATH.PELL(4) | #NUM!: n: must not be a perfect square
transport diagnostic (not a worksheet formula) | #VALUE!: unknown_function: unknown function name
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/expmath.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { best_rational, cf_value, pade_eval, pell, series_exp } from "../src/functions.ts";
import type { Cell } from "../src/engine.ts";

const path = process.argv[2];
if (!path) throw new Error("Pass the WebAssembly module path as the first argument");
setEngine(await load(await readFile(path)));

function show(formula: string, fn: () => number | Cell[][]): void {
  try {
    const result = fn();
    const rows = typeof result === "number" ? [[result]] : result;
    const text = rows
      .map((row: Cell[]): string =>
        row
          .map((value: Cell): string =>
            typeof value === "number" ? value.toPrecision(12) : String(value),
          )
          .join(", "),
      )
      .join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result (spill columns separated by commas; rows by semicolons)");
show("=EXPMATH.CF_VALUE({1,2,2})", (): number => cf_value([[1, 2, 2]]));
show("=EXPMATH.BEST_RATIONAL(0.5,10)", (): Cell[][] => best_rational(0.5, 10));
show("=EXPMATH.PELL(2)", (): Cell[][] => pell(2));
show("=EXPMATH.PADE_EVAL({1,0.5},{1,-0.5},0.5)", (): number =>
  pade_eval([[1, 0.5]], [[1, -0.5]], 0.5),
);
show("=EXPMATH.SERIES_EXP({0,1,0},3)", (): Cell[][] => series_exp([[0, 1, 0]], 3));
show("=EXPMATH.PELL(4)", (): Cell[][] => pell(4));
// Demonstrate the transport error mapping without corrupting an instance or allocating a huge range.
show("transport diagnostic (not a worksheet formula)", (): number =>
  call((): number => Number(engine().f64.call("unknown_function", []))),
);
```
