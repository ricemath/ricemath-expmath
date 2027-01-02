# @ricemath/expmath, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

## Install

```sh
npm install @ricemath/expmath
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.
It runs on systems with Node and in browsers with WebAssembly, ES modules and BigInt.
TypeScript declarations are included. Use the same import in JavaScript and TypeScript:

```ts
import { load, ExpmathError } from '@ricemath/expmath';
```

## Quick start

Save this Node program as `example.mjs`, then run `node example.mjs`.

```js
import { load, ExpmathError } from '@ricemath/expmath';
const m = await load();
const r = m.f64.bestRational(0.5, 10);
console.log(`${r.p}/${r.q}`);
const p = m.f32.pell(2n);
console.log(`${p.x} ${p.y}`);
```

```text
1/2
3 2
```

This complete program shows an input error:

```js
import { load, ExpmathError } from '@ricemath/expmath';
const m = await load();
try {
  m.f64.pell(4n);
} catch (error) {
  if (!(error instanceof ExpmathError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
}
```

```text
257 invalid_input n must not be a perfect square
```

For a browser, use a bundler that resolves the package import.
Serve the module at `/assets/expmath.wasm`. This example loads its bytes:

```js
import { load } from '@ricemath/expmath';
const bytes = await (await fetch('/assets/expmath.wasm')).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.cfValue([3n, 7n]));
```

```text
3.142857142857143
```

With no argument, `load()` fetches `expmath.wasm` next to `expmath.js` in a browser.
Give it bytes if your bundler moves the file.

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

`load()` gives `version: string`, `exports: WebAssembly.Exports`,
`functionNames: readonly string[]`, and `f64` and `f32` function sets.
Each set has the same members and positional arguments.
The examples below use `const m = await load()` from the quick start.
Use `m.f32` for single precision in every section. Integer-only calls give the same results in both sets.

Not in this language: constant, constant_dd

[load](#load) | [call](#call) | [cfTerms](#cfterms) | [convergents](#convergents) | [cfValue](#cfvalue) | [lllReduce](#lllreduce) | [hermiteNormalForm](#hermitenormalform) | [smithNormalForm](#smithnormalform) | [integerKernel](#integerkernel) | [solveInteger](#solveinteger) | [pade](#pade) | [padeEval](#padeeval) | [seriesReciprocal](#seriesreciprocal) | [seriesExp](#seriesexp) | [seriesLog](#serieslog) | [pslq](#pslq) | [findPoly](#findpoly) | [identifyLinear](#identifylinear) | [sqrtCf](#sqrtcf) | [pell](#pell) | [quadraticCf](#quadraticcf) | [pellNegative](#pellnegative) | [pellNth](#pellnth) | [pellGeneral](#pellgeneral) | [pellGeneralNext](#pellgeneralnext) | [fareyNeighbors](#fareyneighbors) | [simplestBetween](#simplestbetween) | [bestRational](#bestrational) | [rationalWithin](#rationalwithin)

### load

**In plain words:** Loads the WebAssembly module and gives you its functions.

**Call:** `load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Expmath>`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `source` | `ArrayBuffer`, `ArrayBufferView`, or `WebAssembly.Module` | None | Module bytes or compiled module | Optional; omit to load the packaged file. |

**Result:** `Promise<Expmath>`. See the fields above. Each call makes a separate instance.

**Errors:**

- A failed packaged HTTP request throws `ExpmathError` with code `bad_call`.
File and network failures can give host errors. Invalid module bytes give WebAssembly errors.
Correct the path, bytes or server response.

**Example:**

```js
const loaded = await load();
console.log(loaded.version);
```

```text
0.1.2
```

**Method:** It compiles and instantiates a WebAssembly module without host imports.

### call

**In plain words:** Calls a function by its snake_case name instead of its JavaScript member name.

**Call:** `m.f64.call(name: string, args: readonly Argument[]): Result`

Use `m.f32.call` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `name` | `string` | None | Function name, such as best_rational | A member of m.functionNames. |
| `args` | `readonly Argument[]` | None | Positional inputs | Same types, order and limits as the named member. |

**Result:** The same typed result as the named member. Use `m.f32.call` for single precision.

**Errors:**

- Unknown names, wrong input count or wrong types throw `ExpmathError` with code `bad_call`.
Core errors are the errors of the selected function. Correct the name and inputs.

**Example:**

```js
console.log(m.f64.call('best_rational', [0.5, 10]));
```

```text
{ p: 1n, q: 2 }
```

**Method:** It looks up the name and calls the matching WebAssembly function.

### cfTerms

**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

**Call:** `m.f64.cfTerms(x: number, terms_len: number): CfTerms`

Use `m.f32.cfTerms` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | None | Value or solution coordinate | Finite; zero or 2^-62 <= abs(x) < 2^62. |
| `terms_len` | `number` | None | Terms len | At least 1. |

**Result:** `CfTerms`. n: number, count written; complete: boolean, true when the expansion ended; terms: readonly bigint[], requested capacity with the first n terms. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: x is nonfinite or terms is empty; provide a finite x and positive capacity.
- no_value: x is outside the exact range or a term overflows; use an x in range or another representation.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.cfTerms(3.14159, 4));
```

```text
{ n: 4, complete: false, terms: [ 3n, 7n, 15n, 1n ] }
```

**Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### convergents

**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

**Call:** `m.f64.convergents(terms: readonly bigint[]): Convergents`

Use `m.f32.convergents` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `terms` | `readonly bigint[]` | None | Continued-fraction terms | Nonempty; terms after the first are positive. |

**Result:** `Convergents`. p and q: readonly bigint[], numerator and denominator for each term. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: terms are empty or a later term is not positive, or output lengths differ; correct terms and lengths.
- no_value: a numerator or denominator overflows; shorten the expansion.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.convergents([3n, 7n, 15n, 1n]));
```

```text
{ p: [ 3n, 22n, 333n, 355n ], q: [ 1n, 7n, 106n, 113n ] }
```

**Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### cfValue

**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

**Call:** `m.f64.cfValue(terms: readonly bigint[]): number`

Use `m.f32.cfValue` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `terms` | `readonly bigint[]` | None | Continued-fraction terms | Nonempty; terms after the first are positive. |

**Result:** `number`. The continued-fraction value. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: terms are empty or a later term is not positive; correct the terms.
- no_value: the result is not finite; use smaller terms.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.cfValue([3n, 7n, 15n, 1n]));
```

