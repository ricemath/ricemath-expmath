import type { Forms } from './forms.js';
/** Core kinds; full statuses include the argument position in the high bits. */
export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3;
  PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100;
}>;
export class ExpmathError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export type Fraction = Readonly<{ p: bigint; q: number }>;
export type PellPair = Readonly<{ x: bigint; y: bigint }>;
export type CfTerms = Readonly<{ n: number; complete: boolean; terms: readonly bigint[] }>;
export type Convergents = Readonly<{ p: readonly bigint[]; q: readonly bigint[] }>;
export type LllReduction = Readonly<{ swaps: number; basis: readonly bigint[] }>;
export type HermiteForm = Readonly<{ rank: number; a: readonly bigint[] }>;
export type SmithForm = Readonly<{ rank: number; diag: readonly bigint[]; a: readonly bigint[] }>;
export type IntegerKernel = Readonly<{ rank: number; kernel: readonly bigint[] }>;
export type Pade = Readonly<{ num: readonly number[]; den: readonly number[] }>;
export type Pslq = Readonly<{ iterations: number; rel: readonly bigint[] }>;
export type SqrtCf = Readonly<{ a0: bigint; period: number; terms: readonly bigint[] }>;
export type QuadraticCf = Readonly<{ n: number; period: number; terms: readonly bigint[] }>;
export type PellGeneral = Readonly<{ count: number; out: readonly PellPair[] }>;
export type FareyNeighbors = Readonly<{ p1: bigint; q1: number; p2: bigint; q2: number }>;
export type Argument = number | bigint | readonly number[] | readonly bigint[];
export type Result = number | readonly number[] | readonly bigint[] | Fraction | PellPair |
  CfTerms | Convergents | LllReduction | HermiteForm | SmithForm | IntegerKernel | Pade |
  Pslq | SqrtCf | QuadraticCf | PellGeneral | FareyNeighbors;
export interface Functions {
  call(name: string, args: readonly Argument[]): Result;
  cfTerms(x: number, terms_len: number): CfTerms;
  convergents(terms: readonly bigint[]): Convergents;
  cfValue(terms: readonly bigint[]): number;
  lllReduce(dim: number, basis: readonly bigint[]): LllReduction;
  hermiteNormalForm(cols: number, a: readonly bigint[]): HermiteForm;
  smithNormalForm(cols: number, diag_len: number, a: readonly bigint[]): SmithForm;
  integerKernel(cols: number, kernel_len: number, a: readonly bigint[]): IntegerKernel;
  solveInteger(cols: number, b_len: number, x_len: number, a: readonly bigint[], b: readonly bigint[]): readonly bigint[];
  pade(num_len: number, den_len: number, work_len: number, c: readonly number[]): Pade;
  padeEval(x: number, num_len: number, num: readonly number[], den: readonly number[]): number;
  seriesReciprocal(f: readonly number[]): readonly number[];
  seriesExp(f: readonly number[]): readonly number[];
  seriesLog(f: readonly number[]): readonly number[];
  pslq(max_coeff: bigint, max_iter: number, x: readonly number[]): Pslq;
  findPoly(x: number, max_coeff: bigint, max_iter: number, coeffs_len: number): readonly bigint[];
  identifyLinear(x: number, max_coeff: bigint, max_iter: number, basis: readonly number[]): readonly bigint[];
  sqrtCf(n: bigint, terms_len: number): SqrtCf;
  pell(n: bigint): PellPair;
  quadraticCf(p: bigint, q: bigint, d: bigint, terms_len: number): QuadraticCf;
  pellNegative(n: bigint): PellPair;
  pellNth(n: bigint, k: number): PellPair;
  pellGeneral(n: bigint, c: bigint, out_len: number): PellGeneral;
  pellGeneralNext(n: bigint, x: bigint, y: bigint): PellPair;
  fareyNeighbors(p: bigint, q: number, n: number): FareyNeighbors;
  simplestBetween(p1: bigint, q1: number, p2: bigint, q2: number): Fraction;
  bestRational(x: number, max_den: number): Fraction;
  rationalWithin(x: number, tol: number): Fraction;
}
export type Expmath = Readonly<{
  version: string; exports: WebAssembly.Exports; functionNames: readonly string[];
  f64: Functions; f32: Functions;
  /** The forms `nameF32` (single precision) and `nameRatio` (whole numbers and fractions). */
  forms: Forms;
}>;
/** Load the given bytes or module; with no argument, load expmath.wasm packaged next to expmath.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Expmath>;
