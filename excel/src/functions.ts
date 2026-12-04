import { call, cell, engine, integer } from "./engine.ts";
import { ExpmathError, STATUS } from "../../wasm/js/expmath.js";
import type { Functions, Result } from "../../wasm/js/expmath.js";
import type { Cell } from "./engine.ts";

/**
 * Expand the exact binary value as a simple continued fraction.
 * @customfunction CF_TERMS
 * @param x Unitless finite real: zero or 2^-62 <= |x| < 2^62.
 * @param terms Unitless output capacity, integer >= 1 (maximum 16777214).
 * @returns Unitless row: n, complete (TRUE/FALSE), then terms in order; large integers as text.
 */
export function cf_terms(x: number, terms: number): Cell[][] {
  return call((): Cell[][] => {
    // Match the core input order before checking the Excel output capacity.
    if (!Number.isFinite(x)) {
      throw new ExpmathError(STATUS.INVALID_INPUT, "invalid_input", "x", "must be finite");
    }
    const result = engine().f64.cfTerms(x, integer(terms, "terms", 1, 16777214));
    return [[result.n, result.complete, ...result.terms.map(cell)]];
  });
}
/**
 * Compute every convergent of a simple continued fraction.
 * @customfunction CONVERGENTS
 * @param terms Unitless i64 integer or digit-text range, nonempty; entries after the first >= 1, row by row.
 * @param p Unitless numerator output length, integer equal to the number of terms.
 * @param q Unitless denominator output length, integer equal to the number of terms.
 * @returns Unitless row: p numerators then q denominators; large integers as digit text.
 */
export function convergents(terms: Range, p: number, q: number): Cell[][] {
  return call((): Cell[][] => {
    const values = integers(terms, "terms");
    if (values.length === 0 || values.slice(1).some((value: bigint): boolean => value < 1n)) {
      throw new ExpmathError(
        STATUS.INVALID_INPUT,
        "invalid_input",
        "terms",
        "must be nonempty with positive terms after the first",
      );
    }
    integer(p, "p", values.length, values.length);
    integer(q, "q", values.length, values.length);
    const result = engine().f64.convergents(values);
    return [[...result.p.map(cell), ...result.q.map(cell)]];
  });
}
/**
 * Evaluate a simple continued fraction by backward recurrence.
 * @customfunction CF_VALUE
 * @param terms Unitless i64 integer or digit-text range, nonempty; entries after the first >= 1, row by row.
 * @returns Unitless double value of the continued fraction.
 */
export function cf_value(terms: Range): number {
  return call((): number => engine().f64.cfValue(integers(terms, "terms")));
}
/**
 * Reduce a small integer lattice basis using LLL with delta = 3/4.
 * @customfunction LLL_REDUCE
 * @param basis Unitless integer range, row by row; 1 to 8 vectors, |entry| <= 2^20.
 * @param dim Unitless vector dimension, integer from 1 to 8; must divide the entry count.
 * @returns Unitless row: swaps, then reduced basis in row order; large integers as text.
 */
export function lll_reduce(basis: Range, dim: number): Cell[][] {
  return call((): Cell[][] => {
    const result = engine().f64.lllReduce(integer(dim, "dim", 1, 8), integers(basis, "basis"));
    return [[result.swaps, ...result.basis.map(cell)]];
  });
}

function api(): Functions {
  return engine().f64;
}
type Int = number | string;
type Range = Int[][];
function i64(value: Int, name = "max_coeff", unsigned = false): bigint {
  if (typeof value === "number" ? !Number.isInteger(value) : !/^-?\d+$/u.test(value))
    throw new ExpmathError(STATUS.INVALID_INPUT, "invalid_input", name, "expected integer text");
  const result = BigInt(value);
  if (result < (unsigned ? 0n : -(1n << 63n)) || result >= 1n << (unsigned ? 64n : 63n))
    throw new ExpmathError(STATUS.INVALID_INPUT, "invalid_input", name, "outside 64-bit range");
  return result;
}
function integers(range: Range, name: string): bigint[] {
  return range.flat().map((value: Int): bigint => i64(value, name));
}
function size(value: number, name: string): number {
  return integer(value, name, 0, 16777216);
}
function u32(value: number, name = "max_iter"): number {
  return integer(value, name, 0, 4294967295);
}
function u64(value: Int, name: string): bigint {
  return i64(value, name, true);
}
function series(f: number[][], out: number): number[] {
  integer(out, "out", 1, 32);
  if (f.flat().length < out)
    throw new ExpmathError(STATUS.INVALID_INPUT, "invalid_input", "f", "too few coefficients");
  return f.flat().slice(0, out);
}
function cells(value: unknown): Cell[] {
  if (value && typeof value === "object") return Object.values(value).flatMap(cells);
  return [typeof value === "bigint" ? cell(value) : (value as Cell)];
}
function spill(fn: () => Result, list = false): Cell[][] {
  return call(() => {
    const values = cells(fn());
    return list ? values.map((v: Cell): Cell[] => [v]) : [values];
  });
}
/** Compute row Hermite normal form.
 * @customfunction HERMITE_NORMAL_FORM
 * @param a Unitless i64 matrix, row by row; 1 through 8 rows and columns; magnitude <= 2^20.
 * @param cols Unitless column count, integer 1 through 8.
 * @returns Unitless row: rank, then matrix entries; large integers as digit text. */
