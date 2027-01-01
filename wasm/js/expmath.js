/** Status kinds; a core status also includes 256 times its argument position. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3,
  PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100,
});

/** An error from the module or a call rejected by the wrapper. */
export class ExpmathError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` ${input}` : ''}: ${reason}`);
    this.name = 'ExpmathError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

import { FORMS } from './forms.js';

/** @typedef {number | bigint | readonly number[] | readonly bigint[]} Argument */
/** @typedef {number | bigint | boolean | readonly number[] | readonly bigint[] | readonly object[]} Field */
/** @typedef {number | readonly number[] | readonly bigint[] | Readonly<Record<string, Field>>} Result */
/** @typedef {{call: (name: string, args: readonly Argument[]) => Result} & Record<string, Function>} Functions */

// Each row is member, module name, arguments (n: number, i/u: 64-bit integer,
// N/I: number/integer slice), and result fields. No function numbers live here.
const MEMBERS = [
  ['cfTerms', 'cf_terms', 'x:n terms_len:n', 'n:n complete:b terms:I'],
  ['convergents', 'convergents', 'terms:I', 'p:I@terms q:I'],
  ['cfValue', 'cf_value', 'terms:I', ':n'],
  ['lllReduce', 'lll_reduce', 'dim:n basis:I', 'swaps:n basis:I'],
  ['hermiteNormalForm', 'hermite_normal_form', 'cols:n a:I', 'rank:n a:I'],
  ['smithNormalForm', 'smith_normal_form', 'cols:n diag_len:n a:I', 'rank:n diag:I@diag_len a:I'],
  ['integerKernel', 'integer_kernel', 'cols:n kernel_len:n a:I', 'rank:n kernel:I'],
  ['solveInteger', 'solve_integer', 'cols:n b_len:n x_len:n a:I b:I', ':I'],
  ['pade', 'pade', 'num_len:n den_len:n work_len:n c:N', 'num:N@num_len den:N'],
  ['padeEval', 'pade_eval', 'x:n num_len:n num:N den:N', ':n'],
  ['seriesReciprocal', 'series_reciprocal', 'f:N', ':N'],
  ['seriesExp', 'series_exp', 'f:N', ':N'],
  ['seriesLog', 'series_log', 'f:N', ':N'],
  ['pslq', 'pslq', 'max_coeff:i max_iter:n x:N', 'iterations:n rel:I'],
  ['findPoly', 'find_poly', 'x:n max_coeff:i max_iter:n coeffs_len:n', ':I'],
  ['identifyLinear', 'identify_linear', 'x:n max_coeff:i max_iter:n basis:N', ':I'],
  ['sqrtCf', 'sqrt_cf', 'n:u terms_len:n', 'a0:u period:n terms:U'],
  ['pell', 'pell', 'n:u', 'x:u y:u'],
  ['quadraticCf', 'quadratic_cf', 'p:i q:i d:u terms_len:n', 'n:n period:n terms:I'],
  ['pellNegative', 'pell_negative', 'n:u', 'x:u y:u'],
  ['pellNth', 'pell_nth', 'n:u k:n', 'x:u y:u'],
  ['pellGeneral', 'pell_general', 'n:u c:i out_len:n', 'count:n out:P'],
  ['pellGeneralNext', 'pell_general_next', 'n:u x:u y:u', 'x:u y:u'],
  ['fareyNeighbors', 'farey_neighbors', 'p:i q:n n:n', 'p1:i q1:n p2:i q2:n'],
  ['simplestBetween', 'simplest_between', 'p1:i q1:n p2:i q2:n', 'p:i q:n'],
  ['bestRational', 'best_rational', 'x:n max_den:n', 'p:i q:n'],
  ['rationalWithin', 'rational_within', 'x:n tol:n', 'p:i q:n'],
];

/** @param {string} reason @param {string} [input] @returns {never} */
function bad(reason, input = '') {
  throw new ExpmathError(STATUS.BAD_CALL, 'bad_call', input, reason);
}


const TWO_53 = 1n << 53n;

/** Read a `bigint` or `{ num, den }` and give the number that is nearest to it; refuse what is not exact.
 * @param {unknown} value @param {string} field @returns {number}
 */
function ratioNumber(value, field) {
  let num;
  let den = 1n;
  if (typeof value === 'bigint') num = value;
  else if (value !== null && typeof value === 'object' && 'num' in value && 'den' in value &&
    typeof value.num === 'bigint' && typeof value.den === 'bigint') ({ num, den } = value);
  else return bad('expected bigint or { num, den } with bigint parts', field);
  for (const part of [num, den]) {
    if (part < -(1n << 63n) || part > (1n << 63n) - 1n) bad('integer outside 64-bit range', field);
  }
  if (den === 0n) bad('denominator is zero', field);
  if (den < 0n) { num = -num; den = -den; }
  if ((num < 0n ? -num : num) > TWO_53 || den > TWO_53) bad('integer is not exact as a number', field);
  return Number(num) / Number(den);
}

/** Round one real input to single precision; a finite value above the range is an error.
 * @param {unknown} value @param {string} field @returns {number}
 */
function single(value, field) {
  if (typeof value !== 'number') return bad('expected number', field);
  const rounded = Math.fround(value);
  if (!Number.isFinite(rounded) && Number.isFinite(value)) bad('value is outside the range of f32', field);
  return rounded;
}

/** @param {unknown} value @returns {unknown} */
function roundAll(value) {
  return Array.isArray(value) ? Object.freeze(value.map(Math.fround)) : typeof value === 'number' ? Math.fround(value) : value;
}

/** Build the forms `nameF32` and `nameRatio` from the generated table; no function has its own wrapper.
 * @param {Functions} f64 @param {Functions} f32 @returns {Readonly<Record<string, Function>>}
 */
function makeForms(f64, f32) {
  /** @type {Record<string, Function>} */
  const forms = {};
  for (const entry of FORMS) {
    forms[entry.name] = /** @param {...any} args */ (...args) => {
      if (args.length !== entry.args.length) bad('wrong argument count', entry.name);
      const converted = args.map((value, i) => {
        const field = entry.args[i];
        if (!entry.real.includes(field)) return value;
        if (entry.form === 'ratio') return ratioNumber(value, field);
        return Array.isArray(value) ? value.map(v => single(v, field)) : single(value, field);
      });
      const result = (entry.form === 'f32' ? f32 : f64)[entry.base](...converted);
      if (entry.form === 'ratio') return entry.exact ? Object.freeze({ num: result.p, den: BigInt(result.q) }) : result;
      if (entry.round.length === 0) return result;
      if (entry.round[0] === '') return roundAll(result);
      return Object.freeze(Object.fromEntries(Object.entries(result).map(
        ([key, value]) => [key, entry.round.includes(key) ? roundAll(value) : value])));
    };
  }
  return Object.freeze(forms);
}

/** File name of the module packaged next to this file. */
const PACKAGED = 'expmath.wasm';

/** Read the packaged module: node:fs for a file: URL (Node), fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED, import.meta.url);
  if (url.protocol === 'file:') {
    // Names in variables keep the Node modules out of browser bundles and out of the type check.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsName), import(urlName)]);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) bad(`cannot fetch ${PACKAGED}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Load bytes or a compiled module without imports; with no argument, load the packaged module.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Functions, f32: Functions, forms: Readonly<Record<string, Function>>}>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const module = source instanceof WebAssembly.Module ? source :
    await WebAssembly.compile(/** @type {BufferSource} */ (ArrayBuffer.isView(source) ?
      new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source));
  const { exports } = await WebAssembly.instantiate(module, {});
  const exportedMemory = exports.memory;
  if (!(exportedMemory instanceof WebAssembly.Memory)) bad('missing exported memory');
  const memory = exportedMemory;
  /** @param {string} name @param {...number} args @returns {number} */
  function invoke(name, ...args) {
    const fn = exports[`rm_expmath_wasm_${name}`];
    if (typeof fn !== 'function') bad('missing module export', name);
    return Number(fn(...args));
  }
  /** @param {number} ptr @returns {string} */
  function text(ptr) {
    const bytes = new Uint8Array(memory.buffer);
    let end = ptr;
    while (end < bytes.length && bytes[end] !== 0) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  }
  const functionNames = Object.freeze(Array.from(
    { length: invoke('function_count') }, (_, i) => text(invoke('function_name', i))));
  const version = text(invoke('version'));
  /** @param {string} precision @returns {Functions} */
  function functions(precision) {
    /** @param {string} name @param {readonly Argument[]} args @returns {Result} */
    function call(name, args) {
      const index = functionNames.indexOf(name);
      const row = MEMBERS.find(r => r[1] === name);
      if (index < 0 || !row) bad('unknown function name', name);
      const specs = row[2].split(' ').map(s => s.split(':'));
      if (!Array.isArray(args) || args.length !== specs.length) bad('wrong argument count', name);
      /** @type {{value: number | bigint, type: string}[]} */
      const slots = [];
      specs.forEach(([field, type], i) => {
        const arg = args[i];
        const slice = type === 'I' || type === 'N';
        if (slice ? !Array.isArray(arg) : typeof arg !== (type === 'n' ? 'number' : 'bigint')) {
          bad('wrong argument type', field);
        }
        const values = slice ? /** @type {readonly (number | bigint)[]} */ (arg) : [arg];
        for (const value of values) {
          const kind = slice ? (type === 'I' ? 'i' : 'n') : type;
          if (kind === 'n') {
            if (typeof value !== 'number') bad('expected number', field);
          } else {
            if (typeof value !== 'bigint') bad('expected bigint', field);
            const min = kind === 'u' ? 0n : -(1n << 63n);
            const max = kind === 'u' ? (1n << 64n) - 1n : (1n << 63n) - 1n;
            if (value < min || value > max) bad('integer outside 64-bit range', field);
          }
          slots.push({ value: /** @type {number | bigint} */ (value), type: kind });
        }
      });
      if (slots.length > 16777216) bad('too many argument values', name);
      const ptr = invoke('args', slots.length);
      if (!ptr && slots.length) bad('argument allocation refused', name);
      const input = new DataView(memory.buffer);
      slots.forEach(({ value, type }, i) => {
        const offset = ptr + i * 8;
        if (type === 'n') input.setFloat64(offset, /** @type {number} */ (value), true);
        else if (type === 'u') input.setBigUint64(offset, /** @type {bigint} */ (value), true);
        else input.setBigInt64(offset, /** @type {bigint} */ (value), true);
      });
      const status = invoke(precision, index);
      if (status !== STATUS.OK) {
        const detail = invoke('error_ptr');
        const code = text(invoke('status_name', status));
        throw new ExpmathError(status, code, text(detail + 48), text(detail + 80));
      }
      const start = invoke('result_ptr');
      const length = invoke('result_len');
      const output = new DataView(memory.buffer);
      let cursor = 0;
      /** @param {string} type @returns {number | bigint | boolean} */
      function scalar(type) {
        const offset = start + cursor++ * 8;
        if (type === 'i') return output.getBigInt64(offset, true);
        if (type === 'u') return output.getBigUint64(offset, true);
        const value = output.getFloat64(offset, true);
        return type === 'b' ? Boolean(value) : value;
      }
      /** @type {Record<string, Field>} */
      const result = {};
      for (const spec of row[3].split(' ')) {
        const [field, format] = spec.split(':');
        const [type, bound] = format.split('@');
        /** @type {Field} */
        let value;
        if ('INUP'.includes(type)) {
          const arg = bound ? args[specs.findIndex(s => s[0] === bound)] : undefined;
          const count = bound ? (Array.isArray(arg) ? arg.length : Number(arg)) :
            (length - cursor) / (type === 'P' ? 2 : 1);
          // Each format produces a homogeneous number, bigint, or Pell-pair array.
          value = /** @type {Field} */ (Object.freeze(Array.from({ length: count }, () => type === 'P' ?
            Object.freeze({ x: scalar('u'), y: scalar('u') }) : scalar(type.toLowerCase()))));
        } else value = scalar(type);
        if (!field) return /** @type {Result} */ (value);
        result[field] = value;
      }
      return Object.freeze(result);
    }
    const api = /** @type {Functions} */ ({ call });
    for (const [member, name] of MEMBERS) {
      api[member] = /** @param {...Argument} args */ (...args) => call(name, args);
    }
    return Object.freeze(api);
  }
  const f64 = functions('call');
  const f32 = functions('call_f32');
  return Object.freeze({ version, exports, functionNames, f64, f32, forms: makeForms(f64, f32) });
}
