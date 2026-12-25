# EXPMATH, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

Here you call it from Excel, as worksheet functions with the prefix `EXPMATH.`. Type a formula such as `=EXPMATH.PELL(61)` in a cell. The result fills the cell and the cells next to it.

Not in this language: constant, constant_dd

A worksheet function would need the constant enum as an argument, and the add-in has no function with an enum argument. Excel has `PI()` and `EXP(1)`, and a cell can hold a constant typed from a reference table.

The reason: the add-in has no mathematical constants. A worksheet function would need the constant name as a text argument. A cell can hold a constant, and Excel has `PI()` and `EXP(1)`. A double-double pair needs two cells of 15 digits each, which Excel cannot show.

## Install

This package is in this repository only. Nothing is published: it has no AppSource listing and no npm package. There are two routes. They register the same function names, so **load only one route at a time**.

- **Office add-in** (this page): choose it for Excel on the web, on Mac, or on Windows. It uses Office.js custom functions and a WebAssembly file. You need Node 22 or later, Rust and a web server for `localhost`. The steps are below.
- **XLL** (a native add-in file for Windows): choose it for 64-bit desktop Excel on Windows when you want no web server. It needs no Office.js and no WebAssembly. It is not signed. The build and the install steps are on the [XLL page](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel-xll.md).

Choose the add-in unless you use 64-bit Excel for Windows and want the native file.

**Supported versions:** an Excel host that supports custom functions and the shared runtime 1.1 that the manifest asks for. For the XLL: 64-bit Excel for Windows only.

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

**Import line.** There is none. After the add-in loads, type `=EXPMATH.` in a cell and Excel offers the functions.

## Quick start

In an empty cell type `=EXPMATH.PELL(61)`. The cell shows `1766319049` and the cell next to it shows `226153980`. In another cell type `=EXPMATH.PELL(4)`. The cell shows `#NUM!`, because 4 is a perfect square. Hover over the cell to read the reason `n: must not be a perfect square`.

