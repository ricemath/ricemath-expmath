import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { load, ExpmathError, STATUS } from '../js/expmath.js';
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

// Fresh f64 points (tests/sverif/generated/fresh_points.tsv): column O to the row bound k * eps * scale.
const fresh = (await readFile(new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url), 'utf8'))
  .trimEnd().split('\n').filter(line => line.startsWith('f64\t'));
const floatOutputs = new Set(['cf_value', 'pade', 'pade_eval', 'series_reciprocal', 'series_exp', 'series_log']);
/** @param {any} p @param {string} name @param {string[]} a @returns {(number | bigint)[]} */
function freshEvaluate(p, name, a) {
  const n = (/** @type {number} */ i) => Number(a[i]);
  const b = (/** @type {number} */ i) => BigInt(a[i]);
  const ints = (/** @type {number} */ from) => a.slice(from).map(v => BigInt(v));
  const nums = (/** @type {number} */ from) => a.slice(from).map(Number);
  switch (name) {
    case 'cf_terms': { const v = p.cfTerms(n(0), n(1)); return [v.n, v.complete ? 1 : 0, ...v.terms.slice(0, v.n)]; }
    case 'convergents': { const v = p.convergents(ints(0)); return [...v.p, ...v.q]; }
    case 'cf_value': return [p.cfValue(ints(0))];
    case 'best_rational': { const v = p.bestRational(n(0), n(1)); return [v.p, v.q]; }
    case 'rational_within': { const v = p.rationalWithin(n(0), n(1)); return [v.p, v.q]; }
    case 'farey_neighbors': { const v = p.fareyNeighbors(b(0), n(1), n(2)); return [v.p1, v.q1, v.p2, v.q2]; }
    case 'simplest_between': { const v = p.simplestBetween(b(0), n(1), b(2), n(3)); return [v.p, v.q]; }
    case 'sqrt_cf': { const v = p.sqrtCf(b(0), n(1)); return [v.a0, v.period, ...v.terms.slice(0, Math.min(v.period, n(1)))]; }
    case 'pell': { const v = p.pell(b(0)); return [v.x, v.y]; }
    case 'pell_negative': { const v = p.pellNegative(b(0)); return [v.x, v.y]; }
    case 'pell_nth': { const v = p.pellNth(b(0), n(1)); return [v.x, v.y]; }
    case 'pell_general_next': { const v = p.pellGeneralNext(b(0), b(1), b(2)); return [v.x, v.y]; }
    case 'quadratic_cf': { const v = p.quadraticCf(b(0), b(1), b(2), n(3)); return [v.n, v.period, ...v.terms.slice(0, Math.min(v.n + v.period, n(3)))]; }
    case 'pell_general': { const v = p.pellGeneral(b(0), b(1), n(2)); return [v.count, ...v.out.slice(0, Math.min(v.count, n(2))).flatMap((/** @type {any} */ o) => [o.x, o.y])]; }
    case 'pade': { const v = p.pade(n(0), n(1), 64, nums(2)); return [...v.num, ...v.den]; }
    case 'pade_eval': return [p.padeEval(n(4), 2, [n(0), n(1)], [n(2), n(3)])];
    case 'series_reciprocal': return [...p.seriesReciprocal(nums(0))];
    case 'series_exp': return [...p.seriesExp(nums(0))];
    case 'series_log': return [...p.seriesLog(nums(0))];
    case 'pslq': return [...p.pslq(1000n, 1000, nums(0)).rel];
    case 'find_poly': return [...p.findPoly(n(0), 1000n, 1000, 2)];
    case 'identify_linear': return [...p.identifyLinear(n(0), 1000n, 1000, [n(1)])];
    case 'lll_reduce': { const v = p.lllReduce(n(0), ints(1)); return [v.swaps, ...v.basis]; }
    case 'hermite_normal_form': { const v = p.hermiteNormalForm(n(0), ints(1)); return [v.rank, ...v.a]; }
    case 'smith_normal_form': { const v = p.smithNormalForm(n(0), 2, ints(1)); return [v.rank, ...v.diag]; }
    case 'integer_kernel': { const v = p.integerKernel(n(0), n(0) * n(0) + 2, ints(1)); return [v.rank, ...v.kernel]; }
    case 'solve_integer': { const all = ints(1); return [...p.solveInteger(n(0), all.length - 4, n(0) + 2, all.slice(0, 4), all.slice(4))]; }
    default: throw new Error(`unknown fresh function ${name}`);
  }
}
let freshCount = 0;
for (const line of fresh) {
  const [, name, ...rest] = line.split('\t');
  const [expected, scaleText, kText] = rest.slice(7, 10);
  const args = rest.slice(0, 7).filter(v => v !== '-');
  const got = freshEvaluate(m.f64, name, args);
  const want = expected.split(',');
  assert.equal(got.length, want.length, `fresh ${name} ${args}: width`);
  const scale = Number(scaleText);
  const bound = Number(kText) * Number.EPSILON * scale;
  got.forEach((v, j) => {
    const label = `fresh ${name} ${args} [${j}]: ${v} oracle ${want[j]} bound ${bound}`;
    if (!floatOutputs.has(name)) assert.equal(BigInt(v), BigInt(want[j]), label);
    else if (scale === 0) assert.ok(Object.is(Number(v), Number(want[j])), label);
    else assert.ok(Math.abs(Number(v) - Number(want[j])) <= bound, label);
  });
  freshCount++;
}
assert.ok(freshCount >= 60, 'fresh f64 coverage');
console.log(`wasm replay: ${freshCount} fresh f64 rows equal column O to the row bound`);