```text
3.1415929203539825
```

**Method:** It works from the last term back to the first, with one division for each term.

### lllReduce

**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

**Call:** `m.f64.lllReduce(dim: number, basis: readonly bigint[]): LllReduction`

Use `m.f32.lllReduce` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dim` | `number` | None | Vector length | 1 through 8. |
| `basis` | `readonly bigint[]` | None | Basis entries, in row order for a matrix | 1 through 8 independent rows of dim entries; abs(entry) <= 2^20. |

**Result:** `LllReduction`. swaps: number, swap count; basis: readonly bigint[], reduced rows. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: invalid dimension, basis shape or entries above 2^20; correct them.
- no_value: dependent vectors or integer overflow; use independent, smaller vectors.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.lllReduce(2, [1n, 1n, 1n, 0n]));
```

```text
{ swaps: 1, basis: [ 0n, -1n, 1n, 0n ] }
```

**Method:** It runs LLL with checked integer updates and f64 Gram-Schmidt steps.

### hermiteNormalForm

**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

**Call:** `m.f64.hermiteNormalForm(cols: number, a: readonly bigint[]): HermiteForm`

Use `m.f32.hermiteNormalForm` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cols` | `number` | None | Column count | 1 through 8. |
| `a` | `readonly bigint[]` | None | Matrix entries, row after row | 1 through 8 rows; abs(entry) <= 2^20. |

**Result:** `HermiteForm`. rank: number, independent row count; a: readonly bigint[], standard row form. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: wrong shape or entry above 2^20; correct cols and a.
- no_value: integer overflow; use smaller entries.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.hermiteNormalForm(2, [2n, 4n, 0n, 6n]));
```

```text
{ rank: 2, a: [ 2n, 4n, 0n, 6n ] }
```

**Method:** It uses Euclid division on rows and makes each pivot positive.

### smithNormalForm

**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

**Call:** `m.f64.smithNormalForm(cols: number, diag_len: number, a: readonly bigint[]): SmithForm`

