# @ricemath/expmath

Experimental mathematics functions (continued fractions, integer lattices, PSLQ, Padé approximants,
Pell equations, rational approximation) as a WebAssembly module with a small JavaScript wrapper. The
wrapper computes nothing; every result comes from the module.

## Install

```sh
npm install @ricemath/expmath
```

## Example (Node 22 or later)

```js
import { load, ExpmathError } from '@ricemath/expmath';

const m = await load(); // loads expmath.wasm from the package
console.log(m.version);
const r = m.f64.bestRational(0.5, 10);
console.log(`${r.p}/${r.q}`);
try { m.f64.pell(4n); } catch (error) {
  if (error instanceof ExpmathError) console.log(error.code, error.reason);
}
```

`load(bytes)` also accepts the module bytes or a compiled `WebAssembly.Module`. In a browser, `load()`
fetches `expmath.wasm` from the URL next to `expmath.js`.

Full documentation: [docs/wasm.md](https://github.com/ricemath/ricemath-expmath-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
