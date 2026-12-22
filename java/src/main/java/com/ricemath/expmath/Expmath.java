package com.ricemath.expmath;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Number puzzles through the C library. Each invocation owns a confined arena.
 * Mutable array arguments receive native writes, including partial writes on error.
 * Unsigned 64-bit integers use the bit pattern of a Java long.
 */
public final class Expmath {
    private Expmath() {}
    /** Result copied from native outputs.
     * @param n n result
     * @param complete complete result
     */
    public record Terms(long n, boolean complete) {}

    /** Result copied from native outputs.
     * @param p p result
     * @param q q result
     */
    public record Rational(long p, long q) {}

    /** Result copied from native outputs.
     * @param a0 a0 result
     * @param period period result
     */
    public record SquareRoot(long a0, long period) {}

    /** Result copied from native outputs.
     * @param x x result
     * @param y y result
     */
    public record Pell(long x, long y) {}

    /** Result copied from native outputs.
     * @param k k result
     * @param period period result
     */
    public record Quadratic(long k, long period) {}

    /** Result copied from native outputs.
     * @param leftNum leftNum result
     * @param leftDen leftDen result
     * @param rightNum rightNum result
     * @param rightDen rightDen result
     */
    public record Neighbors(long leftNum, long leftDen, long rightNum, long rightDen) {}

    /** Result copied from native outputs.
     * @param hi hi result
     * @param lo lo result
     */
    public record DoubleDouble(double hi, double lo) {}