Use `m.f32.smithNormalForm` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cols` | `number` | None | Column count | 1 through 8. |
| `diag_len` | `number` | None | Diag len | At least min(rows, cols). |
| `a` | `readonly bigint[]` | None | Matrix entries, row after row | 1 through 8 rows; abs(entry) <= 2^20. |

**Result:** `SmithForm`. rank: number, nonzero factor count; diag: readonly bigint[], positive factors dividing the next, then zeros; a: readonly bigint[], overwritten work matrix. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: wrong shape, large entries or short diag; correct the matrix and provide min(rows, cols) output entries.
- no_value: integer overflow; use smaller entries.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.smithNormalForm(2, 2, [2n, 4n, 0n, 6n]));
```

```text
{ rank: 2, diag: [ 2n, 6n ], a: [ 2n, 0n, 0n, 6n ] }
```

**Method:** It uses checked Euclid row and column steps.

### integerKernel

**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

**Call:** `m.f64.integerKernel(cols: number, kernel_len: number, a: readonly bigint[]): IntegerKernel`

Use `m.f32.integerKernel` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cols` | `number` | None | Column count | Positive; rows + cols <= 8. |
| `kernel_len` | `number` | None | Kernel len | At least cols * cols. |
| `a` | `readonly bigint[]` | None | Matrix entries, row after row | Positive rows; rows + cols <= 8; abs(entry) <= 2^20. |

**Result:** `IntegerKernel`. rank: number, kernel dimension; kernel: readonly bigint[], first rank * cols entries form a row basis, remaining entries zero. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: wrong shape, large entries or short kernel; meet rows + cols <= 8 and provide cols squared entries.
- no_value: integer overflow; use smaller entries.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.integerKernel(2, 4, [2n, 3n]));
```

```text
{ rank: 1, kernel: [ 3n, -2n, 0n, 0n ] }
```

**Method:** It uses Hermite form of the transposed matrix with an identity matrix.

### solveInteger

**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

**Call:** `m.f64.solveInteger(cols: number, b_len: number, x_len: number, a: readonly bigint[], b: readonly bigint[]): readonly bigint[]`

Use `m.f32.solveInteger` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cols` | `number` | None | Column count | Positive; rows + cols <= 8. |
| `b_len` | `number` | None | B len | Must equal the row count. |
| `x_len` | `number` | None | X len | At least cols. |
| `a` | `readonly bigint[]` | None | Matrix entries, row after row | Positive rows; rows + cols <= 8; abs(entry) <= 2^20. |
| `b` | `readonly bigint[]` | None | Right side of the matrix equation | One entry per row; abs(entry) <= 2^20. |

**Result:** `readonly bigint[]`. One integer solution, one entry per column; extra entries are zero. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: wrong shape, large entries, wrong b length or short x; correct the listed limits.
- no_value: integer overflow or no integer solution; reduce entries or change the equation.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.solveInteger(2, 1, 2, [2n, 3n], [1n]));
```

```text
[ 2n, -1n ]
```

**Method:** It uses Hermite form and checked substitution.

### pade

**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

**Call:** `m.f64.pade(num_len: number, den_len: number, work_len: number, c: readonly number[]): Pade`

Use `m.f32.pade` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `num_len` | `number` | None | Num len | At least 1. |
| `den_len` | `number` | None | Den len | At least 1. |
| `work_len` | `number` | None | Work len | At least (den_len - 1) * den_len. |
| `c` | `readonly number[]` | None | Constant code or equation right side | At least num_len + den_len - 1 entries; used entries finite. |

**Result:** `Pade`. num and den: readonly number[], coefficients in increasing powers; den[0] is 1. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: empty num or den, short c or work, or a used c entry is not finite; correct coefficients and lengths.
- no_value: a singular system or nonfinite coefficients; change the degrees or input series.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.pade(2, 2, 2, [1, 1, 0.5]));
```

```text
{ num: [ 1, 0.5 ], den: [ 1, -0.5 ] }
```

**Method:** It solves a small set of linear equations by Gaussian elimination.

### padeEval

**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

**Call:** `m.f64.padeEval(x: number, num_len: number, num: readonly number[], den: readonly number[]): number`

Use `m.f32.padeEval` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | None | Value or solution coordinate | Finite. |
| `num_len` | `number` | None | Num len | Must equal num.length. |
| `num` | `readonly number[]` | None | Numerator coefficients, increasing powers | Nonempty and finite. |
| `den` | `readonly number[]` | None | Denominator coefficients, increasing powers | Nonempty and finite. |

**Result:** `number`. The numerator divided by the denominator at x. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: empty or nonfinite coefficients, or nonfinite x; correct them.
- no_value: denominator is zero or undefined, or the quotient is not finite; choose another x or coefficients.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.padeEval(0.5, 2, [1, 0.5], [1, -0.5]));
```