The program [excel/examples/example.ts](https://github.com/ricemath/ricemath-expmath/blob/main/excel/examples/example.ts) loads its first argument as the wasm module and uses the same adapters as Excel. Five formulas cover five modules. The last two rows show a core `#NUM!` and a `#VALUE!` transport diagnostic. The transport diagnostic deliberately calls an unknown wrapper function through the error mapper. It is not a worksheet formula. Excel shows the same code and message in an error cell. Numbers print with 12 significant digits, spill columns are separated by commas and spill rows by semicolons. The formulas use commas between arguments (English locale). Change the separators for your locale.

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

## Functions

All arguments and results are unitless. Parameters are in worksheet argument order. Ranges flatten row by row. Coefficient ranges are in increasing powers. Functions return dynamic arrays: keep the cells next to the formula free. Capacities are counts of cells, not bytes. Unless a smaller limit is stated, a capacity is a whole number from 0 through 16,777,216. Each argument list is also limited to 16,777,216 values. A valid capacity does not guarantee that a result exists or fits in a 64-bit integer. Capacity-sized results keep unused cells: use `n`, `period` or `count` to find the filled part. Results of `PSLQ`, `FIND_POLY` and `IDENTIFY_LINEAR` are candidates, not proofs.

| Function | Arguments | Result |
|---|---|---|
| [`EXPMATH.CF_TERMS`](#expmathcf_terms) | `x`, `terms` | A row: `n` (terms written), `complete` (TRUE or FALSE), then the terms. Unused cells hold 0. |
| [`EXPMATH.CONVERGENTS`](#expmathconvergents) | `terms`, `p`, `q` | A row: all numerators `p`, then all denominators `q`. |
| [`EXPMATH.CF_VALUE`](#expmathcf_value) | `terms` | One number (f64). |
| [`EXPMATH.LLL_REDUCE`](#expmathlll_reduce) | `basis`, `dim` | A row: `swaps` (count), then the reduced basis, row by row. |
| [`EXPMATH.HERMITE_NORMAL_FORM`](#expmathhermite_normal_form) | `a`, `cols` | A row: `rank`, then the matrix, row by row. |
| [`EXPMATH.SMITH_NORMAL_FORM`](#expmathsmith_normal_form) | `a`, `cols`, `diag` | A row: `rank`, the diagonal entries, then the matrix, row by row. |
| [`EXPMATH.INTEGER_KERNEL`](#expmathinteger_kernel) | `a`, `cols`, `kernel` | A row: `rank`, then the kernel vectors, row by row. Unused cells hold 0. |
| [`EXPMATH.SOLVE_INTEGER`](#expmathsolve_integer) | `a`, `cols`, `b`, `x` | A column: the solution `x`. |
| [`EXPMATH.PADE`](#expmathpade) | `c`, `num`, `den`, `work` | A row: the numerator coefficients, then the denominator coefficients (lowest power first; the first denominator coefficient is 1). |
| [`EXPMATH.PADE_EVAL`](#expmathpade_eval) | `num`, `den`, `x` | One number (f64). |
| [`EXPMATH.SERIES_RECIPROCAL`](#expmathseries_reciprocal) | `f`, `out` | A column of coefficients of 1/f, lowest power first. |
| [`EXPMATH.SERIES_EXP`](#expmathseries_exp) | `f`, `out` | A column of coefficients of exp(f), lowest power first. |
| [`EXPMATH.SERIES_LOG`](#expmathseries_log) | `f`, `out` | A column of coefficients of log(f), lowest power first. |
| [`EXPMATH.PSLQ`](#expmathpslq) | `x`, `max_coeff`, `max_iter`, `rel` | A row: `iterations` (steps taken), then the relation coefficients. |
| [`EXPMATH.FIND_POLY`](#expmathfind_poly) | `x`, `max_coeff`, `max_iter`, `coeffs` | A column: the coefficients, lowest power first. |
| [`EXPMATH.IDENTIFY_LINEAR`](#expmathidentify_linear) | `x`, `basis`, `max_coeff`, `max_iter`, `coeffs` | A column: the factor of `x`, then the factor of each number in `basis`. |
| [`EXPMATH.SQRT_CF`](#expmathsqrt_cf) | `n`, `terms` | A row: `a0` (first term), `period` (length of the repeat), then the repeating terms. |
| [`EXPMATH.PELL`](#expmathpell) | `n` | A row: `x`, `y`. |
| [`EXPMATH.PELL_NEGATIVE`](#expmathpell_negative) | `n` | A row: `x`, `y`. |
| [`EXPMATH.QUADRATIC_CF`](#expmathquadratic_cf) | `p`, `q`, `d`, `terms` | A row: `n` (length of the start part), `period`, then the terms. |
| [`EXPMATH.PELL_NTH`](#expmathpell_nth) | `n`, `k` | A row: `x`, `y`. |
| [`EXPMATH.PELL_GENERAL`](#expmathpell_general) | `n`, `c`, `out` | A row: `count` (all basic solutions), then `x`, `y` for each pair written. |
| [`EXPMATH.PELL_GENERAL_NEXT`](#expmathpell_general_next) | `n`, `x`, `y` | A row: `x`, `y`. |
| [`EXPMATH.FAREY_NEIGHBORS`](#expmathfarey_neighbors) | `p`, `q`, `n` | A row: `p1`, `q1` (left fraction), `p2`, `q2` (right fraction). |
| [`EXPMATH.SIMPLEST_BETWEEN`](#expmathsimplest_between) | `p1`, `q1`, `p2`, `q2` | A row: `p`, `q`. |
| [`EXPMATH.BEST_RATIONAL`](#expmathbest_rational) | `x`, `max_den` | A row: `p`, `q` (numerator, denominator). |
| [`EXPMATH.RATIONAL_WITHIN`](#expmathrational_within) | `x`, `tol` | A row: `p`, `q` (numerator, denominator). |

### `EXPMATH.CF_TERMS`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:** `=EXPMATH.CF_TERMS(x, terms)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (a cell or a value) | none | Finite real | zero or 2^-62 <= |x| < 2^62. |
| `terms` | number (a cell or a value) | none | Output capacity | integer >= 1 (maximum 16777214). |

- **Result:** A row: `n` (terms written), `complete` (TRUE or FALSE), then the terms. Unused cells hold 0.
- **Errors:** the cell shows `#NUM!` when `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.CF_TERMS -->
```text
=EXPMATH.CF_TERMS(3.5,5) | 2, true, 3, 2, 0, 0, 0
```

- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### `EXPMATH.CONVERGENTS`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:** `=EXPMATH.CONVERGENTS(terms, p, q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range of cells or digit text | none | Integer range | nonempty; entries after the first >= 1, row by row. |
| `p` | number (a cell or a value) | none | Numerator output length | integer equal to the number of terms. |
| `q` | number (a cell or a value) | none | Denominator output length | integer equal to the number of terms. |

- **Result:** A row: all numerators `p`, then all denominators `q`.
- **Errors:** the cell shows `#NUM!` when `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.CONVERGENTS -->
```text
=EXPMATH.CONVERGENTS({1,2,2},3,3) | 1, 3, 7, 1, 2, 5
```

- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### `EXPMATH.CF_VALUE`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:** `=EXPMATH.CF_VALUE(terms)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range of cells or digit text | none | Integer range | nonempty; entries after the first >= 1, row by row. |

- **Result:** One number (f64).
- **Errors:** the cell shows `#NUM!` when `terms` is empty or has a term below 1 after the first; or the value is not finite. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.CF_VALUE -->
```text
=EXPMATH.CF_VALUE({1,2,2}) | 1.4
```

- **Method:** It works from the last term back to the first, with one division for each term.

### `EXPMATH.LLL_REDUCE`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:** `=EXPMATH.LLL_REDUCE(basis, dim)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `basis` | range of cells | none | Integer range | row by row; 1 to 8 vectors, |entry| <= 2^20. |
| `dim` | number (a cell or a value) | none | Vector dimension | integer from 1 to 8; must divide the entry count. |

- **Result:** A row: `swaps` (count), then the reduced basis, row by row.
- **Errors:** the cell shows `#NUM!` when `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.LLL_REDUCE -->
```text
=EXPMATH.LLL_REDUCE({1,0,5,1},2) | 0, 1, 0, 0, 1
```

- **Method:** It runs the LLL method with exact whole numbers.

### `EXPMATH.HERMITE_NORMAL_FORM`

- **In plain words:** Rewrites a small whole-number matrix in Hermite normal form: a staircase form that you reach with whole-number row steps. Use it to get one standard form for the rows of a matrix.
- **Call:** `=EXPMATH.HERMITE_NORMAL_FORM(a, cols)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none | Matrix | row by row; 1 through 8 rows and columns; magnitude <= 2^20. |
| `cols` | number (a cell or a value) | none | Column count | integer 1 through 8. |

- **Result:** A row: `rank`, then the matrix, row by row.
- **Errors:** the cell shows `#NUM!` when `cols` is outside 1 to 8; the length of the matrix is not a multiple of `cols`; there are more than 8 rows; an entry is above 2^20 in size (input errors); or a number overflows (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.HERMITE_NORMAL_FORM -->
```text
=EXPMATH.HERMITE_NORMAL_FORM({2,4,4,-6},2) | 2, 2, 4, 0, 14
```

- **Method:** It uses Euclid steps on pairs of rows, makes each pivot positive and reduces the entries above it.

### `EXPMATH.SMITH_NORMAL_FORM`

- **In plain words:** Finds the Smith normal form of a small whole-number matrix: the diagonal numbers, each of which divides the next one. Use it to learn the structure of the matrix.
- **Call:** `=EXPMATH.SMITH_NORMAL_FORM(a, cols, diag)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none | Matrix | row by row; 1 through 8 rows and columns; magnitude <= 2^20. |
| `cols` | number (a cell or a value) | none | Column count | integer 1 through 8. |
| `diag` | number (a cell or a value) | none | Diagonal capacity | integer at least min(rows, cols). |

- **Result:** A row: `rank`, the diagonal entries, then the matrix, row by row.
- **Errors:** the cell shows `#NUM!` when `cols` is outside 1 to 8; the matrix shape or an entry is outside the limits; or the diagonal list is too short (input errors); or a number overflows (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.SMITH_NORMAL_FORM -->
```text
=EXPMATH.SMITH_NORMAL_FORM({2,4,4,-6},2,2) | 2, 2, 14, 2, 0, 0, -14
```

- **Method:** It picks the smallest entry as pivot, clears its row and column with Euclid steps, and repeats.

### `EXPMATH.INTEGER_KERNEL`

- **In plain words:** Finds whole-number vectors x that give zero when the matrix multiplies them (A times x equals 0). Use it to find the whole-number solutions of a system with zero on the right.
- **Call:** `=EXPMATH.INTEGER_KERNEL(a, cols, kernel)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none | Matrix | row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20. |
| `cols` | number (a cell or a value) | none | Column count | integer 1 through 8. |
| `kernel` | number (a cell or a value) | none | Output capacity | integer at least cols * cols. |

- **Result:** A row: `rank`, then the kernel vectors, row by row. Unused cells hold 0.
- **Errors:** the cell shows `#NUM!` when `cols` is 0; the matrix shape or an entry is outside the limits (rows plus columns must be 8 or less); or the output list is too short (input errors); or a number overflows (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.INTEGER_KERNEL -->
```text
=EXPMATH.INTEGER_KERNEL({2,3},2,4) | 1, 3, -2, 0, 0
```

- **Method:** It reduces the matrix with whole-number row steps in the Hermite form of the transpose joined to the identity.

### `EXPMATH.SOLVE_INTEGER`

- **In plain words:** Finds one whole-number solution x of A times x equals b. Use it to solve a system that must have whole-number answers.
- **Call:** `=EXPMATH.SOLVE_INTEGER(a, cols, b, x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none | Matrix | row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20. |
| `cols` | number (a cell or a value) | none | Column count | integer 1 through 8. |
| `b` | range of cells | none | Right-hand side range | one entry per row, magnitude <= 2^20. |
| `x` | number (a cell or a value) | none | Solution capacity | integer at least cols. |

- **Result:** A column: the solution `x`.
- **Errors:** the cell shows `#NUM!` when `cols` is 0; the matrix shape, `b` or an entry is outside the limits (input errors); or a number overflows, or no whole-number solution exists (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.SOLVE_INTEGER -->
```text
=EXPMATH.SOLVE_INTEGER({2,3},2,{1},2) | 2; -1
```

- **Method:** It reduces the transpose of the matrix with whole-number steps and then back-substitutes; free values are 0.

### `EXPMATH.PADE`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:** `=EXPMATH.PADE(c, num, den, work)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | range of cells | none | Finite coefficients in increasing powers | at least num + den - 1. |
| `num` | number (a cell or a value) | none | Numerator capacity | positive integer. |
| `den` | number (a cell or a value) | none | Denominator capacity | positive integer. |
| `work` | number (a cell or a value) | none | Work capacity | integer at least den * (den - 1). |

- **Result:** A row: the numerator coefficients, then the denominator coefficients (lowest power first; the first denominator coefficient is 1).
- **Errors:** the cell shows `#NUM!` when `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.PADE -->
```text
=EXPMATH.PADE({1,1,0.5},2,2,2) | 1, 0.5, 1, -0.5
```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `EXPMATH.PADE_EVAL`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:** `=EXPMATH.PADE_EVAL(num, den, x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `num` | range of cells | none | Nonempty finite coefficients | increasing powers. |
| `den` | range of cells | none | Nonempty finite coefficients | increasing powers. |
| `x` | number (a cell or a value) | none | Finite evaluation point. | none |

- **Result:** One number (f64).
- **Errors:** the cell shows `#NUM!` when `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.PADE_EVAL -->
```text
=EXPMATH.PADE_EVAL({1,0.5},{1,-0.5},0.5) | 1.66666666667
```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `EXPMATH.SERIES_RECIPROCAL`

- **In plain words:** Gives the first terms of the power series of 1 divided by a power series. Use it to invert a series before `pade`.
- **Call:** `=EXPMATH.SERIES_RECIPROCAL(f, out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | range of cells | none | Finite Taylor coefficients | at least out entries; unused entries are ignored. |
| `out` | number (a cell or a value) | none | Output capacity | integer 1 through 32. |

- **Result:** A column of coefficients of 1/f, lowest power first.
- **Errors:** the cell shows `#NUM!` when the output length is outside 1 to 32, or `f` has too few terms, a value that is not finite, or a first term of 0 (input errors); or an output value is not finite (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.SERIES_RECIPROCAL -->
```text
=EXPMATH.SERIES_RECIPROCAL({1,-1,0},3) | 1; 1; 1
```

- **Method:** It uses the rule g0 = 1/f0 and gi = minus the sum of fk times g(i-k), divided by f0.

### `EXPMATH.SERIES_EXP`

- **In plain words:** Gives the first terms of the power series of e raised to a power series. Use it to build the series of an exponential.
- **Call:** `=EXPMATH.SERIES_EXP(f, out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | range of cells | none | Finite Taylor coefficients | at least out entries; unused entries are ignored. |
| `out` | number (a cell or a value) | none | Output capacity | integer 1 through 32. |

- **Result:** A column of coefficients of exp(f), lowest power first.
- **Errors:** the cell shows `#NUM!` when the output length is outside 1 to 32, or `f` has too few terms or a value that is not finite (input errors); or an output value is not finite (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.SERIES_EXP -->
```text
=EXPMATH.SERIES_EXP({0,1,0},3) | 1; 1; 0.5
```

- **Method:** It uses the rule g0 = exp(f0) and gi = the sum of k times fk times g(i-k), divided by i.

### `EXPMATH.SERIES_LOG`

- **In plain words:** Gives the first terms of the power series of the natural logarithm of a power series. Use it to build the series of a logarithm.
- **Call:** `=EXPMATH.SERIES_LOG(f, out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | range of cells | none | Finite Taylor coefficients | at least out entries; unused entries are ignored. |
| `out` | number (a cell or a value) | none | Output capacity | integer 1 through 32. |

- **Result:** A column of coefficients of log(f), lowest power first.
- **Errors:** the cell shows `#NUM!` when the output length is outside 1 to 32, or `f` has too few terms, a value that is not finite, or a first term that is not above 0 (input errors); or an output value is not finite (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.SERIES_LOG -->
```text
=EXPMATH.SERIES_LOG({1,1,0},3) | 0; 1; -0.5
```

- **Method:** It uses the rule g0 = ln(f0) and a sum over the earlier terms, divided by f0.

### `EXPMATH.PSLQ`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:** `=EXPMATH.PSLQ(x, max_coeff, max_iter, rel)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of cells | none | Finite range of 2 through 8 entries. | none |
| `max_coeff` | number (a cell or a value) or digit text | none | Positive integer. | none |
| `max_iter` | number (a cell or a value) | none | Iteration limit | integer. |
| `rel` | number (a cell or a value) | none | Relation capacity | integer equal to x length. |

- **Result:** A row: `iterations` (steps taken), then the relation coefficients.
- **Errors:** the cell shows `#NUM!` when `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.PSLQ -->
```text
=EXPMATH.PSLQ({0.693147180559945,1.09861228866811,1.79175946922806},10,1000,3) | 1, 1, 1, -1
```

- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### `EXPMATH.FIND_POLY`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:** `=EXPMATH.FIND_POLY(x, max_coeff, max_iter, coeffs)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (a cell or a value) | none | Finite real. | none |
| `max_coeff` | number (a cell or a value) or digit text | none | Positive integer. | none |
| `max_iter` | number (a cell or a value) | none | Iteration limit | integer. |
| `coeffs` | number (a cell or a value) | none | Coefficient capacity | integer 2 through 8. |

- **Result:** A column: the coefficients, lowest power first.
- **Errors:** the cell shows `#NUM!` when `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.FIND_POLY -->
```text
=EXPMATH.FIND_POLY(1.4142135623730951,10,100,3) | -2; 0; 1
```

- **Method:** It runs PSLQ on the powers of `x`.

### `EXPMATH.IDENTIFY_LINEAR`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:** `=EXPMATH.IDENTIFY_LINEAR(x, basis, max_coeff, max_iter, coeffs)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (a cell or a value) | none | Finite real. | none |
| `basis` | range of cells | none | Finite range of 1 through 7 constants. | none |
| `max_coeff` | number (a cell or a value) or digit text | none | Positive integer. | none |
| `max_iter` | number (a cell or a value) | none | Iteration limit | integer. |
| `coeffs` | number (a cell or a value) | none | Output capacity | integer equal to basis length + 1. |

- **Result:** A column: the factor of `x`, then the factor of each number in `basis`.
- **Errors:** the cell shows `#NUM!` when `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.IDENTIFY_LINEAR -->
```text
=EXPMATH.IDENTIFY_LINEAR(6.783185307179586,{1,3.141592653589793},10,100,3) | 2; -1; -4
```

- **Method:** It runs PSLQ on `x`, the number 1 and the known numbers.

### `EXPMATH.SQRT_CF`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:** `=EXPMATH.SQRT_CF(n, terms)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (a cell or a value) or digit text | none | Integer | including squares and zero. |
| `terms` | number (a cell or a value) | none | Output capacity | nonnegative integer. |

- **Result:** A row: `a0` (first term), `period` (length of the repeat), then the repeating terms.
- **Errors:** the cell shows `#NUM!` when it never fails. A short `terms` list only means that some terms are not written. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.SQRT_CF -->
```text
=EXPMATH.SQRT_CF(7,4) | 2, 4, 1, 1, 1, 4
```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `EXPMATH.PELL`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:** `=EXPMATH.PELL(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (a cell or a value) or digit text | none | Nonsquare integer. | none |

- **Result:** A row: `x`, `y`.
- **Errors:** the cell shows `#NUM!` when `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.PELL -->
```text
=EXPMATH.PELL(61) | 1766319049, 226153980
```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `EXPMATH.PELL_NEGATIVE`

- **In plain words:** Solves the negative Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to -1. Some values of n have no solution.
- **Call:** `=EXPMATH.PELL_NEGATIVE(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (a cell or a value) or digit text | none | Nonsquare integer. | none |

- **Result:** A row: `x`, `y`.
- **Errors:** the cell shows `#NUM!` when `n` is a perfect square (input error); or the equation has no solution for `n`, or the solution does not fit in a 64-bit whole number (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.PELL_NEGATIVE -->
```text
=EXPMATH.PELL_NEGATIVE(2) | 1, 1
```

- **Method:** It runs the continued fraction of the square root of `n` and uses the convergent before the last term of an odd period.

### `EXPMATH.QUADRATIC_CF`

- **In plain words:** Gives the continued fraction of (p + the square root of d) / q. The terms repeat after a start part. Use it for square-root numbers that are not whole numbers over 1.
- **Call:** `=EXPMATH.QUADRATIC_CF(p, q, d, terms)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (a cell or a value) or digit text | none | Integer | magnitude at most 2^20. |
| `q` | number (a cell or a value) or digit text | none | Nonzero integer | magnitude at most 2^20; divides d - p*p. |
| `d` | number (a cell or a value) or digit text | none | Nonsquare integer | at most 2^40. |
| `terms` | number (a cell or a value) | none | Output capacity | nonnegative integer. |

- **Result:** A row: `n` (length of the start part), `period`, then the terms.
- **Errors:** the cell shows `#NUM!` when `d` is a perfect square or above 2^40; `q` is zero or its size is above 2^20; `p` has a size above 2^20; or `q` does not divide d minus p times p. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.QUADRATIC_CF -->
```text
=EXPMATH.QUADRATIC_CF(0,1,2,2) | 1, 1, 1, 2
```

- **Method:** It uses exact 128-bit whole-number steps and stops when a step repeats.

### `EXPMATH.PELL_NTH`

- **In plain words:** Gives the k-th solution of the Pell equation x times x minus n times y times y equal to 1. Solution 1 is the smallest one.
- **Call:** `=EXPMATH.PELL_NTH(n, k)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (a cell or a value) or digit text | none | Nonsquare integer. | none |
| `k` | number (a cell or a value) | none | Positive integer index. | none |

- **Result:** A row: `x`, `y`.
- **Errors:** the cell shows `#NUM!` when `n` is a perfect square, or `k` is 0 (input errors); or a result does not fit in a 64-bit whole number (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.PELL_NTH -->
```text
=EXPMATH.PELL_NTH(2,2) | 17, 12
```

- **Method:** It raises the smallest solution to the power `k` with checked 128-bit whole numbers.

### `EXPMATH.PELL_GENERAL`

- **In plain words:** Lists the basic whole-number solutions of x times x minus n times y times y equal to c, for a small c. Use it when the right side is not 1.
- **Call:** `=EXPMATH.PELL_GENERAL(n, c, out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (a cell or a value) or digit text | none | Nonsquare integer | at least 2. |
| `c` | number (a cell or a value) or digit text | none | Integer | 0 < c*c < n. |
| `out` | number (a cell or a value) | none | Output pair capacity | nonnegative integer. |

- **Result:** A row: `count` (all basic solutions), then `x`, `y` for each pair written.
- **Errors:** the cell shows `#NUM!` when `n` is a perfect square or below 2, or `c` is 0 or has c times c not below `n` (input errors); or the smallest Pell solution does not fit in a 64-bit whole number (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.PELL_GENERAL -->
```text
=EXPMATH.PELL_GENERAL(13,-3,2) | 2, 7, 2, 137, 38
```

- **Method:** It checks the convergents of the square root of `n` over one or two periods.

### `EXPMATH.PELL_GENERAL_NEXT`

- **In plain words:** Gives the next solution of the same class as a solution of x times x minus n times y times y equal to c. Use it to walk to larger solutions.
- **Call:** `=EXPMATH.PELL_GENERAL_NEXT(n, x, y)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (a cell or a value) or digit text | none | Nonsquare integer | at least 2. |
| `x` | number (a cell or a value) or digit text | none | Solution coordinate. | none |
| `y` | number (a cell or a value) or digit text | none | Positive solution coordinate. | none |

- **Result:** A row: `x`, `y`.
- **Errors:** the cell shows `#NUM!` when `n` is a perfect square or below 2, or `y` is 0 (input errors); or a result does not fit in a 64-bit whole number (no result). Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.PELL_GENERAL_NEXT -->
```text
=EXPMATH.PELL_GENERAL_NEXT(2,1,1) | 7, 5
```

- **Method:** It multiplies x + y times the square root of n by the smallest Pell solution.

### `EXPMATH.FAREY_NEIGHBORS`

- **In plain words:** Gives the two fractions next to a fraction p/q when you list, in order, all fractions with a bottom number up to n. Use it to see which simple fractions surround a fraction.
- **Call:** `=EXPMATH.FAREY_NEIGHBORS(p, q, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (a cell or a value) or digit text | none | Integer | magnitude at most 2^31; coprime to q. |
| `q` | number (a cell or a value) | none | Denominator | integer 1 through 2^31. |
| `n` | number (a cell or a value) | none | Order | integer q through 2^31. |

- **Result:** A row: `p1`, `q1` (left fraction), `p2`, `q2` (right fraction).
- **Errors:** the cell shows `#NUM!` when `q` is outside 1 to 2^31; `p` is outside the allowed size or shares a factor with `q`; or `n` is below `q` or above 2^31. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.FAREY_NEIGHBORS -->
```text
=EXPMATH.FAREY_NEIGHBORS(2,5,10) | 3, 8, 3, 7
```

- **Method:** It uses the exact whole-number rules of the Farey sequence of order `n`.

### `EXPMATH.SIMPLEST_BETWEEN`

- **In plain words:** Finds the fraction with the smallest bottom number that lies strictly between two fractions. If a whole number is inside the range, it gives the whole number nearest to zero. Use it to find the simplest fraction in a range.
- **Call:** `=EXPMATH.SIMPLEST_BETWEEN(p1, q1, p2, q2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p1` | number (a cell or a value) or digit text | none | Reduced left numerator | magnitude at most 2^31. |
| `q1` | number (a cell or a value) | none | Left denominator | integer 1 through 2^31. |
| `p2` | number (a cell or a value) or digit text | none | Reduced right numerator | magnitude at most 2^31. |
| `q2` | number (a cell or a value) | none | Right denominator | integer 1 through 2^31. |

- **Result:** A row: `p`, `q`.
- **Errors:** the cell shows `#NUM!` when a denominator is outside 1 to 2^31; a numerator is outside the allowed size or a fraction is not reduced; or the left end is not below the right end. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.SIMPLEST_BETWEEN -->
```text
=EXPMATH.SIMPLEST_BETWEEN(1,3,1,2) | 2, 5
```

- **Method:** It uses the continued-fraction steps on the two ends of the range.

### `EXPMATH.BEST_RATIONAL`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:** `=EXPMATH.BEST_RATIONAL(x, max_den)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (a cell or a value) | none | Finite real | zero or 2^-30 <= magnitude < 2^30. |
| `max_den` | number (a cell or a value) | none | Denominator bound | integer 1 through 2^31. |

- **Result:** A row: `p`, `q` (numerator, denominator).
- **Errors:** the cell shows `#NUM!` when `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.BEST_RATIONAL -->
```text
=EXPMATH.BEST_RATIONAL(3.14159265,100) | 311, 99
```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### `EXPMATH.RATIONAL_WITHIN`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:** `=EXPMATH.RATIONAL_WITHIN(x, tol)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (a cell or a value) | none | Finite real | zero or 2^-30 <= magnitude < 2^30. |
| `tol` | number (a cell or a value) | none | Finite tolerance | 2^-30 through 2^30. |

- **Result:** A row: `p`, `q` (numerator, denominator).
- **Errors:** the cell shows `#NUM!` when `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30. Hover over the cell to read the field and the reason. Correct the input that the message names.
- **Example:**

<!-- example of EXPMATH.RATIONAL_WITHIN -->
```text
=EXPMATH.RATIONAL_WITHIN(3.14159265,0.002) | 22, 7
```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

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

Examples of a core error and the cell text that the add-in gives:

<!-- example of EXPMATH errors -->
```text
=EXPMATH.PELL(4) | #NUM!: n: must not be a perfect square
=EXPMATH.BEST_RATIONAL(0.5,0) | #NUM!: max_den: must be in 1..=2^31
=EXPMATH.SERIES_LOG({0,1},2) | #NUM!: f: constant outside the series domain
```

For `PADE_EVAL`: the cell shows `#NUM!` when the denominator is zero at `x`. For `SERIES_RECIPROCAL`: the first coefficient must not be 0. For `SERIES_LOG`: the first coefficient must be above 0.

## Number types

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

The add-in does no mathematics of its own. Adapters call the WebAssembly build of the Rust core. A test replays the stored results of the Rust core through the adapters, including the errors, and compares floating results bit for bit. The largest difference between the add-in and the core is 0: every `f64` result is equal bit for bit. Excel itself shows at most 15 significant digits. The core itself was tested against exact whole-number values and high-precision values. The XLL uses the same core through the C library.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

- **Unreleased:** this page now has a section for every function, with plain words, call, inputs, result, errors, example and method.
- **0.1.1 (2026-12-08):** the Rust core has 15 functions and the add-in calls 13 of them. It adds 14 more from the same library. The add-in and the XLL are not in a registry: build them from a checkout.
- **0.1.0 (2026-12-08):** first release of the Rust crate `ricemath-expmath`.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-expmath/issues). The XLL has its own [page](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel-xll.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The batch functions are in the Rust library only.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Technical notes

These notes are for people who maintain the add-in.

### Status

The Office.js add-in in `excel/` exposes 27 custom functions in the `EXPMATH` namespace. Nothing is published: no AppSource listing and no npm package. Use the local checkout. The XLL chain follows this Office.js chain; see the [XLL page](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel-xll.md).

### How it works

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

### Lint and tests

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
