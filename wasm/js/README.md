# @ricemath/expmath

This package calculates experimental mathematics functions: continued fractions, integer lattices (LLL), PSLQ, Pade approximants, Pell equations and rational approximation. Every number comes from the packaged `expmath.wasm` file. The JavaScript wrapper does no calculation.

## Install

```sh
npm install @ricemath/expmath
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.

## Example (Node)

```js
import { load, ExpmathError } from '@ricemath/expmath';

const m = await load();
const r = m.f64.bestRational(0.5, 10);
console.log(`${r.p}/${r.q}`); // -> 1/2
const p = m.f32.pell(2n);
console.log(`${p.x} ${p.y}`); // -> 3 2
try {
  m.f64.pell(4n);
} catch (error) {
  if (error instanceof ExpmathError) console.log(error.status, error.code); // -> 257 invalid_input
}
```

## Example (browser)

Call `load()` with no argument. It fetches `expmath.wasm` from the URL next to `expmath.js`.
A bundler can move the file. Then give `load` the bytes (an `ArrayBuffer` or a typed array) or a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/expmath';

const bytes = await (await fetch('/assets/expmath.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, and two sets of functions: `f64` and `f32`. Each set has the same members. Members take positional arguments.

| Member | Use |
| --- | --- |
| `call(name, args)` | Call a function by its snake_case name. |
| `cfTerms`, `convergents`, `cfValue` | Continued fraction terms, convergents and value. |
| `lllReduce` | LLL reduction of an integer basis. |
| `hermiteNormalForm`, `smithNormalForm` | Hermite and Smith normal forms. |
| `integerKernel`, `solveInteger` | Integer kernel and integer linear systems. |
| `pade`, `padeEval` | Pade approximant and its value. |
| `seriesReciprocal`, `seriesExp`, `seriesLog` | Power series operations. |
| `pslq`, `findPoly`, `identifyLinear` | Integer relations, polynomial search and linear identification. |
| `sqrtCf`, `quadraticCf` | Continued fractions of quadratic irrationals. |
| `pell`, `pellNegative`, `pellNth`, `pellGeneral`, `pellGeneralNext` | Pell equations. |
| `fareyNeighbors`, `simplestBetween` | Farey neighbours and simplest fraction in an interval. |
| `bestRational`, `rationalWithin` | Rational approximation of a number. |

## Errors

A core error throws `ExpmathError`. It extends `Error` and has these fields: `status` (the full numeric code), `code`, `input` (the name of the argument) and `reason`.
The `code` is `invalid_input`, `no_value` or `bad_call`. An unknown function name or a wrong argument type gives status 100 (`bad_call`). `STATUS` holds the status kinds.
A Rust panic is not an `ExpmathError`. It traps as a `WebAssembly.RuntimeError`.

## Numbers and accuracy

A float argument is a JavaScript number. An `i64` or `u64` argument is a `bigint`. A count or a length is a whole number.
The `f64` functions use 64-bit floats. The `f32` functions round each float argument to 32 bits and widen float results to numbers. Integer arguments stay exact.
Results are frozen copies. One instance must not run two calls at the same time. Call `load` in each worker.
A list argument or a length is limited to 16,777,216 values.

## Documentation

Full documentation: https://github.com/ricemath/ricemath-expmath/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See the files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