export const hermite_normal_form = (a: Range, cols: number): Cell[][] =>
  spill(() => api().hermiteNormalForm(size(cols, "cols"), integers(a, "a")));
/** Compute Smith normal form.
 * @customfunction SMITH_NORMAL_FORM
 * @param a Unitless i64 matrix, row by row; 1 through 8 rows and columns; magnitude <= 2^20.
 * @param cols Unitless column count, integer 1 through 8.
 * @param diag Unitless diagonal capacity, integer at least min(rows, cols).
 * @returns Unitless row: rank, diagonal entries, then matrix entries; large integers as digit text. */
export const smith_normal_form = (a: Range, cols: number, diag: number): Cell[][] =>
  spill(() => api().smithNormalForm(size(cols, "cols"), size(diag, "diag"), integers(a, "a")));
/** Compute an integer kernel basis.
 * @customfunction INTEGER_KERNEL
 * @param a Unitless i64 matrix, row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20.
 * @param cols Unitless column count, integer 1 through 8.
 * @param kernel Unitless output capacity, integer at least cols * cols.
 * @returns Unitless row: rank, then kernel entries; large integers as digit text. */
export const integer_kernel = (a: Range, cols: number, kernel: number): Cell[][] =>
  spill(() => api().integerKernel(size(cols, "cols"), size(kernel, "kernel"), integers(a, "a")));
/** Solve an integer linear system.
 * @customfunction SOLVE_INTEGER
 * @param a Unitless i64 matrix, row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20.
 * @param cols Unitless column count, integer 1 through 8.
 * @param b Unitless i64 right-hand side range, one entry per row, magnitude <= 2^20.
 * @param x Unitless solution capacity, integer at least cols.
 * @returns Unitless column of integer solution entries; large integers as digit text. */
export const solve_integer = (a: Range, cols: number, b: Range, x: number): Cell[][] =>
  spill(
    () =>
      api().solveInteger(
        size(cols, "cols"),
        b.flat().length,
        size(x, "x"),
        integers(a, "a"),
        integers(b, "b"),
      ),
    true,
  );
/** Build a Pade approximant from Taylor coefficients.
 * @customfunction PADE
 * @param c Unitless finite coefficients in increasing powers; at least num + den - 1.
 * @param num Unitless numerator capacity, positive integer.
 * @param den Unitless denominator capacity, positive integer.
 * @param work Unitless work capacity, integer at least den * (den - 1).
 * @returns Unitless row: numerator then denominator coefficients. */
export const pade = (c: number[][], num: number, den: number, work: number): Cell[][] =>
  spill(() => api().pade(size(num, "num"), size(den, "den"), size(work, "work"), c.flat()));
/** Evaluate a Pade approximant.
 * @customfunction PADE_EVAL
 * @param num Unitless nonempty finite coefficients, increasing powers.
 * @param den Unitless nonempty finite coefficients, increasing powers.
 * @param x Unitless finite evaluation point.
 * @returns Unitless double quotient. */
export const pade_eval = (num: number[][], den: number[][], x: number): number =>
  call(() => api().padeEval(x, num.flat().length, num.flat(), den.flat()));
/** Compute Taylor coefficients of the reciprocal; f0 must be nonzero.
 * @customfunction SERIES_RECIPROCAL
 * @param f Unitless finite Taylor coefficients, at least out entries; unused entries are ignored.
 * @param out Unitless output capacity, integer 1 through 32.
 * @returns Unitless column of Taylor coefficients. */