// Given core and dispatch failures, each precision preserves details and clears them on success.
assert.deepEqual(STATUS, { OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3,
  PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });
const cString = ptr => {
  const raw = new Uint8Array(e.memory.buffer, Number(ptr));
  return new TextDecoder().decode(raw.subarray(0, raw.indexOf(0)));
};
assert.equal(cString(e.rm_expmath_wasm_version()), m.version);
for (const [status, name] of [[0, 'ok'], [257, 'invalid_input'], [2, 'no_value'],
  [100, 'bad_call'], [3, 'unknown'], [4, 'unknown'], [5, 'unknown']]) {
  assert.equal(cString(e.rm_expmath_wasm_status_name(status)), name);
}
for (const precision of ['f64', 'f32']) {
  const p = m[precision];
  for (const [x, status, code, input, reason] of [
    [NaN, 257, 'invalid_input', 'x', 'must be finite'],
    [2 ** -63, 2, 'no_value', '', 'x is outside the range 2^-62 <= |x| < 2^62'],
  ]) {
    assert.throws(() => p.cfTerms(x, 4), error => {
      assert.ok(error instanceof ExpmathError);
      assert.deepEqual([error.status, error.code, error.input, error.reason],
        [status, code, input, reason]);
      const detail = Number(e.rm_expmath_wasm_error_ptr());
      assert.equal(new DataView(e.memory.buffer).getInt32(detail, true), status);
      return true;
    });
    assert.equal(p.cfValue([1n, 2n]), 1.5);
    const detail = Number(e.rm_expmath_wasm_error_ptr());
    assert.ok(new Uint8Array(e.memory.buffer, detail, 208).every(v => v === 0),
      'successful dispatch must clear the previous error detail');
  }
  for (const [name, args, reason] of [
    ['missing', [], 'unknown function name'], ['cf_value', [], 'wrong argument count'],
  ]) {
    assert.throws(() => p.call(name, args), error => {
      assert.ok(error instanceof ExpmathError);
      assert.deepEqual([error.status, error.code, error.input, error.reason],
        [STATUS.BAD_CALL, 'bad_call', name, reason]);
      return true;
    });
  }
  e.rm_expmath_wasm_args(0);
  const call = precision === 'f64' ? e.rm_expmath_wasm_call : e.rm_expmath_wasm_call_f32;
  assert.equal(call(0xffffffff), STATUS.BAD_CALL);
  assert.equal(cString(e.rm_expmath_wasm_error_ptr() + 80), 'unknown function number');
  assert.equal(e.rm_expmath_wasm_result_len(), 0);
  assert.equal(p.cfValue([1n, 2n]), 1.5);
}
console.log('wasm error contracts: both precisions, malformed dispatch, success reset');