```text
1.6666666666666667
```

**Method:** It computes both polynomials with Horner's rule and divides.

### seriesReciprocal

**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

**Call:** `m.f64.seriesReciprocal(f: readonly number[]): readonly number[]`

Use `m.f32.seriesReciprocal` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `readonly number[]` | None | Series coefficients, increasing powers | 1 through 32 finite coefficients in increasing powers. First entry nonzero. |

**Result:** `readonly number[]`. Series coefficients in increasing powers, with the same length as f. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients.
- no_value: a computed coefficient is not finite; reduce the input magnitudes.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.seriesReciprocal([1, -1, 0]));
```

```text
[ 1, 1, 1 ]
```

**Method:** It uses the coefficient recurrence for a product equal to one.

### seriesExp

**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

**Call:** `m.f64.seriesExp(f: readonly number[]): readonly number[]`

Use `m.f32.seriesExp` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `readonly number[]` | None | Series coefficients, increasing powers | 1 through 32 finite coefficients in increasing powers. |

**Result:** `readonly number[]`. Series coefficients in increasing powers, with the same length as f. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients.
- no_value: a computed coefficient is not finite; reduce the input magnitudes.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.seriesExp([0, 1, 0]));
```

```text
[ 1, 1, 0.5 ]
```

**Method:** It uses the coefficient recurrence from the derivative of exp(f).

### seriesLog

**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

**Call:** `m.f64.seriesLog(f: readonly number[]): readonly number[]`

Use `m.f32.seriesLog` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | `readonly number[]` | None | Series coefficients, increasing powers | 1 through 32 finite coefficients in increasing powers. First entry positive. |

**Result:** `readonly number[]`. Series coefficients in increasing powers, with the same length as f. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients.
- no_value: a computed coefficient is not finite; reduce the input magnitudes.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.seriesLog([1, 1, 0]));
```

```text
[ 0, 1, -0.5 ]
```

**Method:** It uses the coefficient recurrence from f times the derivative of log(f).

### pslq

**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

**Call:** `m.f64.pslq(max_coeff: bigint, max_iter: number, x: readonly number[]): Pslq`

Use `m.f32.pslq` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `max_coeff` | `bigint` | None | Largest accepted relation factor | 1 through 2^63 - 1. |
| `max_iter` | `number` | None | Search step limit | 0 through 2^32 - 1; zero allows only the initial relation check. |
| `x` | `readonly number[]` | None | Value or solution coordinate | 2 through 8 finite entries. |

**Result:** `Pslq`. iterations: number, step count; rel: readonly bigint[], relation factors, first nonzero positive. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: wrong x or rel length, nonfinite x, or max_coeff below 1; correct them.
- no_value: no relation within the coefficient, norm or step bound, or numerical failure; change the bounds or inputs.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.pslq(100n, 100, [1, Math.sqrt(2), 2]));
```

```text
{ iterations: 2, rel: [ 2n, 0n, -1n ] }
```

**Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### findPoly

**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

**Call:** `m.f64.findPoly(x: number, max_coeff: bigint, max_iter: number, coeffs_len: number): readonly bigint[]`

Use `m.f32.findPoly` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | None | Value or solution coordinate | Finite. |
| `max_coeff` | `bigint` | None | Largest accepted relation factor | 1 through 2^63 - 1. |
| `max_iter` | `number` | None | Search step limit | 0 through 2^32 - 1. |
| `coeffs_len` | `number` | None | Coeffs len | 2 through 8; degree is length minus 1. |

**Result:** `readonly bigint[]`. Polynomial coefficients in increasing powers; last nonzero positive. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: nonfinite x, coefficient count outside 2 through 8 or max_coeff below 1; correct them.
- no_value: no relation within the search limits or nonfinite powers; change degree, bounds or x.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.findPoly(Math.sqrt(2), 100n, 100, 3));
```

```text
[ -2n, 0n, 1n ]
```

**Method:** It runs PSLQ on the powers of `x`.

### identifyLinear

**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

**Call:** `m.f64.identifyLinear(x: number, max_coeff: bigint, max_iter: number, basis: readonly number[]): readonly bigint[]`

Use `m.f32.identifyLinear` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | None | Value or solution coordinate | Finite. |
| `max_coeff` | `bigint` | None | Largest accepted relation factor | 1 through 2^63 - 1. |
| `max_iter` | `number` | None | Search step limit | 0 through 2^32 - 1. |
| `basis` | `readonly number[]` | None | Basis entries, in row order for a matrix | 1 through 7 finite entries. |

**Result:** `readonly bigint[]`. Relation factors for [x, ...basis]; first factor positive. Include 1 in basis to permit a constant term. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: nonfinite x or basis, basis length outside 1 through 7, wrong coefficient length or max_coeff below 1; correct them.
- no_value: no relation within bounds, or the relation omits x; use an independent basis or change the search bounds.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.identifyLinear(0.5 + 2 * Math.PI, 100n, 100, [1, Math.PI]));
```

