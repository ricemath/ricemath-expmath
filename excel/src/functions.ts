import { call, cell, engine, integer } from "./engine.ts";
import { ExpmathError, STATUS } from "../../wasm/js/expmath.js";
import type { Result } from "../../wasm/js/expmath.js";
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
export function convergents(terms: Integer[][], p: number, q: number): Cell[][] {
  return call((): Cell[][] => {
    const values = integers(terms, "terms");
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
export function cf_value(terms: Integer[][]): number {
  return call((): number => engine().f64.cfValue(integers(terms, "terms")));
}
/**
 * Reduce a small integer lattice basis using LLL with delta = 3/4.
 * @customfunction LLL_REDUCE
 * @param basis Unitless integer range, row by row; 1 to 8 vectors, |entry| <= 2^20.
 * @param dim Unitless vector dimension, integer from 1 to 8; must divide the entry count.
 * @returns Unitless row: swaps, then reduced basis in row order; large integers as text.
 */
export function lll_reduce(basis: Integer[][], dim: number): Cell[][] {
  return call((): Cell[][] => {
    const result = engine().f64.lllReduce(integer(dim, "dim", 1, 8), integers(basis, "basis"));
    return [[result.swaps, ...result.basis.map(cell)]];
  });
}

type Integer = number | string;
function exact(value: Integer, name: string, unsigned = false): bigint {
  if (typeof value === "number" ? !Number.isInteger(value) : !/^-?\d+$/u.test(value))
    throw new ExpmathError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      "expected integer or digit text",
    );
  const result = BigInt(value);
  if (result < (unsigned ? 0n : -(1n << 63n)) || result >= 1n << (unsigned ? 64n : 63n))
    throw new ExpmathError(STATUS.INVALID_INPUT, "invalid_input", name, "outside 64-bit range");
  return result;
}
function integers(range: Integer[][], name: string): bigint[] {
  return range.flat().map((value: Integer): bigint => exact(value, name));
}
function count(value: number, name: string): number {
  return integer(value, name, 0, 16777216);
}
function series(f: number[][], out: number): number[] {
  integer(out, "out", 1, 32);
  if (f.flat().length < out)
    throw new ExpmathError(STATUS.INVALID_INPUT, "invalid_input", "f", "too few coefficients");
  return f.flat().slice(0, out);
}
function cells(value: unknown): Cell[] {
  if (typeof value === "bigint") return [cell(value)];
  if (typeof value === "number" || typeof value === "boolean" || typeof value === "string")
    return [value];
  if (Array.isArray(value)) return value.flatMap((v: unknown): Cell[] => cells(v));
  if (value && typeof value === "object") return Object.values(value).flatMap(cells);
  throw new Error("Unexpected wrapper result");
}
function row(value: Result): Cell[][] {
  return [cells(value)];
}
function column(value: Result): Cell[][] {
  return cells(value).map((v: Cell): Cell[] => [v]);
}

/** Compute row Hermite normal form.
 * @customfunction HERMITE_NORMAL_FORM
 * @param a Unitless i64 matrix, row by row; 1 through 8 rows and columns; magnitude <= 2^20.
 * @param cols Unitless column count, integer 1 through 8.
 * @returns Unitless row: rank, then matrix entries; large integers as digit text.
 */
export function hermite_normal_form(a: Integer[][], cols: number): Cell[][] {
  return call(() => row(engine().f64.hermiteNormalForm(count(cols, "cols"), integers(a, "a"))));
}

/** Compute Smith normal form.
 * @customfunction SMITH_NORMAL_FORM
 * @param a Unitless i64 matrix, row by row; 1 through 8 rows and columns; magnitude <= 2^20.
 * @param cols Unitless column count, integer 1 through 8.
 * @param diag Unitless diagonal capacity, integer at least min(rows, cols).
 * @returns Unitless row: rank, diagonal entries, then matrix entries; large integers as digit text.
 */
export function smith_normal_form(a: Integer[][], cols: number, diag: number): Cell[][] {
  return call(() =>
    row(engine().f64.smithNormalForm(count(cols, "cols"), count(diag, "diag"), integers(a, "a"))),
  );
}

/** Compute an integer kernel basis.
 * @customfunction INTEGER_KERNEL
 * @param a Unitless i64 matrix, row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20.
 * @param cols Unitless column count, integer 1 through 8.
 * @param kernel Unitless output capacity, integer at least cols * cols.
 * @returns Unitless row: rank, then kernel entries; large integers as digit text.
 */
export function integer_kernel(a: Integer[][], cols: number, kernel: number): Cell[][] {
  return call(() =>
    row(engine().f64.integerKernel(count(cols, "cols"), count(kernel, "kernel"), integers(a, "a"))),
  );
}

/** Solve an integer linear system.
 * @customfunction SOLVE_INTEGER
 * @param a Unitless i64 matrix, row by row; positive rows and cols with rows + cols <= 8; magnitude <= 2^20.
 * @param cols Unitless column count, integer 1 through 8.
 * @param b Unitless i64 right-hand side range, one entry per row, magnitude <= 2^20.
 * @param x Unitless solution capacity, integer at least cols.
 * @returns Unitless column of integer solution entries; large integers as digit text.
 */
export function solve_integer(a: Integer[][], cols: number, b: Integer[][], x: number): Cell[][] {
  return call(() =>
    column(
      engine().f64.solveInteger(
        count(cols, "cols"),
        b.flat().length,
        count(x, "x"),
        integers(a, "a"),
        integers(b, "b"),
      ),
    ),
  );
}

/** Build a Pade approximant from Taylor coefficients.
 * @customfunction PADE
 * @param c Unitless finite coefficients in increasing powers; at least num + den - 1.
 * @param num Unitless numerator capacity, positive integer.
 * @param den Unitless denominator capacity, positive integer.
 * @param work Unitless work capacity, integer at least den * (den - 1).
 * @returns Unitless row: numerator then denominator coefficients.
 */
export function pade(c: number[][], num: number, den: number, work: number): Cell[][] {
  return call(() =>
    row(engine().f64.pade(count(num, "num"), count(den, "den"), count(work, "work"), c.flat())),
  );
}

/** Evaluate a Pade approximant.
 * @customfunction PADE_EVAL
 * @param num Unitless nonempty finite coefficients, increasing powers.
 * @param den Unitless nonempty finite coefficients, increasing powers.
 * @param x Unitless finite evaluation point.
 * @returns Unitless double quotient.
 */
export function pade_eval(num: number[][], den: number[][], x: number): number {
  return call(() => engine().f64.padeEval(x, num.flat().length, num.flat(), den.flat()));
}

/** Compute Taylor coefficients of the reciprocal; f0 must be nonzero.
 * @customfunction SERIES_RECIPROCAL
 * @param f Unitless finite Taylor coefficients, at least out entries; unused entries are ignored.
 * @param out Unitless output capacity, integer 1 through 32.
 * @returns Unitless column of Taylor coefficients.
 */
export function series_reciprocal(f: number[][], out: number): Cell[][] {
  return call(() => column(engine().f64.seriesReciprocal(series(f, out))));
}

/** Compute Taylor coefficients of the exponential.
 * @customfunction SERIES_EXP
 * @param f Unitless finite Taylor coefficients, at least out entries; unused entries are ignored.
 * @param out Unitless output capacity, integer 1 through 32.
 * @returns Unitless column of Taylor coefficients.
 */
export function series_exp(f: number[][], out: number): Cell[][] {
  return call(() => column(engine().f64.seriesExp(series(f, out))));
}

/** Compute Taylor coefficients of the logarithm; f0 must be positive.
 * @customfunction SERIES_LOG
 * @param f Unitless finite Taylor coefficients, at least out entries; unused entries are ignored.
 * @param out Unitless output capacity, integer 1 through 32.
 * @returns Unitless column of Taylor coefficients.
 */
export function series_log(f: number[][], out: number): Cell[][] {
  return call(() => column(engine().f64.seriesLog(series(f, out))));
}

/** Find a candidate integer relation with PSLQ.
 * @customfunction PSLQ
 * @param x Unitless finite range of 2 through 8 entries.
 * @param max_coeff Unitless positive i64 integer or digit text.
 * @param max_iter Unitless iteration limit, u32 integer.
 * @param rel Unitless relation capacity, integer equal to x length.
 * @returns Unitless row: iterations, then relation coefficients; large integers as digit text.
 */
export function pslq(x: number[][], max_coeff: Integer, max_iter: number, rel: number): Cell[][] {
  return call((): Cell[][] => {
    integer(rel, "rel", x.flat().length, x.flat().length);
    return row(
      engine().f64.pslq(
        exact(max_coeff, "max_coeff"),
        integer(max_iter, "max_iter", 0, 4294967295),
        x.flat(),
      ),
    );
  });
}

/** Find a candidate integer polynomial.
 * @customfunction FIND_POLY
 * @param x Unitless finite real.
 * @param max_coeff Unitless positive i64 integer or digit text.
 * @param max_iter Unitless iteration limit, u32 integer.
 * @param coeffs Unitless coefficient capacity, integer 2 through 8.
 * @returns Unitless column of coefficients in increasing powers; large integers as digit text.
 */
export function find_poly(
  x: number,
  max_coeff: Integer,
  max_iter: number,
  coeffs: number,
): Cell[][] {
  return call(() =>
    column(
      engine().f64.findPoly(
        x,
        exact(max_coeff, "max_coeff"),
        integer(max_iter, "max_iter", 0, 4294967295),
        count(coeffs, "coeffs"),
      ),
    ),
  );
}

/** Find a candidate relation with supplied constants.
 * @customfunction IDENTIFY_LINEAR
 * @param x Unitless finite real.
 * @param basis Unitless finite range of 1 through 7 constants.
 * @param max_coeff Unitless positive i64 integer or digit text.
 * @param max_iter Unitless iteration limit, u32 integer.
 * @param coeffs Unitless output capacity, integer equal to basis length + 1.
 * @returns Unitless column: x coefficient, then basis coefficients; large integers as digit text.
 */
export function identify_linear(
  x: number,
  basis: number[][],
  max_coeff: Integer,
  max_iter: number,
  coeffs: number,
): Cell[][] {
  return call((): Cell[][] => {
    integer(coeffs, "coeffs", basis.flat().length + 1, basis.flat().length + 1);
    return column(
      engine().f64.identifyLinear(
        x,
        exact(max_coeff, "max_coeff"),
        integer(max_iter, "max_iter", 0, 4294967295),
        basis.flat(),
      ),
    );
  });
}

/** Expand a square root as a periodic continued fraction.
 * @customfunction SQRT_CF
 * @param n Unitless u64 integer or digit text, including squares and zero.
 * @param terms Unitless output capacity, nonnegative integer.
 * @returns Unitless row: a0, period, then terms; large integers as digit text.
 */
export function sqrt_cf(n: Integer, terms: number): Cell[][] {
  return call(() => row(engine().f64.sqrtCf(exact(n, "n", true), count(terms, "terms"))));
}

/** Find the fundamental Pell solution.
 * @customfunction PELL
 * @param n Unitless nonsquare u64 integer or digit text.
 * @returns Unitless row: x, y; large integers as digit text.
 */
export function pell(n: Integer): Cell[][] {
  return call(() => row(engine().f64.pell(exact(n, "n", true))));
}

/** Find the fundamental solution of x*x - n*y*y = -1.
 * @customfunction PELL_NEGATIVE
 * @param n Unitless nonsquare u64 integer or digit text.
 * @returns Unitless row: x, y; large integers as digit text.
 */
export function pell_negative(n: Integer): Cell[][] {
  return call(() => row(engine().f64.pellNegative(exact(n, "n", true))));
}

/** Expand a quadratic irrational.
 * @customfunction QUADRATIC_CF
 * @param p Unitless i64 integer or digit text, magnitude at most 2^20.
 * @param q Unitless nonzero i64 integer or digit text, magnitude at most 2^20; divides d - p*p.
 * @param d Unitless nonsquare u64 integer or digit text, at most 2^40.
 * @param terms Unitless output capacity, nonnegative integer.
 * @returns Unitless row: n, period, then terms; large integers as digit text.
 */
export function quadratic_cf(p: Integer, q: Integer, d: Integer, terms: number): Cell[][] {
  return call(() =>
    row(
      engine().f64.quadraticCf(
        exact(p, "p"),
        exact(q, "q"),
        exact(d, "d", true),
        count(terms, "terms"),
      ),
    ),
  );
}

/** Find a positive Pell solution by index.
 * @customfunction PELL_NTH
 * @param n Unitless nonsquare u64 integer or digit text.
 * @param k Unitless positive u32 integer index.
 * @returns Unitless row: x, y; large integers as digit text.
 */
export function pell_nth(n: Integer, k: number): Cell[][] {
  return call(() => row(engine().f64.pellNth(exact(n, "n", true), integer(k, "k", 0, 4294967295))));
}

/** Find generalized Pell solution classes.
 * @customfunction PELL_GENERAL
 * @param n Unitless nonsquare u64 integer or digit text, at least 2.
 * @param c Unitless i64 integer or digit text, 0 < c*c < n.
 * @param out Unitless output pair capacity, nonnegative integer.
 * @returns Unitless row: count, then x and y of each pair; large integers as digit text.
 */
export function pell_general(n: Integer, c: Integer, out: number): Cell[][] {
  return call(() =>
    row(engine().f64.pellGeneral(exact(n, "n", true), exact(c, "c"), count(out, "out"))),
  );
}

/** Advance a generalized Pell solution.
 * @customfunction PELL_GENERAL_NEXT
 * @param n Unitless nonsquare u64 integer or digit text, at least 2.
 * @param x Unitless u64 solution coordinate or digit text.
 * @param y Unitless positive u64 solution coordinate or digit text.
 * @returns Unitless row: x, y; large integers as digit text.
 */
export function pell_general_next(n: Integer, x: Integer, y: Integer): Cell[][] {
  return call(() =>
    row(
      engine().f64.pellGeneralNext(exact(n, "n", true), exact(x, "x", true), exact(y, "y", true)),
    ),
  );
}

/** Find the Farey neighbors of a reduced fraction.
 * @customfunction FAREY_NEIGHBORS
 * @param p Unitless i64 integer or digit text, magnitude at most 2^31; coprime to q.
 * @param q Unitless denominator, integer 1 through 2^31.
 * @param n Unitless order, integer q through 2^31.
 * @returns Unitless row: p1, q1, p2, q2; large integers as digit text.
 */
export function farey_neighbors(p: Integer, q: number, n: number): Cell[][] {
  return call(() =>
    row(
      engine().f64.fareyNeighbors(
        exact(p, "p"),
        integer(q, "q", 0, 4294967295),
        integer(n, "n", 0, 4294967295),
      ),
    ),
  );
}

/** Find the simplest fraction strictly between ordered endpoints.
 * @customfunction SIMPLEST_BETWEEN
 * @param p1 Unitless reduced left numerator, i64 integer or digit text, magnitude at most 2^31.
 * @param q1 Unitless left denominator, integer 1 through 2^31.
 * @param p2 Unitless reduced right numerator, i64 integer or digit text, magnitude at most 2^31.
 * @param q2 Unitless right denominator, integer 1 through 2^31.
 * @returns Unitless row: p, q; large integers as digit text.
 */
export function simplest_between(p1: Integer, q1: number, p2: Integer, q2: number): Cell[][] {
  return call(() =>
    row(
      engine().f64.simplestBetween(
        exact(p1, "p1"),
        integer(q1, "q1", 0, 4294967295),
        exact(p2, "p2"),
        integer(q2, "q2", 0, 4294967295),
      ),
    ),
  );
}

/** Find the nearest fraction with bounded denominator.
 * @customfunction BEST_RATIONAL
 * @param x Unitless finite real, zero or 2^-30 <= magnitude < 2^30.
 * @param max_den Unitless denominator bound, integer 1 through 2^31.
 * @returns Unitless row: p, q; large integers as digit text.
 */
export function best_rational(x: number, max_den: number): Cell[][] {
  return call(() => row(engine().f64.bestRational(x, integer(max_den, "max_den", 0, 4294967295))));
}

/** Find the smallest denominator within a tolerance.
 * @customfunction RATIONAL_WITHIN
 * @param x Unitless finite real, zero or 2^-30 <= magnitude < 2^30.
 * @param tol Unitless finite tolerance, 2^-30 through 2^30.
 * @returns Unitless row: p, q; large integers as digit text.
 */
export function rational_within(x: number, tol: number): Cell[][] {
  return call(() => row(engine().f64.rationalWithin(x, tol)));
}