    /** Call {@code rm_expmath_constant}.
     * @param c c input
     * @return copied double result
     * @throws ExpmathException if the C library rejects the call
     */
    public static double constant(int c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code = Native.call("rm_expmath_constant", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, outNative, detail);
            Native.check(code, detail);
            return outNative.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_expmath_constant_f32}.
     * @param c c input
     * @return copied float result
     * @throws ExpmathException if the C library rejects the call
     */
    public static float constantF32(int c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code = Native.call("rm_expmath_constant_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, outNative, detail);
            Native.check(code, detail);
            return outNative.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_expmath_constant_dd}.
     * @param c c input
     * @return copied DoubleDouble result
     * @throws ExpmathException if the C library rejects the call
     */
    public static DoubleDouble constantDd(int c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outHiNative = arena.allocate(ValueLayout.JAVA_DOUBLE);
            MemorySegment outLoNative = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code = Native.call("rm_expmath_constant_dd", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, outHiNative, outLoNative, detail);
            Native.check(code, detail);
            return new DoubleDouble(outHiNative.get(ValueLayout.JAVA_DOUBLE, 0), outLoNative.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }

    /** Call {@code rm_expmath_cf_terms}.
     * @param x x input
     * @param terms terms buffer
     * @return copied Terms result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Terms cfTerms(double x, long[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment termsNative = Native.array(arena, terms);
            MemorySegment outNNative = arena.allocate(Native.SIZE);
            MemorySegment outCompleteNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_cf_terms", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, x, termsNative, Native.size(terms.length), outNNative, outCompleteNative, detail);
            Native.copy(termsNative, terms);
            Native.check(code, detail);
            return new Terms(Native.readSize(outNNative), (outCompleteNative.get(ValueLayout.JAVA_INT, 0) != 0));
        }
    }

    /** Call {@code rm_expmath_cf_terms_f32}.
     * @param x x input
     * @param terms terms buffer
     * @return copied Terms result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Terms cfTerms(float x, long[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment termsNative = Native.array(arena, terms);
            MemorySegment outNNative = arena.allocate(Native.SIZE);
            MemorySegment outCompleteNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_cf_terms_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, x, termsNative, Native.size(terms.length), outNNative, outCompleteNative, detail);
            Native.copy(termsNative, terms);
            Native.check(code, detail);
            return new Terms(Native.readSize(outNNative), (outCompleteNative.get(ValueLayout.JAVA_INT, 0) != 0));
        }
    }

    /** Call {@code rm_expmath_convergents}.
     * @param terms terms buffer
     * @param p p buffer
     * @param q q buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void convergents(long[] terms, long[] p, long[] q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment termsNative = Native.array(arena, terms);
            MemorySegment pNative = Native.array(arena, p);
            MemorySegment qNative = Native.array(arena, q);
            int code = Native.call("rm_expmath_convergents", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, termsNative, Native.size(terms.length), pNative, Native.size(p.length), qNative, Native.size(q.length), detail);
            Native.copy(pNative, p);
            Native.copy(qNative, q);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_cf_value}.
     * @param terms terms buffer
     * @return copied double result
     * @throws ExpmathException if the C library rejects the call
     */
    public static double cfValue(long[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment termsNative = Native.array(arena, terms);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code = Native.call("rm_expmath_cf_value", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, termsNative, Native.size(terms.length), outNative, detail);
            Native.check(code, detail);
            return outNative.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_expmath_cf_value_f32}.
     * @param terms terms buffer
     * @return copied float result
     * @throws ExpmathException if the C library rejects the call
     */
    public static float cfValueF32(long[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment termsNative = Native.array(arena, terms);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code = Native.call("rm_expmath_cf_value_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, termsNative, Native.size(terms.length), outNative, detail);
            Native.check(code, detail);
            return outNative.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_expmath_best_rational}.
     * @param x x input
     * @param maxDen maxDen input
     * @return copied Rational result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Rational bestRational(double x, long maxDen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outPNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outQNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_best_rational", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, x, Native.u32(maxDen), outPNative, outQNative, detail);
            Native.check(code, detail);
            return new Rational(outPNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(outQNative.get(ValueLayout.JAVA_INT, 0)));
        }
    }

    /** Call {@code rm_expmath_best_rational_f32}.
     * @param x x input
     * @param maxDen maxDen input
     * @return copied Rational result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Rational bestRational(float x, long maxDen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outPNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outQNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_best_rational_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, x, Native.u32(maxDen), outPNative, outQNative, detail);
            Native.check(code, detail);
            return new Rational(outPNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(outQNative.get(ValueLayout.JAVA_INT, 0)));
        }
    }

    /** Call {@code rm_expmath_rational_within}.
     * @param x x input
     * @param tol tol input
     * @return copied Rational result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Rational rationalWithin(double x, double tol) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outPNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outQNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_rational_within", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, x, tol, outPNative, outQNative, detail);
            Native.check(code, detail);
            return new Rational(outPNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(outQNative.get(ValueLayout.JAVA_INT, 0)));
        }
    }

    /** Call {@code rm_expmath_rational_within_f32}.
     * @param x x input
     * @param tol tol input
     * @return copied Rational result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Rational rationalWithin(float x, float tol) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outPNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outQNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_rational_within_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, x, tol, outPNative, outQNative, detail);
            Native.check(code, detail);
            return new Rational(outPNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(outQNative.get(ValueLayout.JAVA_INT, 0)));
        }
    }

    /** Call {@code rm_expmath_sqrt_cf}.
     * @param n n input
     * @param terms terms buffer
     * @return copied SquareRoot result
     * @throws ExpmathException if the C library rejects the call
     */
    public static SquareRoot sqrtCf(long n, long[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment termsNative = Native.array(arena, terms);
            MemorySegment outA0Native = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outPeriodNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_sqrt_cf", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, termsNative, Native.size(terms.length), outA0Native, outPeriodNative, detail);
            Native.copy(termsNative, terms);
            Native.check(code, detail);
            return new SquareRoot(outA0Native.get(ValueLayout.JAVA_LONG, 0), Native.readSize(outPeriodNative));
        }
    }

    /** Call {@code rm_expmath_pell}.
     * @param n n input
     * @return copied Pell result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Pell pell(long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outXNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outYNative = arena.allocate(ValueLayout.JAVA_LONG);
            int code = Native.call("rm_expmath_pell", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, outXNative, outYNative, detail);
            Native.check(code, detail);
            return new Pell(outXNative.get(ValueLayout.JAVA_LONG, 0), outYNative.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /** Call {@code rm_expmath_pade}.
     * @param c c buffer
     * @param num num buffer
     * @param den den buffer
     * @param work work buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void pade(double[] c, double[] num, double[] den, double[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment cNative = Native.array(arena, c);
            MemorySegment numNative = Native.array(arena, num);
            MemorySegment denNative = Native.array(arena, den);
            MemorySegment workNative = Native.array(arena, work);
            int code = Native.call("rm_expmath_pade", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, cNative, Native.size(c.length), numNative, Native.size(num.length), denNative, Native.size(den.length), workNative, Native.size(work.length), detail);
            Native.copy(numNative, num);
            Native.copy(denNative, den);
            Native.copy(workNative, work);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_pade_f32}.
     * @param c c buffer
     * @param num num buffer
     * @param den den buffer
     * @param work work buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void pade(float[] c, float[] num, float[] den, float[] work) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment cNative = Native.array(arena, c);
            MemorySegment numNative = Native.array(arena, num);
            MemorySegment denNative = Native.array(arena, den);
            MemorySegment workNative = Native.array(arena, work);
            int code = Native.call("rm_expmath_pade_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, cNative, Native.size(c.length), numNative, Native.size(num.length), denNative, Native.size(den.length), workNative, Native.size(work.length), detail);
            Native.copy(numNative, num);
            Native.copy(denNative, den);
            Native.copy(workNative, work);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_pade_eval}.
     * @param num num buffer
     * @param den den buffer
     * @param x x input
     * @return copied double result
     * @throws ExpmathException if the C library rejects the call
     */
    public static double padeEval(double[] num, double[] den, double x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment numNative = Native.array(arena, num);
            MemorySegment denNative = Native.array(arena, den);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int code = Native.call("rm_expmath_pade_eval", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, numNative, Native.size(num.length), denNative, Native.size(den.length), x, outNative, detail);
            Native.check(code, detail);
            return outNative.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_expmath_pade_eval_f32}.
     * @param num num buffer
     * @param den den buffer
     * @param x x input
     * @return copied float result
     * @throws ExpmathException if the C library rejects the call
     */
    public static float padeEval(float[] num, float[] den, float x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment numNative = Native.array(arena, num);
            MemorySegment denNative = Native.array(arena, den);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_FLOAT);
            int code = Native.call("rm_expmath_pade_eval_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, numNative, Native.size(num.length), denNative, Native.size(den.length), x, outNative, detail);
            Native.check(code, detail);
            return outNative.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_expmath_pslq}.
     * @param x x buffer
     * @param maxCoeff maxCoeff input
     * @param maxIter maxIter input
     * @param rel rel buffer
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long pslq(double[] x, long maxCoeff, long maxIter, long[] rel) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment xNative = Native.array(arena, x);
            MemorySegment relNative = Native.array(arena, rel);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_pslq", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, xNative, Native.size(x.length), maxCoeff, Native.u32(maxIter), relNative, Native.size(rel.length), outNative, detail);
            Native.copy(relNative, rel);
            Native.check(code, detail);
            return Integer.toUnsignedLong(outNative.get(ValueLayout.JAVA_INT, 0));
        }
    }

    /** Call {@code rm_expmath_pslq_f32}.
     * @param x x buffer
     * @param maxCoeff maxCoeff input
     * @param maxIter maxIter input
     * @param rel rel buffer
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long pslq(float[] x, long maxCoeff, long maxIter, long[] rel) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment xNative = Native.array(arena, x);
            MemorySegment relNative = Native.array(arena, rel);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_pslq_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, xNative, Native.size(x.length), maxCoeff, Native.u32(maxIter), relNative, Native.size(rel.length), outNative, detail);
            Native.copy(relNative, rel);
            Native.check(code, detail);
            return Integer.toUnsignedLong(outNative.get(ValueLayout.JAVA_INT, 0));
        }
    }

    /** Call {@code rm_expmath_lll_reduce}.
     * @param basis basis buffer
     * @param dim dim input
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long lllReduce(long[] basis, long dim) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment basisNative = Native.array(arena, basis);
            MemorySegment outNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_lll_reduce", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, basisNative, Native.size(basis.length), Native.size(dim), outNative, detail);
            Native.copy(basisNative, basis);
            Native.check(code, detail);
            return Integer.toUnsignedLong(outNative.get(ValueLayout.JAVA_INT, 0));
        }
    }

    /** Call {@code rm_expmath_find_poly}.
     * @param x x input
     * @param maxCoeff maxCoeff input
     * @param maxIter maxIter input
     * @param coeffs coeffs buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void findPoly(double x, long maxCoeff, long maxIter, long[] coeffs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment coeffsNative = Native.array(arena, coeffs);
            int code = Native.call("rm_expmath_find_poly", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, x, maxCoeff, Native.u32(maxIter), coeffsNative, Native.size(coeffs.length), detail);
            Native.copy(coeffsNative, coeffs);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_find_poly_f32}.
     * @param x x input
     * @param maxCoeff maxCoeff input
     * @param maxIter maxIter input
     * @param coeffs coeffs buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void findPoly(float x, long maxCoeff, long maxIter, long[] coeffs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment coeffsNative = Native.array(arena, coeffs);
            int code = Native.call("rm_expmath_find_poly_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, x, maxCoeff, Native.u32(maxIter), coeffsNative, Native.size(coeffs.length), detail);
            Native.copy(coeffsNative, coeffs);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_identify_linear}.
     * @param x x input
     * @param basis basis buffer
     * @param maxCoeff maxCoeff input
     * @param maxIter maxIter input
     * @param coeffs coeffs buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void identifyLinear(double x, double[] basis, long maxCoeff, long maxIter, long[] coeffs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment basisNative = Native.array(arena, basis);
            MemorySegment coeffsNative = Native.array(arena, coeffs);
            int code = Native.call("rm_expmath_identify_linear", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, x, basisNative, Native.size(basis.length), maxCoeff, Native.u32(maxIter), coeffsNative, Native.size(coeffs.length), detail);
            Native.copy(coeffsNative, coeffs);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_identify_linear_f32}.
     * @param x x input
     * @param basis basis buffer
     * @param maxCoeff maxCoeff input
     * @param maxIter maxIter input
     * @param coeffs coeffs buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void identifyLinear(float x, float[] basis, long maxCoeff, long maxIter, long[] coeffs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment basisNative = Native.array(arena, basis);
            MemorySegment coeffsNative = Native.array(arena, coeffs);
            int code = Native.call("rm_expmath_identify_linear_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, x, basisNative, Native.size(basis.length), maxCoeff, Native.u32(maxIter), coeffsNative, Native.size(coeffs.length), detail);
            Native.copy(coeffsNative, coeffs);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_series_reciprocal}.
     * @param f f buffer
     * @param out out buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void seriesReciprocal(double[] f, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment fNative = Native.array(arena, f);
            MemorySegment outNative = Native.array(arena, out);
            int code = Native.call("rm_expmath_series_reciprocal", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, fNative, Native.size(f.length), outNative, Native.size(out.length), detail);
            Native.copy(outNative, out);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_series_reciprocal_f32}.
     * @param f f buffer
     * @param out out buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void seriesReciprocal(float[] f, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment fNative = Native.array(arena, f);
            MemorySegment outNative = Native.array(arena, out);
            int code = Native.call("rm_expmath_series_reciprocal_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, fNative, Native.size(f.length), outNative, Native.size(out.length), detail);
            Native.copy(outNative, out);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_series_exp}.
     * @param f f buffer
     * @param out out buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void seriesExp(double[] f, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment fNative = Native.array(arena, f);
            MemorySegment outNative = Native.array(arena, out);
            int code = Native.call("rm_expmath_series_exp", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, fNative, Native.size(f.length), outNative, Native.size(out.length), detail);
            Native.copy(outNative, out);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_series_exp_f32}.
     * @param f f buffer
     * @param out out buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void seriesExp(float[] f, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment fNative = Native.array(arena, f);
            MemorySegment outNative = Native.array(arena, out);
            int code = Native.call("rm_expmath_series_exp_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, fNative, Native.size(f.length), outNative, Native.size(out.length), detail);
            Native.copy(outNative, out);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_series_log}.
     * @param f f buffer
     * @param out out buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void seriesLog(double[] f, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment fNative = Native.array(arena, f);
            MemorySegment outNative = Native.array(arena, out);
            int code = Native.call("rm_expmath_series_log", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, fNative, Native.size(f.length), outNative, Native.size(out.length), detail);
            Native.copy(outNative, out);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_series_log_f32}.
     * @param f f buffer
     * @param out out buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void seriesLog(float[] f, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment fNative = Native.array(arena, f);
            MemorySegment outNative = Native.array(arena, out);
            int code = Native.call("rm_expmath_series_log_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, fNative, Native.size(f.length), outNative, Native.size(out.length), detail);
            Native.copy(outNative, out);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_hermite_normal_form}.
     * @param a a buffer
     * @param cols cols input
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long hermiteNormalForm(long[] a, long cols) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment aNative = Native.array(arena, a);
            MemorySegment outNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_hermite_normal_form", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, aNative, Native.size(a.length), Native.size(cols), outNative, detail);
            Native.copy(aNative, a);
            Native.check(code, detail);
            return Native.readSize(outNative);
        }
    }

    /** Call {@code rm_expmath_hermite_normal_form_f32}.
     * @param a a buffer
     * @param cols cols input
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long hermiteNormalFormF32(long[] a, long cols) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment aNative = Native.array(arena, a);
            MemorySegment outNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_hermite_normal_form_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, aNative, Native.size(a.length), Native.size(cols), outNative, detail);
            Native.copy(aNative, a);
            Native.check(code, detail);
            return Native.readSize(outNative);
        }
    }

    /** Call {@code rm_expmath_smith_normal_form}.
     * @param a a buffer
     * @param cols cols input
     * @param diag diag buffer
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long smithNormalForm(long[] a, long cols, long[] diag) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment aNative = Native.array(arena, a);
            MemorySegment diagNative = Native.array(arena, diag);
            MemorySegment outNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_smith_normal_form", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, aNative, Native.size(a.length), Native.size(cols), diagNative, Native.size(diag.length), outNative, detail);
            Native.copy(aNative, a);
            Native.copy(diagNative, diag);
            Native.check(code, detail);
            return Native.readSize(outNative);
        }
    }

    /** Call {@code rm_expmath_smith_normal_form_f32}.
     * @param a a buffer
     * @param cols cols input
     * @param diag diag buffer
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long smithNormalFormF32(long[] a, long cols, long[] diag) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment aNative = Native.array(arena, a);
            MemorySegment diagNative = Native.array(arena, diag);
            MemorySegment outNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_smith_normal_form_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, aNative, Native.size(a.length), Native.size(cols), diagNative, Native.size(diag.length), outNative, detail);
            Native.copy(aNative, a);
            Native.copy(diagNative, diag);
            Native.check(code, detail);
            return Native.readSize(outNative);
        }
    }

    /** Call {@code rm_expmath_integer_kernel}.
     * @param a a buffer
     * @param cols cols input
     * @param kernel kernel buffer
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long integerKernel(long[] a, long cols, long[] kernel) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment aNative = Native.array(arena, a);
            MemorySegment kernelNative = Native.array(arena, kernel);
            MemorySegment outNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_integer_kernel", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, aNative, Native.size(a.length), Native.size(cols), kernelNative, Native.size(kernel.length), outNative, detail);
            Native.copy(kernelNative, kernel);
            Native.check(code, detail);
            return Native.readSize(outNative);
        }
    }

    /** Call {@code rm_expmath_integer_kernel_f32}.
     * @param a a buffer
     * @param cols cols input
     * @param kernel kernel buffer
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long integerKernelF32(long[] a, long cols, long[] kernel) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment aNative = Native.array(arena, a);
            MemorySegment kernelNative = Native.array(arena, kernel);
            MemorySegment outNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_integer_kernel_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, aNative, Native.size(a.length), Native.size(cols), kernelNative, Native.size(kernel.length), outNative, detail);
            Native.copy(kernelNative, kernel);
            Native.check(code, detail);
            return Native.readSize(outNative);
        }
    }

    /** Call {@code rm_expmath_solve_integer}.
     * @param a a buffer
     * @param cols cols input
     * @param b b buffer
     * @param x x buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void solveInteger(long[] a, long cols, long[] b, long[] x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment aNative = Native.array(arena, a);
            MemorySegment bNative = Native.array(arena, b);
            MemorySegment xNative = Native.array(arena, x);
            int code = Native.call("rm_expmath_solve_integer", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, aNative, Native.size(a.length), Native.size(cols), bNative, Native.size(b.length), xNative, Native.size(x.length), detail);
            Native.copy(xNative, x);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_solve_integer_f32}.
     * @param a a buffer
     * @param cols cols input
     * @param b b buffer
     * @param x x buffer
     * @throws ExpmathException if the C library rejects the call
     */
    public static void solveIntegerF32(long[] a, long cols, long[] b, long[] x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment aNative = Native.array(arena, a);
            MemorySegment bNative = Native.array(arena, b);
            MemorySegment xNative = Native.array(arena, x);
            int code = Native.call("rm_expmath_solve_integer_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS}, aNative, Native.size(a.length), Native.size(cols), bNative, Native.size(b.length), xNative, Native.size(x.length), detail);
            Native.copy(xNative, x);
            Native.check(code, detail);
        }
    }

    /** Call {@code rm_expmath_pell_negative}.
     * @param n n input
     * @return copied Pell result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Pell pellNegative(long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outXNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outYNative = arena.allocate(ValueLayout.JAVA_LONG);
            int code = Native.call("rm_expmath_pell_negative", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, outXNative, outYNative, detail);
            Native.check(code, detail);
            return new Pell(outXNative.get(ValueLayout.JAVA_LONG, 0), outYNative.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /** Call {@code rm_expmath_pell_negative_f32}.
     * @param n n input
     * @return copied Pell result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Pell pellNegativeF32(long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outXNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outYNative = arena.allocate(ValueLayout.JAVA_LONG);
            int code = Native.call("rm_expmath_pell_negative_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, outXNative, outYNative, detail);
            Native.check(code, detail);
            return new Pell(outXNative.get(ValueLayout.JAVA_LONG, 0), outYNative.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /** Call {@code rm_expmath_pell_nth}.
     * @param n n input
     * @param k k input
     * @return copied Pell result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Pell pellNth(long n, long k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outXNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outYNative = arena.allocate(ValueLayout.JAVA_LONG);
            int code = Native.call("rm_expmath_pell_nth", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, Native.u32(k), outXNative, outYNative, detail);
            Native.check(code, detail);
            return new Pell(outXNative.get(ValueLayout.JAVA_LONG, 0), outYNative.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /** Call {@code rm_expmath_pell_nth_f32}.
     * @param n n input
     * @param k k input
     * @return copied Pell result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Pell pellNthF32(long n, long k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outXNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outYNative = arena.allocate(ValueLayout.JAVA_LONG);
            int code = Native.call("rm_expmath_pell_nth_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, Native.u32(k), outXNative, outYNative, detail);
            Native.check(code, detail);
            return new Pell(outXNative.get(ValueLayout.JAVA_LONG, 0), outYNative.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /** Call {@code rm_expmath_pell_general_next}.
     * @param n n input
     * @param x x input
     * @param y y input
     * @return copied Pell result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Pell pellGeneralNext(long n, long x, long y) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outXNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outYNative = arena.allocate(ValueLayout.JAVA_LONG);
            int code = Native.call("rm_expmath_pell_general_next", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, x, y, outXNative, outYNative, detail);
            Native.check(code, detail);
            return new Pell(outXNative.get(ValueLayout.JAVA_LONG, 0), outYNative.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /** Call {@code rm_expmath_pell_general_next_f32}.
     * @param n n input
     * @param x x input
     * @param y y input
     * @return copied Pell result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Pell pellGeneralNextF32(long n, long x, long y) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outXNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outYNative = arena.allocate(ValueLayout.JAVA_LONG);
            int code = Native.call("rm_expmath_pell_general_next_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, x, y, outXNative, outYNative, detail);
            Native.check(code, detail);
            return new Pell(outXNative.get(ValueLayout.JAVA_LONG, 0), outYNative.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /** Call {@code rm_expmath_simplest_between}.
     * @param p1 p1 input
     * @param q1 q1 input
     * @param p2 p2 input
     * @param q2 q2 input
     * @return copied Rational result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Rational simplestBetween(long p1, long q1, long p2, long q2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outPNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outQNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_simplest_between", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, p1, Native.u32(q1), p2, Native.u32(q2), outPNative, outQNative, detail);
            Native.check(code, detail);
            return new Rational(outPNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(outQNative.get(ValueLayout.JAVA_INT, 0)));
        }
    }

    /** Call {@code rm_expmath_simplest_between_f32}.
     * @param p1 p1 input
     * @param q1 q1 input
     * @param p2 p2 input
     * @param q2 q2 input
     * @return copied Rational result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Rational simplestBetweenF32(long p1, long q1, long p2, long q2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outPNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment outQNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_simplest_between_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, p1, Native.u32(q1), p2, Native.u32(q2), outPNative, outQNative, detail);
            Native.check(code, detail);
            return new Rational(outPNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(outQNative.get(ValueLayout.JAVA_INT, 0)));
        }
    }

    /** Call {@code rm_expmath_farey_neighbors}.
     * @param p p input
     * @param q q input
     * @param n n input
     * @return copied Neighbors result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Neighbors fareyNeighbors(long p, long q, long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment leftNumNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment leftDenNative = arena.allocate(ValueLayout.JAVA_INT);
            MemorySegment rightNumNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment rightDenNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_farey_neighbors", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, p, Native.u32(q), Native.u32(n), leftNumNative, leftDenNative, rightNumNative, rightDenNative, detail);
            Native.check(code, detail);
            return new Neighbors(leftNumNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(leftDenNative.get(ValueLayout.JAVA_INT, 0)), rightNumNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(rightDenNative.get(ValueLayout.JAVA_INT, 0)));
        }
    }

    /** Call {@code rm_expmath_farey_neighbors_f32}.
     * @param p p input
     * @param q q input
     * @param n n input
     * @return copied Neighbors result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Neighbors fareyNeighborsF32(long p, long q, long n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment leftNumNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment leftDenNative = arena.allocate(ValueLayout.JAVA_INT);
            MemorySegment rightNumNative = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment rightDenNative = arena.allocate(ValueLayout.JAVA_INT);
            int code = Native.call("rm_expmath_farey_neighbors_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, p, Native.u32(q), Native.u32(n), leftNumNative, leftDenNative, rightNumNative, rightDenNative, detail);
            Native.check(code, detail);
            return new Neighbors(leftNumNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(leftDenNative.get(ValueLayout.JAVA_INT, 0)), rightNumNative.get(ValueLayout.JAVA_LONG, 0), Integer.toUnsignedLong(rightDenNative.get(ValueLayout.JAVA_INT, 0)));
        }
    }

    /** Call {@code rm_expmath_quadratic_cf}.
     * @param p p input
     * @param q q input
     * @param d d input
     * @param terms terms buffer
     * @return copied Quadratic result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Quadratic quadraticCf(long p, long q, long d, long[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment termsNative = Native.array(arena, terms);
            MemorySegment outKNative = arena.allocate(Native.SIZE);
            MemorySegment outPeriodNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_quadratic_cf", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, p, q, d, termsNative, Native.size(terms.length), outKNative, outPeriodNative, detail);
            Native.copy(termsNative, terms);
            Native.check(code, detail);
            return new Quadratic(Native.readSize(outKNative), Native.readSize(outPeriodNative));
        }
    }

    /** Call {@code rm_expmath_quadratic_cf_f32}.
     * @param p p input
     * @param q q input
     * @param d d input
     * @param terms terms buffer
     * @return copied Quadratic result
     * @throws ExpmathException if the C library rejects the call
     */
    public static Quadratic quadraticCfF32(long p, long q, long d, long[] terms) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment termsNative = Native.array(arena, terms);
            MemorySegment outKNative = arena.allocate(Native.SIZE);
            MemorySegment outPeriodNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_quadratic_cf_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, p, q, d, termsNative, Native.size(terms.length), outKNative, outPeriodNative, detail);
            Native.copy(termsNative, terms);
            Native.check(code, detail);
            return new Quadratic(Native.readSize(outKNative), Native.readSize(outPeriodNative));
        }
    }

    /** Call {@code rm_expmath_pell_general}.
     * @param n n input
     * @param c c input
     * @param out out buffer
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long pellGeneral(long n, long c, long[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outNative = Native.array(arena, out);
            MemorySegment outCountNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_pell_general", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, c, outNative, Native.size(Native.pairCount(out)), outCountNative, detail);
            Native.copy(outNative, out);
            Native.check(code, detail);
            return Native.readSize(outCountNative);
        }
    }

    /** Call {@code rm_expmath_pell_general_f32}.
     * @param n n input
     * @param c c input
     * @param out out buffer
     * @return copied long result
     * @throws ExpmathException if the C library rejects the call
     */
    public static long pellGeneralF32(long n, long c, long[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            MemorySegment outNative = Native.array(arena, out);
            MemorySegment outCountNative = arena.allocate(Native.SIZE);
            int code = Native.call("rm_expmath_pell_general_f32", new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, n, c, outNative, Native.size(Native.pairCount(out)), outCountNative, detail);
            Native.copy(outNative, out);
            Native.check(code, detail);
            return Native.readSize(outCountNative);
        }
    }

    /** Decode a C error code.
     * @param code encoded C error
     * @return error kind
     */
    public static ExpmathException.Kind errorKind(int code) { return Native.kind(code); }
    /** Decode a C error name.
     * @param code encoded C error
     * @return error kind name
     */
    public static String errorKindName(int code) { return Native.kindName(code); }
    /** Get the native library version.
     * @return native library version
     */
    public static String version() { return Native.version(); }
}