export const series_reciprocal = (f: number[][], out: number): Cell[][] =>
  spill(() => api().seriesReciprocal(series(f, out)), true);
/** Compute Taylor coefficients of the exponential.
 * @customfunction SERIES_EXP
 * @param f Unitless finite Taylor coefficients, at least out entries; unused entries are ignored.
 * @param out Unitless output capacity, integer 1 through 32.
 * @returns Unitless column of Taylor coefficients. */
export const series_exp = (f: number[][], out: number): Cell[][] =>
  spill(() => api().seriesExp(series(f, out)), true);
/** Compute Taylor coefficients of the logarithm; f0 must be positive.
 * @customfunction SERIES_LOG
 * @param f Unitless finite Taylor coefficients, at least out entries; unused entries are ignored.
 * @param out Unitless output capacity, integer 1 through 32.
 * @returns Unitless column of Taylor coefficients. */
export const series_log = (f: number[][], out: number): Cell[][] =>
  spill(() => api().seriesLog(series(f, out)), true);
/** Find a candidate integer relation with PSLQ.
 * @customfunction PSLQ
 * @param x Unitless finite range of 2 through 8 entries.
 * @param max_coeff Unitless positive i64 integer or digit text.
 * @param max_iter Unitless iteration limit, u32 integer.
 * @param rel Unitless relation capacity, integer equal to x length.
 * @returns Unitless row: iterations, then relation coefficients; large integers as digit text. */
export const pslq = (x: number[][], max_coeff: Int, max_iter: number, rel: number): Cell[][] =>
  spill(() => {
    integer(rel, "rel", x.flat().length, x.flat().length);
    return api().pslq(i64(max_coeff), u32(max_iter), x.flat());
  });
/** Find a candidate integer polynomial.
 * @customfunction FIND_POLY
 * @param x Unitless finite real.
 * @param max_coeff Unitless positive i64 integer or digit text.
 * @param max_iter Unitless iteration limit, u32 integer.
 * @param coeffs Unitless coefficient capacity, integer 2 through 8.
 * @returns Unitless column of coefficients in increasing powers; large integers as digit text. */
export const find_poly = (x: number, max_coeff: Int, max_iter: number, coeffs: number): Cell[][] =>
  spill(() => api().findPoly(x, i64(max_coeff), u32(max_iter), size(coeffs, "coeffs")), true);
/** Find a candidate relation with supplied constants.
 * @customfunction IDENTIFY_LINEAR
 * @param x Unitless finite real.
 * @param basis Unitless finite range of 1 through 7 constants.
 * @param max_coeff Unitless positive i64 integer or digit text.
 * @param max_iter Unitless iteration limit, u32 integer.
 * @param coeffs Unitless output capacity, integer equal to basis length + 1.
 * @returns Unitless column: x coefficient, then basis coefficients; large integers as digit text. */
export const identify_linear = (
  x: number,
  basis: number[][],
  max_coeff: Int,
  max_iter: number,
  coeffs: number,
): Cell[][] =>
  spill(() => {
    integer(coeffs, "coeffs", basis.flat().length + 1, basis.flat().length + 1);
    return api().identifyLinear(x, i64(max_coeff), u32(max_iter), basis.flat());
  }, true);
/** Expand a square root as a periodic continued fraction.
 * @customfunction SQRT_CF
 * @param n Unitless u64 integer or digit text, including squares and zero.
 * @param terms Unitless output capacity, nonnegative integer.
 * @returns Unitless row: a0, period, then terms; large integers as digit text. */
export const sqrt_cf = (n: Int, terms: number): Cell[][] =>
  spill(() => api().sqrtCf(u64(n, "n"), size(terms, "terms")));
/** Find the fundamental Pell solution.
 * @customfunction PELL
 * @param n Unitless nonsquare u64 integer or digit text.
 * @returns Unitless row: x, y; large integers as digit text. */
export const pell = (n: Int): Cell[][] => spill(() => api().pell(u64(n, "n")));
/** Find the fundamental solution of x*x - n*y*y = -1.
 * @customfunction PELL_NEGATIVE
 * @param n Unitless nonsquare u64 integer or digit text.
 * @returns Unitless row: x, y; large integers as digit text. */
