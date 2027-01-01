// Number forms of the JavaScript package. Run: node wasm/tests/forms.mjs [module.wasm]
import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { load } from '../js/expmath.js';
import { FORMS } from '../js/forms.js';

const wasm = await readFile(process.argv[2] ?? 'target/wasm/ricemath_expmath_wasm.wasm');
const m = await load(wasm);
const index = (await readFile(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')).trim().split('\n')
  .slice(1).map(line => line.split('\t'));
const camel = name => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());

// One example per function; the values are exact in single precision.
const examples = {
  cfTerms: [2.75, 4], cfValue: [[1n, 2n, 3n]], findPoly: [1.5, 100n, 1000, 2],
  identifyLinear: [1.5, 100n, 1000, [1]], pade: [2, 2, 5, [1, 1, 0.5, 0.25, 0.125]],
  padeEval: [0.5, 2, [1, 0.5], [1, -0.5]], seriesReciprocal: [[1, 1, 0]], seriesExp: [[0, 1, 0]],
  seriesLog: [[1, 1, 0]], pslq: [100n, 1000, [1, 1.5]], bestRational: [2.75, 100], rationalWithin: [2.75, 0.125],
};
const ratioOf = value => {
  let den = 1n;
  while (!Number.isInteger(value)) { value *= 2; den *= 2n; }
  return { num: BigInt(value), den };
};
const same = (a, b) => assert.deepEqual(a, b);

// The list of forms and the package agree: a form of the list is in the package or the page says why not.
const readme = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const section = readme.split('\n## Number types\n')[1]?.split('\n## ')[0] ?? '';
assert.ok(section, 'Number types section');
for (const [fn, , f32, , ratio] of index) {
  const member = camel(fn);
  if (!m.f64[member]) continue; // the function is not in this package at all
  for (const [form, cell, suffix] of [['f32', f32, 'F32'], ['ratio', ratio, 'Ratio']]) {
    const name = member + suffix;
    const there = name in m.forms;
    if (cell === '-') assert.ok(!there, `${name} must not exist`);
    else assert.ok(there || section.includes(`\`${member}\``), `${name}: missing, and the page does not say why`);
  }
}
assert.ok(FORMS.length > 0);
for (const entry of FORMS) assert.equal(typeof m.forms[entry.name], 'function', entry.name);

for (const entry of FORMS) {
  const args = examples[entry.base];
  assert.ok(args, `no example for ${entry.base}`);
  if (entry.form === 'f32') {
    const got = m.forms[entry.name](...args);
    same(got, m.f32[entry.base](...args));
    if (typeof got === 'number') assert.equal(got, Math.fround(got));
  } else {
    const wide = args.map((v, i) => (entry.real.includes(entry.args[i]) ? ratioOf(v) : v));
    const got = m.forms[entry.name](...wide);
    const plain = m.f64[entry.base](...args);
    same(got, entry.exact ? { num: plain.p, den: BigInt(plain.q) } : plain);
  }
}

// Ratio edge cases.
const fails = (fn, text) => assert.throws(fn, error => error.name === 'ExpmathError' && text.test(error.reason));
same(m.forms.bestRationalRatio(3n, 100), { num: 3n, den: 1n });
same(m.forms.rationalWithinRatio(3n, { num: 1n, den: 8n }), { num: 3n, den: 1n });
fails(() => m.forms.bestRationalRatio((1n << 53n) + 1n, 100), /not exact/);
fails(() => m.forms.bestRationalRatio({ num: 1n, den: 0n }, 100), /zero/);
fails(() => m.forms.bestRationalRatio(1n << 63n, 100), /64-bit/);
fails(() => m.forms.bestRationalRatio(2.5, 100), /bigint/);
fails(() => m.forms.cfTermsRatio({ num: 1n, den: -(1n << 64n) }, 4), /64-bit/);
// f32 edge case: a value above the range of f32.
fails(() => m.forms.bestRationalF32(1e39, 100), /range of f32/);
console.log(`forms check: ${FORMS.length} forms`);