```text
[ 2n, -1n, -4n ]
```

**Method:** It runs PSLQ on `x` followed by the caller's known numbers.

### sqrtCf

**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

**Call:** `m.f64.sqrtCf(n: bigint, terms_len: number): SqrtCf`

Use `m.f32.sqrtCf` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `bigint` | None | Integer parameter | 0 through 2^64 - 1. |
| `terms_len` | `number` | None | Terms len | May be zero; writes at most one period. |

**Result:** `SqrtCf`. a0: bigint, integer part; period: number, full period length; terms: readonly bigint[], at most one period without a0, padded with zeros. All values have no unit.

**Errors:**

- Throws `ExpmathError`. No numerical error for any unsigned 64-bit integer or short buffer.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.sqrtCf(7n, 4));
```

```text
{ a0: 2n, period: 4, terms: [ 1n, 1n, 1n, 4n ] }
```

**Method:** It uses the exact integer steps of the continued fraction of a square root.

### pell

**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

**Call:** `m.f64.pell(n: bigint): PellPair`

Use `m.f32.pell` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `bigint` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |

**Result:** `PellPair`. x and y: bigint, solution coordinates. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: n is a perfect square; choose nonsquare n.
- no_value: a solution coordinate overflows; choose another n or an external larger integer method.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.pell(2n));
```

```text
{ x: 3n, y: 2n }
```

**Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### quadraticCf

**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

**Call:** `m.f64.quadraticCf(p: bigint, q: bigint, d: bigint, terms_len: number): QuadraticCf`

Use `m.f32.quadraticCf` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `bigint` | None | Numerator or quadratic offset | abs(p) <= 2^20. |
| `q` | `bigint` | None | Denominator or quadratic divisor | Nonzero; abs(q) <= 2^20; divides d - p*p. |
| `d` | `bigint` | None | Value under the square root | Nonsquare; at most 2^40. |
| `terms_len` | `number` | None | Terms len | May be zero; writes one prefix and period at most. |

**Result:** `QuadraticCf`. n: number, prefix length; period: number, repeating length; terms: readonly bigint[], prefix then period, including the integer part, truncated to capacity and padded with zeros. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: square or large d, invalid p or q, or q does not divide d - p*p; correct those values.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.quadraticCf(0n, 1n, 2n, 2));
```

```text
{ n: 1, period: 1, terms: [ 1n, 2n ] }
```

**Method:** It uses exact complete quotients and cycle detection.

### pellNegative

**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

**Call:** `m.f64.pellNegative(n: bigint): PellPair`

Use `m.f32.pellNegative` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `bigint` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |

**Result:** `PellPair`. x and y: bigint, solution coordinates. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: n is square; choose nonsquare n.
- no_value: the period is even or a coordinate overflows; choose another n or a wider external method.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.pellNegative(2n));
```

```text
{ x: 1n, y: 1n }
```

**Method:** It uses the odd square-root period and its convergents.

### pellNth

**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

**Call:** `m.f64.pellNth(n: bigint, k: number): PellPair`

Use `m.f32.pellNth` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `bigint` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |
| `k` | `number` | None | Positive solution number | 1 through 2^32 - 1. |

**Result:** `PellPair`. x and y: bigint, solution coordinates. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: square n or k is zero; choose nonsquare n and positive k.
- no_value: a coordinate overflows; reduce k or choose another n.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.pellNth(2n, 3));
```

```text
{ x: 99n, y: 70n }
```

**Method:** It raises the fundamental Pell unit to power k by repeated squaring.

### pellGeneral

**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

**Call:** `m.f64.pellGeneral(n: bigint, c: bigint, out_len: number): PellGeneral`

Use `m.f32.pellGeneral` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `bigint` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |
| `c` | `bigint` | None | Constant code or equation right side | 0 < c*c < n. |
| `out_len` | `number` | None | Out len | Pair count; may be zero or short. |

**Result:** `PellGeneral`. count: number, full number of primitive pairs; out: readonly PellPair[], up to out_len pairs, each with x and y: bigint; unused pairs are zero. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: square n or c fails 0 < c*c < n; correct n or c.
- no_value: the fundamental solution or an intermediate value overflows; choose smaller inputs.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.pellGeneral(13n, -3n, 2));
```

