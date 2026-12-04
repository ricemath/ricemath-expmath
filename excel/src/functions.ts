import { call, cell, engine, integer, integers } from "./engine.ts";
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
 * @param terms Unitless i64 integer range, nonempty; entries after the first >= 1, row by row.
 * @param p Unitless numerator output length, integer equal to the number of terms.
 * @param q Unitless denominator output length, integer equal to the number of terms.
 * @returns Unitless row: p numerators then q denominators; large integers as digit text.
 */
export function convergents(terms: number[][], p: number, q: number): Cell[][] {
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
 * @param terms Unitless i64 integer range, nonempty; entries after the first >= 1, row by row.
 * @returns Unitless double value of the continued fraction.
 */
export function cf_value(terms: number[][]): number {
  return call((): number => engine().f64.cfValue(integers(terms, "terms")));
}
/**
 * Reduce a small integer lattice basis using LLL with delta = 3/4.
 * @customfunction LLL_REDUCE
 * @param basis Unitless integer range, row by row; 1 to 8 vectors, |entry| <= 2^20.
 * @param dim Unitless vector dimension, integer from 1 to 8; must divide the entry count.
 * @returns Unitless row: swaps, then reduced basis in row order; large integers as text.
 */
export function lll_reduce(basis: number[][], dim: number): Cell[][] {
  return call((): Cell[][] => {
    const result = engine().f64.lllReduce(integer(dim, "dim", 1, 8), integers(basis, "basis"));
    return [[result.swaps, ...result.basis.map(cell)]];
  });
}