export const pell_negative = (n: Int): Cell[][] => spill(() => api().pellNegative(u64(n, "n")));
/** Expand a quadratic irrational.
 * @customfunction QUADRATIC_CF
 * @param p Unitless i64 integer or digit text, magnitude at most 2^20.
 * @param q Unitless nonzero i64 integer or digit text, magnitude at most 2^20; divides d - p*p.
 * @param d Unitless nonsquare u64 integer or digit text, at most 2^40.
 * @param terms Unitless output capacity, nonnegative integer.
 * @returns Unitless row: n, period, then terms; large integers as digit text. */
export const quadratic_cf = (p: Int, q: Int, d: Int, terms: number): Cell[][] =>
  spill(() => api().quadraticCf(i64(p, "p"), i64(q, "q"), u64(d, "d"), size(terms, "terms")));
/** Find a positive Pell solution by index.
 * @customfunction PELL_NTH
 * @param n Unitless nonsquare u64 integer or digit text.
 * @param k Unitless positive u32 integer index.
 * @returns Unitless row: x, y; large integers as digit text. */
export const pell_nth = (n: Int, k: number): Cell[][] =>
  spill(() => api().pellNth(u64(n, "n"), u32(k, "k")));
/** Find generalized Pell solution classes.
 * @customfunction PELL_GENERAL
 * @param n Unitless nonsquare u64 integer or digit text, at least 2.
 * @param c Unitless i64 integer or digit text, 0 < c*c < n.
 * @param out Unitless output pair capacity, nonnegative integer.
 * @returns Unitless row: count, then x and y of each pair; large integers as digit text. */
export const pell_general = (n: Int, c: Int, out: number): Cell[][] =>
  spill(() => api().pellGeneral(u64(n, "n"), i64(c, "c"), size(out, "out")));
/** Advance a generalized Pell solution.
 * @customfunction PELL_GENERAL_NEXT
 * @param n Unitless nonsquare u64 integer or digit text, at least 2.
 * @param x Unitless u64 solution coordinate or digit text.
 * @param y Unitless positive u64 solution coordinate or digit text.
 * @returns Unitless row: x, y; large integers as digit text. */
export const pell_general_next = (n: Int, x: Int, y: Int): Cell[][] =>
  spill(() => api().pellGeneralNext(u64(n, "n"), u64(x, "x"), u64(y, "y")));
/** Find the Farey neighbors of a reduced fraction.
 * @customfunction FAREY_NEIGHBORS
 * @param p Unitless i64 integer or digit text, magnitude at most 2^31; coprime to q.
 * @param q Unitless denominator, integer 1 through 2^31.
 * @param n Unitless order, integer q through 2^31.
 * @returns Unitless row: p1, q1, p2, q2; large integers as digit text. */
export const farey_neighbors = (p: Int, q: number, n: number): Cell[][] =>
  spill(() => api().fareyNeighbors(i64(p, "p"), u32(q, "q"), u32(n, "n")));
/** Find the simplest fraction strictly between ordered endpoints.
 * @customfunction SIMPLEST_BETWEEN
 * @param p1 Unitless reduced left numerator, i64 integer or digit text, magnitude at most 2^31.
 * @param q1 Unitless left denominator, integer 1 through 2^31.
 * @param p2 Unitless reduced right numerator, i64 integer or digit text, magnitude at most 2^31.
 * @param q2 Unitless right denominator, integer 1 through 2^31.
 * @returns Unitless row: p, q; large integers as digit text. */
export const simplest_between = (p1: Int, q1: number, p2: Int, q2: number): Cell[][] =>
  spill(() => api().simplestBetween(i64(p1, "p1"), u32(q1, "q1"), i64(p2, "p2"), u32(q2, "q2")));
/** Find the nearest fraction with bounded denominator.
 * @customfunction BEST_RATIONAL
 * @param x Unitless finite real, zero or 2^-30 <= magnitude < 2^30.
 * @param max_den Unitless denominator bound, integer 1 through 2^31.
 * @returns Unitless row: p, q; large integers as digit text. */
export const best_rational = (x: number, max_den: number): Cell[][] =>
  spill(() => api().bestRational(x, u32(max_den, "max_den")));
/** Find the smallest denominator within a tolerance.
 * @customfunction RATIONAL_WITHIN
 * @param x Unitless finite real, zero or 2^-30 <= magnitude < 2^30.
 * @param tol Unitless finite tolerance, 2^-30 through 2^30.
 * @returns Unitless row: p, q; large integers as digit text. */
export const rational_within = (x: number, tol: number): Cell[][] =>
  spill(() => api().rationalWithin(x, tol));