```text
{ count: 2, out: [ { x: 7n, y: 2n }, { x: 137n, y: 38n } ] }
```

**Method:** It checks convergents below the fundamental positive Pell solution.

### pellGeneralNext

**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

**Call:** `m.f64.pellGeneralNext(n: bigint, x: bigint, y: bigint): PellPair`

Use `m.f32.pellGeneralNext` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `bigint` | None | Integer parameter | Nonsquare; 2 through 2^64 - 1. |
| `x` | `bigint` | None | Value or solution coordinate | 0 through 2^64 - 1; residual and primitivity are not checked. |
| `y` | `bigint` | None | Solution coordinate | 1 through 2^64 - 1. |

**Result:** `PellPair`. x and y: bigint, solution coordinates. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: square n or y is zero; use nonsquare n and positive y.
- no_value: the fundamental solution or successor overflows; choose smaller inputs.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.pellGeneralNext(2n, 1n, 1n));
```

```text
{ x: 7n, y: 5n }
```

**Method:** It multiplies the pair by the fundamental positive Pell unit.

### fareyNeighbors

**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

**Call:** `m.f64.fareyNeighbors(p: bigint, q: number, n: number): FareyNeighbors`

Use `m.f32.fareyNeighbors` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `bigint` | None | Numerator or quadratic offset | abs(p) <= 2^31; coprime to q. |
| `q` | `number` | None | Denominator or quadratic divisor | 1 through 2^31. |
| `n` | `number` | None | Integer parameter | q through 2^31. |

**Result:** `FareyNeighbors`. p1: bigint and q1: number, left numerator and denominator; p2: bigint and q2: number, right numerator and denominator. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: bounds fail or p and q are not coprime; reduce the fraction and correct the bounds.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.fareyNeighbors(1n, 2, 5));
```

```text
{ p1: 2n, q1: 5, p2: 3n, q2: 5 }
```

**Method:** It uses a modular inverse and determinant-one neighboring fractions.

### simplestBetween

**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

**Call:** `m.f64.simplestBetween(p1: bigint, q1: number, p2: bigint, q2: number): Fraction`

Use `m.f32.simplestBetween` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p1` | `bigint` | None | Left numerator | abs(p1) <= 2^31; coprime to q1. |
| `q1` | `number` | None | Left denominator | 1 through 2^31. |
| `p2` | `bigint` | None | Right numerator | abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. |
| `q2` | `number` | None | Right denominator | 1 through 2^31. |

**Result:** `Fraction`. p: bigint, numerator; q: number, positive denominator. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: bounds fail, fractions are not reduced or endpoints are not ordered; reduce and order them.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.simplestBetween(1n, 3, 1n, 2));
```

```text
{ p: 2n, q: 5 }
```

**Method:** It uses exact continued-fraction interval steps.

### bestRational

**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

**Call:** `m.f64.bestRational(x: number, max_den: number): Fraction`

Use `m.f32.bestRational` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | None | Value or solution coordinate | Finite; zero or 2^-30 <= abs(x) < 2^30. |
| `max_den` | `number` | None | Largest accepted denominator | 1 through 2^31. |

