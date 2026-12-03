import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { load, ExpmathError } from '../js/expmath.js';
const module = await WebAssembly.compile(await readFile(process.argv[2] ?? 'target/wasm/ricemath_expmath_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const e = m.exports;
const text = await readFile(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8');
const skipped = new Map([
  // Native coverage: tests/{contfrac,pslq,identify,constants}.rs::replay_f64_and_f32.
  ['fixtures/cases.tsv', [509, 510, 943, 995, ...Array.from({ length: 36 }, (_, i) => 1208 + i)]],
  ['fixtures/cases_f32.tsv', [402, 403, 824, 863, ...Array.from({ length: 36 }, (_, i) => 1076 + i)]],
  ['data/kernel.tsv', [83, 91]], // tests/kernel.rs::replay_every_row (host usize range).
  // Native coverage: tests/series.rs::replay_f64_and_f32 (independent buffer lengths).
  ...['data/series.tsv', 'data/series_f32.tsv'].map(f => [f, [140, 141, 142, 143, 281, 282, 283, 284, 421, 422, 423, 424]]),
]);
const covered = new Set();
// Scalar slots: n number, i signed integer, u unsigned integer; uppercase means slice.
const formats = ['nn', 'I', 'I', 'nI', 'nI', 'nnI', 'nnI', 'nnnII', 'nnnN', 'nnNN', 'N', 'N', 'N', 'inN', 'ninn', 'ninN', 'un', 'u', 'iiun', 'u', 'un', 'uin', 'uuu', 'inn', 'inin', 'nn', 'nn'];
const bytes = new DataView(new ArrayBuffer(8));
function value(hex, kind) {
  bytes.setBigUint64(0, BigInt(`0x${hex}`), true);
  return kind === 'i' ? bytes.getBigInt64(0, true) : kind === 'u' ? bytes.getBigUint64(0, true) : bytes.getFloat64(0, true);
}
function resultBits(result) {
  if (typeof result === 'object') return Object.values(result).flatMap(resultBits);
  if (typeof result === 'bigint') bytes.setBigUint64(0, BigInt.asUintN(64, result), true);
  else bytes.setFloat64(0, Number(result), true);
  return [bytes.getBigUint64(0, true).toString(16).padStart(16, '0')];
}
function argumentsFor(f, slots) {
  let cursor = 0;
  return [...formats[f]].map((kind, index) => {
    if (kind === kind.toLowerCase()) return value(slots[cursor++], kind);
    let count = slots.length - cursor;
    if (f === 7 && index === 3) count -= value(slots[1], 'n');
    if (f === 9 && index === 2) count = value(slots[1], 'n');
    return Array.from({ length: count }, () => value(slots[cursor++], kind.toLowerCase()));
  });
}
let count = 0;
let end;
let differences = 0;
const seen = new Set();
const split = s => s === '-' ? [] : s.split(',');
function mismatch(label, actual, expected) {
  try { assert.deepEqual(actual, expected); }
  catch {
    if (differences++ < 20) console.error(`${label}: got ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)}`);
  }
}
for (const line of text.trimEnd().split('\n')) {
  assert.equal(end, undefined, 'END must be last');
  if (line.startsWith('S\t')) {
    const [, label] = line.split('\t');
    const [file, row] = label.split(':');
    assert.ok(skipped.get(file)?.includes(Number(row)), `unexpected skipped row ${label}`);
    assert.ok(!covered.has(label), `duplicate ${label}`);
    covered.add(label);
    continue;
  }
  if (line.startsWith('END ')) { end = Number(line.slice(4)); continue; }
  const [tag, precision, number, label, input, output, status, field, ...extra] = line.split('\t');
  assert.equal(tag, 'R');
  assert.equal(extra.length, 0);
  assert.ok(precision === 'f32' || precision === 'f64');
  const f = Number(number);
  const id = label.split(':').slice(0, 2).join(':');
  assert.ok(!covered.has(id), `duplicate ${id}`);
  covered.add(id);
  assert.ok(Number.isInteger(f) && f >= 0 && f < m.functionNames.length);
  for (const slot of [...split(input), ...split(output)]) assert.match(slot, /^[0-9a-f]{16}$/);
  let actualStatus = 0;
  let actualField = '-';
  let result;
  try { result = m[precision].call(m.functionNames[f], argumentsFor(f, split(input))); }
  catch (error) {
    if (!(error instanceof ExpmathError)) throw error;
    actualStatus = error.status;
    actualField = error.input || '-';
  }
  const view = new DataView(e.memory.buffer);
  const actual = Array.from({ length: Number(e.rm_expmath_wasm_result_len()) }, (_, i) =>
    view.getBigUint64(Number(e.rm_expmath_wasm_result_ptr()) + 8 * i, true).toString(16).padStart(16, '0'));
  mismatch(label, [actualStatus, actualField, actual], [Number(status), field, split(output)]);
  if (actualStatus === 0) mismatch(`${label} wrapper`, resultBits(result), split(output));
  count++;
  seen.add(f);
}
assert.equal(count, end, 'row count must equal END');
assert.ok(count > 0);
assert.equal(seen.size, m.functionNames.length, 'each function number must have a line');
for (const file of ['fixtures/cases.tsv', 'fixtures/cases_f32.tsv', 'data/farey.tsv', 'data/kernel.tsv', 'data/normal_forms.tsv', 'data/pell_general.tsv', 'data/quadratic_cf.tsv', 'data/series.tsv', 'data/series_f32.tsv']) {
  const rows = (await readFile(new URL(`../../tests/${file}`, import.meta.url), 'utf8')).trimEnd().split('\n');
  rows.forEach((line, i) => {
    if (line && !line.startsWith('#') && !line.startsWith('function\t')) assert.ok(covered.delete(`${file}:${i + 1}`), `missing ${file}:${i + 1}`);
  });
}
assert.equal(covered.size, 0, 'no extra rows');
for (const precision of ['f64', 'f32']) {
  const p = m[precision];
  assert.deepEqual(p.bestRational(0.5, 10), p.call('best_rational', [0.5, 10]));
  assert.deepEqual(p.pell(2n), p.call('pell', [2n]));
  assert.deepEqual(p.cfTerms(1.5, 4), p.call('cf_terms', [1.5, 4]));
}
assert.equal(differences, 0, `${differences} fixture differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
