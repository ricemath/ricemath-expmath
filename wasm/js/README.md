# @ricemath/expmath, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

This package runs the library in JavaScript and TypeScript. It has type declarations. It runs in Node and in the browser.

## Install

```sh
npm install @ricemath/expmath
```

- Version 0.1.1 is on npm since 2026-12-11.
- Use Node 22 or later, or a browser that has WebAssembly. The package is an ES module only. It has no dependencies.
- It runs on every platform that runs Node 22 or a browser.
- Import line: `import { load, ExpmathError } from '@ricemath/expmath';`

In a browser, call `load()` with no argument. It fetches `expmath.wasm` from the URL next to `expmath.js`.
A bundler can move the file. Then give `load` the bytes (an `ArrayBuffer` or a typed array) or a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/expmath';

const bytes = await (await fetch('/assets/expmath.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Quick start

A program that gets a result (Node):

```js
import { load } from '@ricemath/expmath';

const m = await load();
const r = m.f64.bestRational(Math.PI, 200);
console.log(`${r.p}/${r.q}`); // -> 355/113
const p = m.f64.pell(61n);
console.log(`${p.x} ${p.y}`); // -> 1766319049 226153980
```

A program that shows an error:

```js
import { load, ExpmathError } from '@ricemath/expmath';

const m = await load();
try {
  m.f64.pell(4n);
} catch (error) {
  if (error instanceof ExpmathError) {
    console.log(error.status, error.code); // -> 257 invalid_input
    console.log(error.input, error.reason); // -> n: must not be a perfect square
  }
}
```

`load()` gives an object `m` with `version`, `exports`, `functionNames`, and two sets of functions: `m.f64` and `m.f32`. Each set has the same members. A member takes positional arguments. `m.f64.call(name, args)` calls a function by its snake_case name.

## Functions

Each function below is a member of `m.f64` and of `m.f32`. The library also has the functions `constant` and `constant_dd`. This package does not have them.

Not in this language: constant, constant_dd

| Function | Use |
| --- | --- |
| [`cfTerms`](#cfterms) | Writes a number as a continued fraction, a list of whole numbers. |
| [`convergents`](#convergents) | Turns a list of continued-fraction terms into the simple fractions that they give. |
| [`cfValue`](#cfvalue) | Gives the number that a list of continued-fraction terms stands for. |
| [`bestRational`](#bestrational) | Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. |
| [`rationalWithin`](#rationalwithin) | Finds the fraction with the smallest bottom number that is still close enough to a number. |
| [`sqrtCf`](#sqrtcf) | Gives the continued fraction of the square root of a whole number. |
| [`pell`](#pell) | Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. |
| [`pade`](#pade) | Turns the first terms of a power series into a fraction of two short polynomials. |
| [`padeEval`](#padeeval) | Gives the value of a fraction of two polynomials at one point. |
| [`pslq`](#pslq) | Looks for whole numbers that combine a list of numbers into zero. |
| [`lllReduce`](#lllreduce) | Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. |
| [`findPoly`](#findpoly) | Looks for a polynomial with whole-number factors that has your number as a root. |
| [`identifyLinear`](#identifylinear) | Looks for a simple rule that ties your number to known numbers, such as pi. |
| [`hermiteNormalForm`](#hermitenormalform) | Brings a grid of whole numbers to a staircase form that has the same rows in its span, and tells you the rank. |
| [`smithNormalForm`](#smithnormalform) | Reduces a grid of whole numbers to its diagonal form and gives the invariant factors. |
| [`integerKernel`](#integerkernel) | Finds whole-number vectors that the matrix turns into zero. |
| [`solveInteger`](#solveinteger) | Finds whole numbers x that solve the linear system A x = b. |
| [`seriesReciprocal`](#seriesreciprocal) | Gives the first terms of 1 divided by a power series. |
| [`seriesExp`](#seriesexp) | Gives the first terms of e to the power of a power series. |
| [`seriesLog`](#serieslog) | Gives the first terms of the natural logarithm of a power series. |
| [`quadraticCf`](#quadraticcf) | Gives the continued fraction of (p + the square root of d) divided by q. |
| [`pellNegative`](#pellnegative) | Solves x times x minus n times y times y equal to minus 1 with the smallest whole numbers. |
| [`pellNth`](#pellnth) | Gives the k-th positive solution of the Pell equation. |
| [`pellGeneral`](#pellgeneral) | Finds whole-number solutions of x times x minus n times y times y equal to c. |
| [`pellGeneralNext`](#pellgeneralnext) | Gives the next solution of the equation in the same class as a solution that you have. |
| [`fareyNeighbors`](#fareyneighbors) | Gives the two fractions next to p/q in the Farey list of order n. |
| [`simplestBetween`](#simplestbetween) | Gives the fraction with the smallest bottom number that lies strictly between two fractions. |

Each example below uses the object `m` of the Quick start and the import line of the Install section. It prints the text that follows it.

### `cfTerms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:** `m.f64.cfTerms(x, terms_len)` returns `CfTerms`. Single precision: `m.f32.cfTerms` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | none | the number to expand (`f32` or `f64`, no unit). | It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. |
  | `terms_len` | `number` | count | The number of entries that the function writes to `terms`. | whole number, 0 or more |

- **Result:** `CfTerms`, a frozen object with these fields: `n` (`number`); `complete` (`boolean`); `terms` (`readonly bigint[]`). In words: the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.cfTerms(0.75, 4);
  console.log(r.n, r.complete, r.terms.join(' '));
  ```

  ```text
  3 true 0 1 3 0
  ```

- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

### `convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:** `m.f64.convergents(terms)` returns `Convergents`. `m.f32.convergents` is the same: it has only whole-number arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `bigint[]` | none | the continued-fraction terms (whole numbers). | It must hold at least 1 term. After the first term, each term must be 1 or more. |

- **Result:** `Convergents`, a frozen object with these fields: `p` (`readonly bigint[]`); `q` (`readonly bigint[]`). In words: nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.convergents([3n, 7n, 15n]);
  console.log(r.p.join(' '), r.q.join(' '));
  ```

  ```text
  3 22 333 1 7 106
  ```

- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

### `cfValue`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:** `m.f64.cfValue(terms)` returns `number`. `m.f32.cfValue` is the same: it has only whole-number arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `bigint[]` | none | the continued-fraction terms (whole numbers). | It must hold at least 1 term. After the first term, each term must be 1 or more. |

- **Result:** `number`. In words: the value as `f32` or `f64`, as you choose.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `terms` is empty or has a term below 1 after the first; or the value is not finite. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  console.log(m.f64.cfValue([3n, 7n, 15n, 1n]));
  ```

  ```text
  3.1415929203539825
  ```

- **Method:** It works from the last term back to the first, with one division for each term.

### `bestRational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:** `m.f64.bestRational(x, max_den)` returns `Fraction`. Single precision: `m.f32.bestRational` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | none | the number to approximate (`f32` or `f64`, no unit). | It must be finite. |
  | `max_den` | `number` | count | the largest denominator allowed (whole number). | It must be from 1 up to 2^31. |

- **Result:** `Fraction`, a frozen object with these fields: `p` (`bigint`); `q` (`number`). In words: the numerator and the denominator, as a pair of whole numbers.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.bestRational(Math.PI, 200);
  console.log(`${r.p}/${r.q}`);
  ```

  ```text
  355/113
  ```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### `rationalWithin`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:** `m.f64.rationalWithin(x, tol)` returns `Fraction`. Single precision: `m.f32.rationalWithin` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | none | the number to approximate (`f32` or `f64`, no unit). | It must be finite. |
  | `tol` | `number` | none | the largest error that you accept, same type as `x`. | It must be finite and from 2^-30 to 2^30. |

- **Result:** `Fraction`, a frozen object with these fields: `p` (`bigint`); `q` (`number`). In words: the numerator and the denominator, as a pair of whole numbers.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.rationalWithin(Math.PI, 0.001);
  console.log(`${r.p}/${r.q}`);
  ```

  ```text
  201/64
  ```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

### `sqrtCf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:** `m.f64.sqrtCf(n, terms_len)` returns `SqrtCf`. Single precision: `m.f32.sqrtCf` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `bigint` | count | the whole number (0 to 2^64 minus 1). | none |
  | `terms_len` | `number` | count | The number of entries that the function writes to `terms`. | whole number, 0 or more |

- **Result:** `SqrtCf`, a frozen object with these fields: `a0` (`bigint`); `period` (`number`); `terms` (`readonly bigint[]`). In words: the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.
- **Errors:** No core error. A wrong argument type gives `ExpmathError` with status 100 and code `bad_call`. Correct the argument type.
- **Example:**

  ```js
  const r = m.f64.sqrtCf(7n, 4);
  console.log(r.a0, r.period, r.terms.join(' '));
  ```

  ```text
  2n 4 1 1 1 4
  ```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:** `m.f64.pell(n)` returns `PellPair`. `m.f32.pell` is the same: it has only whole-number arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `bigint` | count | the whole number in the equation (0 to 2^64 minus 1). | It must not be a perfect square. |

- **Result:** `PellPair`, a frozen object with these fields: `x` (`bigint`); `y` (`bigint`). In words: the pair (x, y), the smallest solution with y above 0.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.pell(61n);
  console.log(r.x, r.y);
  ```

  ```text
  1766319049n 226153980n
  ```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:** `m.f64.pade(num_len, den_len, work_len, c)` returns `Pade`. Single precision: `m.f32.pade` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `num_len` | `number` | count | The number of entries that the function writes to `num`. | whole number, 0 or more |
  | `den_len` | `number` | count | The number of entries that the function writes to `den`. | whole number, 0 or more |
  | `work_len` | `number` | count | The number of entries that the function writes to `work`. | whole number, 0 or more |
  | `c` | `number[]` | none | the series factors, from the lowest power up (`f32` or `f64`, no unit). | It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. |

- **Result:** `Pade`, a frozen object with these fields: `num` (`readonly number[]`); `den` (`readonly number[]`). In words: nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.pade(2, 2, 2, [1, 1, 0.5]);
  console.log(r.num.join(' '), '|', r.den.join(' '));
  ```

  ```text
  1 0.5 | 1 -0.5
  ```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `padeEval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:** `m.f64.padeEval(x, num_len, num, den)` returns `number`. Single precision: `m.f32.padeEval` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | none | the point (same type, no unit). | It must be finite. |
  | `num_len` | `number` | count | The number of entries that the function writes to `num`. | whole number, 0 or more |
  | `num` | `number[]` | none | the top polynomial factors, from the lowest power up. | It must be finite and not empty. |
  | `den` | `number[]` | none | the bottom polynomial factors, from the lowest power up. | It must be finite and not empty. |

- **Result:** `number`. In words: the value of the top divided by the bottom at `x`.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  console.log(m.f64.padeEval(0.5, 2, [1, 0.5], [1, -0.5]));
  ```

  ```text
  1.6666666666666667
  ```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:** `m.f64.pslq(max_coeff, max_iter, x)` returns `Pslq`. Single precision: `m.f32.pslq` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `max_coeff` | `bigint` | none | the largest whole-number factor that you accept. | It must be 1 or more. |
  | `max_iter` | `number` | count | the most steps that the search may take (whole number). | none |
  | `x` | `number[]` | none | the numbers (`f32` or `f64`, no unit). | There must be 2 to 8, all finite. |

- **Result:** `Pslq`, a frozen object with these fields: `iterations` (`number`); `rel` (`readonly bigint[]`). In words: the count of steps that the search took. `rel` holds the whole-number factors.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.pslq(1000n, 1000, [Math.log(2), Math.log(3), Math.log(6)]);
  console.log(r.rel.join(' '));
  ```

  ```text
  1 1 -1
  ```

- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### `lllReduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:** `m.f64.lllReduce(dim, basis)` returns `LllReduction`. Single precision: `m.f32.lllReduce` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dim` | `number` | count | the length of each vector. | It must be from 1 to 8. |
  | `basis` | `bigint[]` | none | the vectors, one after the other, as whole numbers. | Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. |

- **Result:** `LllReduction`, a frozen object with these fields: `swaps` (`number`); `basis` (`readonly bigint[]`). In words: the count of swaps made. `basis` holds the reduced vectors.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.lllReduce(2, [201n, 37n, 1648n, 297n]);
  console.log(r.basis.join(' '));
  ```

  ```text
  1 32 40 1
  ```

- **Method:** It runs the LLL method with exact whole numbers.

### `findPoly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:** `m.f64.findPoly(x, max_coeff, max_iter, coeffs_len)` returns `bigint[]`. Single precision: `m.f32.findPoly` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | none | the number (`f32` or `f64`, no unit). | It must be finite. |
  | `max_coeff` | `bigint` | none | the largest factor that you accept. | It must be 1 or more. |
  | `max_iter` | `number` | count | the most steps that the search may take (whole number). | none |
  | `coeffs_len` | `number` | count | The number of entries that the function writes to `coeffs`. | whole number, 0 or more |

- **Result:** `bigint[]`. In words: nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  console.log(m.f64.findPoly(Math.SQRT2, 100n, 1000, 3).join(' '));
  ```

  ```text
  -2 0 1
  ```

- **Method:** It runs PSLQ on the powers of `x`.

### `identifyLinear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:** `m.f64.identifyLinear(x, max_coeff, max_iter, basis)` returns `bigint[]`. Single precision: `m.f32.identifyLinear` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | none | the number (`f32` or `f64`, no unit). | It must be finite. |
  | `max_coeff` | `bigint` | none | the largest factor that you accept. | It must be 1 or more. |
  | `max_iter` | `number` | count | the most steps that the search may take (whole number). | none |
  | `basis` | `number[]` | none | the known numbers. | There must be 1 to 7, all finite. |

- **Result:** `bigint[]`. In words: nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  console.log(m.f64.identifyLinear(0.5 + 2 * Math.PI, 100n, 1000, [1, Math.PI]).join(' '));
  ```

  ```text
  2 -1 -4
  ```

- **Method:** It runs PSLQ on `x`, the number 1 and the known numbers.

### `hermiteNormalForm`

- **In plain words:** Brings a grid of whole numbers to a staircase form that has the same rows in its span, and tells you the rank. Use it when you want a standard form of an integer matrix.
- **Call:** `m.f64.hermiteNormalForm(cols, a)` returns `HermiteForm`. Single precision: `m.f32.hermiteNormalForm` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cols` | `number` | count | the number of columns (count). | none |
  | `a` | `bigint[]` | none | the matrix, row by row (whole numbers). | none |

- **Result:** `HermiteForm`, a frozen object with these fields: `rank` (`number`); `a` (`readonly bigint[]`). In words: the rank. The matrix `a` holds the staircase form.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.hermiteNormalForm(2, [2n, 4n, 6n, 8n]);
  console.log(r.rank, r.a.join(' '));
  ```

  ```text
  2 2 0 0 4
  ```

- **Method:** It uses exact whole-number row operations.

### `smithNormalForm`

- **In plain words:** Reduces a grid of whole numbers to its diagonal form and gives the invariant factors. Use it to see the structure of an integer matrix.
- **Call:** `m.f64.smithNormalForm(cols, diag_len, a)` returns `SmithForm`. Single precision: `m.f32.smithNormalForm` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cols` | `number` | count | the number of columns (count). | none |
  | `diag_len` | `number` | count | the number of diagonal entries to write (count). | none |
  | `a` | `bigint[]` | none | the matrix, row by row (whole numbers). | none |

- **Result:** `SmithForm`, a frozen object with these fields: `rank` (`number`); `diag` (`readonly bigint[]`); `a` (`readonly bigint[]`). In words: the rank and the invariant factors.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.smithNormalForm(2, 2, [2n, 4n, 6n, 8n]);
  console.log(r.rank, r.diag.join(' '));
  ```

  ```text
  2 2 4
  ```

- **Method:** It uses exact whole-number row and column operations.

### `integerKernel`

- **In plain words:** Finds whole-number vectors that the matrix turns into zero. Use it to find whole-number solutions of a system that has zero on the right side.
- **Call:** `m.f64.integerKernel(cols, kernel_len, a)` returns `IntegerKernel`. Single precision: `m.f32.integerKernel` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cols` | `number` | count | the number of columns (count). | none |
  | `kernel_len` | `number` | count | the size of the list for the kernel (count). | It must be at least cols times cols. |
  | `a` | `bigint[]` | none | the matrix, row by row (whole numbers). | none |

- **Result:** `IntegerKernel`, a frozen object with these fields: `rank` (`number`); `kernel` (`readonly bigint[]`). In words: the dimension of the kernel, and the rows of its basis.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.integerKernel(3, 9, [1n, 1n, 1n]);
  console.log(r.rank, r.kernel.join(' '));
  ```

  ```text
  2 1 0 -1 0 1 -1 0 0 0
  ```

- **Method:** It uses exact whole-number elimination.

### `solveInteger`

- **In plain words:** Finds whole numbers x that solve the linear system A x = b. Use it when only whole-number answers count.
- **Call:** `m.f64.solveInteger(cols, b_len, x_len, a, b)` returns `bigint[]`. Single precision: `m.f32.solveInteger` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cols` | `number` | count | the number of columns (count). | none |
  | `b_len` | `number` | count | The number of entries that the function writes to `b`. | whole number, 0 or more |
  | `x_len` | `number` | count | the length of the answer (count). | none |
  | `a` | `bigint[]` | none | the matrix, row by row (whole numbers). | none |
  | `b` | `bigint[]` | none | the right side (whole numbers). | none |

- **Result:** `bigint[]`. In words: the whole-number solution.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  console.log(m.f64.solveInteger(2, 2, 2, [1n, 0n, 0n, 1n], [3n, 4n]).join(' '));
  ```

  ```text
  3 4
  ```

- **Method:** It uses exact whole-number elimination.

### `seriesReciprocal`

- **In plain words:** Gives the first terms of 1 divided by a power series. Use it to invert a series that you know by its factors.
- **Call:** `m.f64.seriesReciprocal(f)` returns `number[]`. Single precision: `m.f32.seriesReciprocal` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `number[]` | none | the series factors, from the lowest power up (finite). | `f[0]` must not be 0. The output length must be from 1 to 32, and `f` needs at least that many entries. |

- **Result:** `number[]`. In words: the first factors of 1/f, from the lowest power up.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: the output length is outside 1 to 32, `f` is too short or not finite, `f[0]` is 0, or a result is not finite. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  console.log(m.f64.seriesReciprocal([1, -1, 0, 0]).join(' '));
  ```

  ```text
  1 1 1 1
  ```

- **Method:** It uses the recurrence for the inverse of a power series.

### `seriesExp`

- **In plain words:** Gives the first terms of e to the power of a power series. Use it when you need the series of an exponential.
- **Call:** `m.f64.seriesExp(f)` returns `number[]`. Single precision: `m.f32.seriesExp` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `number[]` | none | the series factors, from the lowest power up (finite). | The output length must be from 1 to 32, and `f` needs at least that many entries. |

- **Result:** `number[]`. In words: the first factors of exp(f), from the lowest power up.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: the output length is outside 1 to 32, `f` is too short or not finite, or a result is not finite. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  console.log(m.f64.seriesExp([0, 1, 0, 0]).join(' '));
  ```

  ```text
  1 1 0.5 0.16666666666666666
  ```

- **Method:** It uses the recurrence for the exponential of a power series.

### `seriesLog`

- **In plain words:** Gives the first terms of the natural logarithm of a power series. Use it when you need the series of a logarithm.
- **Call:** `m.f64.seriesLog(f)` returns `number[]`. Single precision: `m.f32.seriesLog` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `number[]` | none | the series factors, from the lowest power up (finite). | `f[0]` must be above 0. The output length must be from 1 to 32, and `f` needs at least that many entries. |

- **Result:** `number[]`. In words: the first factors of log(f), from the lowest power up.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: the output length is outside 1 to 32, `f` is too short or not finite, `f[0]` is not above 0, or a result is not finite. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  console.log(m.f64.seriesLog([1, 1, 0, 0]).join(' '));
  ```

  ```text
  0 1 -0.5 0.3333333333333333
  ```

- **Method:** It uses the recurrence for the logarithm of a power series.

### `quadraticCf`

- **In plain words:** Gives the continued fraction of (p + the square root of d) divided by q. Use it to see the pattern of a quadratic irrational number.
- **Call:** `m.f64.quadraticCf(p, q, d, terms_len)` returns `QuadraticCf`. Single precision: `m.f32.quadraticCf` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `bigint` | none | whole numbers of the formula. | none |
  | `q` | `bigint` | count | whole numbers of the formula. | none |
  | `d` | `bigint` | none | the whole number under the root. | none |
  | `terms_len` | `number` | count | how many terms to write (count). | none |

- **Result:** `QuadraticCf`, a frozen object with these fields: `n` (`number`); `period` (`number`); `terms` (`readonly bigint[]`). In words: the length of the non-repeating part, the length of the repeating part, and the terms (cut to the list length).
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.quadraticCf(0n, 1n, 7n, 4);
  console.log(r.n, r.period, r.terms.join(' '));
  ```

  ```text
  1 4 2 1 1 1
  ```

- **Method:** It uses exact whole-number steps of the continued fraction.

### `pellNegative`

- **In plain words:** Solves x times x minus n times y times y equal to minus 1 with the smallest whole numbers. Use it for the negative Pell equation.
- **Call:** `m.f64.pellNegative(n)` returns `PellPair`. `m.f32.pellNegative` is the same: it has only whole-number arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `bigint` | count | the whole number in the equation (0 to 2^64 minus 1). | none |

- **Result:** `PellPair`, a frozen object with these fields: `x` (`bigint`); `y` (`bigint`). In words: the pair (x, y), the smallest solution.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: `n` is a perfect square, or the equation has no solution for `n`. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.pellNegative(13n);
  console.log(r.x, r.y);
  ```

  ```text
  18n 5n
  ```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents.

### `pellNth`

- **In plain words:** Gives the k-th positive solution of the Pell equation. Use it when you need more than the smallest solution.
- **Call:** `m.f64.pellNth(n, k)` returns `PellPair`. Single precision: `m.f32.pellNth` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `bigint` | count | the whole number in the equation. | none |
  | `k` | `number` | count | which solution you want (count). | none |

- **Result:** `PellPair`, a frozen object with these fields: `x` (`bigint`); `y` (`bigint`). In words: the pair (x, y) of the k-th solution.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.pellNth(2n, 2);
  console.log(r.x, r.y);
  ```

  ```text
  17n 12n
  ```

- **Method:** It builds the solution from the smallest one with exact whole numbers.

### `pellGeneral`

- **In plain words:** Finds whole-number solutions of x times x minus n times y times y equal to c. Use it when the right side is not 1.
- **Call:** `m.f64.pellGeneral(n, c, out_len)` returns `PellGeneral`. Single precision: `m.f32.pellGeneral` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `bigint` | count | the whole number in the equation. | none |
  | `c` | `bigint` | none | the right side (whole number). | It must satisfy 0 < c times c < n. |
  | `out_len` | `number` | count | how many pairs the function may write (count). | none |

- **Result:** `PellGeneral`, a frozen object with these fields: `count` (`number`); `out` (`readonly PellPair[]`). In words: the count of pairs, and the pairs (x, y). The count is the full count, even when the list is short.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.pellGeneral(7n, 2n, 2);
  console.log(r.count, r.out.map(p => `${p.x},${p.y}`).join(' '));
  ```

  ```text
  1 3,1 0,0
  ```

- **Method:** It searches the classes of solutions with exact whole-number steps.

### `pellGeneralNext`

- **In plain words:** Gives the next solution of the equation in the same class as a solution that you have. Use it to walk along the solutions.
- **Call:** `m.f64.pellGeneralNext(n, x, y)` returns `PellPair`. `m.f32.pellGeneralNext` is the same: it has only whole-number arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `bigint` | count | the whole number in the equation. | none |
  | `x` | `bigint` | none | a solution that you have (whole numbers). | none |
  | `y` | `bigint` | none | a solution that you have (whole numbers). | none |

- **Result:** `PellPair`, a frozen object with these fields: `x` (`bigint`); `y` (`bigint`). In words: the next pair (x, y).
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.pellGeneralNext(2n, 3n, 2n);
  console.log(r.x, r.y);
  ```

  ```text
  17n 12n
  ```

- **Method:** It multiplies by the smallest solution of the Pell equation.

### `fareyNeighbors`

- **In plain words:** Gives the two fractions next to p/q in the Farey list of order n. Use it to find the closest fractions on each side when the bottom number is bounded.
- **Call:** `m.f64.fareyNeighbors(p, q, n)` returns `FareyNeighbors`. Single precision: `m.f32.fareyNeighbors` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `bigint` | none | the numerator (whole number). | none |
  | `q` | `number` | count | the denominator (count). | none |
  | `n` | `number` | count | the order of the list (count). | none |

- **Result:** `FareyNeighbors`, a frozen object with these fields: `p1` (`bigint`); `q1` (`number`); `p2` (`bigint`); `q2` (`number`). In words: the left fraction and the right fraction.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.fareyNeighbors(1n, 2, 5);
  console.log(`${r.p1}/${r.q1} ${r.p2}/${r.q2}`);
  ```

  ```text
  2/5 3/5
  ```

- **Method:** It uses the extended Euclid algorithm.

### `simplestBetween`

- **In plain words:** Gives the fraction with the smallest bottom number that lies strictly between two fractions. Use it to find the simplest fraction in an interval.
- **Call:** `m.f64.simplestBetween(p1, q1, p2, q2)` returns `Fraction`. Single precision: `m.f32.simplestBetween` takes the same arguments; it rounds each float argument to 32 bits.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p1` | `bigint` | none | the first fraction (numerator, denominator). | none |
  | `q1` | `number` | count | the first fraction (numerator, denominator). | none |
  | `p2` | `bigint` | none | the second fraction. | none |
  | `q2` | `number` | count | the second fraction. | none |

- **Result:** `Fraction`, a frozen object with these fields: `p` (`bigint`); `q` (`number`). In words: the numerator and the denominator of the simplest fraction.
- **Errors:** `ExpmathError` with code `invalid_input` (or `no_value` when no result exists). Cause: an argument is outside its domain. The `reason` text says which one. The field `input` names the argument. Correct that argument.
- **Example:**

  ```js
  const r = m.f64.simplestBetween(1n, 3, 1n, 2);
  console.log(`${r.p}/${r.q}`);
  ```

  ```text
  2/5
  ```

- **Method:** It follows the continued fractions of both ends until they differ.

## Errors

A core error throws `ExpmathError`. It extends `Error`. Its fields are:

- `status`: the full numeric code. It is the kind plus 256 times (the position of the argument plus 1).
- `code`: `invalid_input` (an argument is wrong), `no_value` (no result exists) or `bad_call`.
- `input`: the name of the argument.
- `reason`: the cause in words.

An unknown function name or a wrong argument type gives status 100 (`bad_call`). `STATUS` holds the status kinds.
A Rust panic is not an `ExpmathError`. It traps as a `WebAssembly.RuntimeError`.

## Number types

- A float argument is a JavaScript `number`. The `f64` functions use 64-bit floats. The `f32` functions round each float argument to 32 bits and widen float results to numbers.
- An `i64` or `u64` argument is a `bigint`, such as `61n`. Integer arguments stay exact.
- A count or a length is a whole `number`.
- A list is an array. A list argument or a length is limited to 16,777,216 values.
- Results are frozen copies. One instance must not run two calls at the same time. Call `load` in each worker.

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

### 0.1.1 (2026-12-11)

- First release of `@ricemath/expmath` on npm.
- The package uses a WebAssembly module with `f64` and `f32` calls, type declarations and `ExpmathError`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

- Every number comes from the packaged `expmath.wasm` file. The JavaScript wrapper does no calculation.
- The full binding document is [docs/wasm.md](https://github.com/ricemath/ricemath-expmath/blob/main/docs/wasm.md).
- The page examples run in the gate with `node --test wasm/tests/readme.mjs`.