**Result:** `Fraction`. p: bigint, numerator; q: number, positive denominator. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: nonfinite x or max_den outside 1 through 2^31; correct them.
- no_value: nonzero x is outside the exact range; rescale x.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.bestRational(3.14159, 1000));
```

```text
{ p: 355n, q: 113 }
```

**Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### rationalWithin

**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

**Call:** `m.f64.rationalWithin(x: number, tol: number): Fraction`

Use `m.f32.rationalWithin` for single precision. Float inputs round to 32 bits; float results return as numbers. Integer values stay exact.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | None | Value or solution coordinate | Finite; zero or 2^-30 <= abs(x) < 2^30. |
| `tol` | `number` | None | Accepted absolute error | Finite; 2^-30 through 2^30. |

**Result:** `Fraction`. p: bigint, numerator; q: number, positive denominator. All values have no unit.

**Errors:**

- Throws `ExpmathError`.
- invalid_input: nonfinite x or tol, or tol outside its range; correct them.
- no_value: nonzero x is outside the exact range; rescale x.
- Wrong wrapper types or 64-bit integer ranges give `bad_call`; correct the type or range.

**Example:**

```js
console.log(m.f64.rationalWithin(3.14159, 0.001));
```

```text
{ p: 201n, q: 64 }
```

**Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

## Errors

A core error throws `ExpmathError`. It extends `Error` and has these fields:

| Field | Type | Meaning |
| --- | --- | --- |
| `status` | `number` | Full numeric code, including input position when present. |
| `code` | `string` | invalid_input, no_value, or bad_call. |
| `input` | `string` | Input name, or empty when none applies. |
| `reason` | `string` | What went wrong. |

`invalid_input` means an input fails a rule. `no_value` means no result fits the method or range.
`bad_call`, status 100, means an unknown name, wrong input count, type or wrapper range.
`STATUS` holds the numeric status kinds. A Rust panic traps as `WebAssembly.RuntimeError`.
A trap is not an `ExpmathError`.

## Number types

A float argument is a JavaScript `number`. An i64 or u64 argument is a `bigint`.
Signed i64 values range from -2^63 through 2^63 - 1. Unsigned u64 values range from 0 through 2^64 - 1.
A count or length is a whole `number`. A u32 ranges from 0 through 2^32 - 1.
All inputs and results have no physical unit.
The `f64` functions use 64-bit floats, with about 15 decimal digits.
The `f32` functions round each float input to 32 bits, with about 7 decimal digits.
They widen float results to JavaScript numbers. Integer inputs stay exact.
Results are frozen copies. Arrays keep the requested capacity, including unused entries.
One instance must not run two calls at the same time. Call `load` in each worker.
A list or length is limited to 16,777,216 values. Core limits also apply.

Each function that takes real numbers has extra forms in `forms`, next to `f64` and `f32`.
The form `nameF32` takes numbers, rounds each real input with `Math.fround`, and gives a single-precision result.
A finite input above the range of `f32` is an error.
The form `nameRatio` takes each real input as a `bigint` or as `{ num, den }` with `bigint` parts, also mixed.
An exact result is `{ num, den }`. Each other result is a `number`.
A part outside the range of a 64-bit integer is an error. A zero denominator is an error.
A part above 2^53 is an error too, because the input would not be exact as a number.

```js
const { forms } = m;
console.log(forms.cfTermsF32(Math.PI, 4).terms);
console.log(forms.bestRationalRatio({ num: 11n, den: 4n }, 100));
try { forms.bestRationalRatio(2n ** 53n + 1n, 100); } catch (error) { console.log(String(error)); }
```

```text
[ 3n, 7n, 15n, 1n ]
{ num: 11n, den: 4n }
ExpmathError: bad_call x: integer is not exact as a number
```

The forms follow `docs/number-forms.tsv`; a form marked `-` there does not exist.
The list forms `padeEval`, `pslq` and `identifyLinear` have no `Ratio` form: their real inputs are lists, and a list of fractions would need a new buffer in this package.
The functions with no real number (`lllReduce`, `hermiteNormalForm`, `smithNormalForm`, `integerKernel`, `solveInteger`, `sqrtCf`, `pell`, `quadraticCf`, `pellNegative`, `pellNth`, `pellGeneral`, `pellGeneralNext`, `fareyNeighbors`, `simplestBetween`, `convergents`) have no such form.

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

### 0.1.1 (2026-12-11)

The first npm release of `@ricemath/expmath` uses WebAssembly and includes f64 and f32 calls.
It includes TypeScript declarations and checked examples.

See the [full release notes](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

The batch functions are in the Rust library only.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Technical notes

Every numerical result comes from the packaged `expmath.wasm` file.
The JavaScript code checks inputs and reads results.
The module has no host imports. The wrapper instantiates it with an empty import object.
See the [binding design and build instructions](https://github.com/ricemath/ricemath-expmath/blob/main/docs/wasm.md).
The package includes LICENSE-MIT, LICENSE-APACHE and NOTICE.
The page examples run through the packaged wrapper in `wasm/tests/readme.mjs`.
The browser example replays the served bytes through the same wrapper under Node.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
