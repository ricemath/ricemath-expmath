package com.ricemath.expmath.kotlin

import com.ricemath.expmath.Expmath as J
import com.ricemath.expmath.ExpmathException

/** A continued fraction expansion: [n] terms were written; [complete] is true when the list held all of them. */
data class Terms(val n: Long, val complete: Boolean)

/** A fraction [p] / [q]. */
data class Rational(val p: Long, val q: Long)

/** The first term [a0] of a square root expansion and the length [period] of its repeating part. */
data class SquareRoot(val a0: Long, val period: Long)

/** A solution ([x], [y]) of a Pell equation. */
data class Pell(val x: Long, val y: Long)

/** The prefix length [k] and the repeating length [period] of a quadratic continued fraction. */
data class Quadratic(val k: Long, val period: Long)

/** The two Farey neighbours: left fraction [leftNum] / [leftDen] and right fraction [rightNum] / [rightDen]. */
data class Neighbors(val leftNum: Long, val leftDen: Long, val rightNum: Long, val rightDen: Long)

/** A number with about twice the digits of a double: the value is [hi] + [lo]. */
data class DoubleDouble(val hi: Double, val lo: Double)

/** The known constants. The [code] is the number of the C header. */
enum class Constant(val code: Int) {
    Pi(0), E(1), Ln2(2), Ln10(3), Sqrt2(4), Sqrt3(5), GoldenRatio(6),
    EulerGamma(7), Catalan(8), Zeta3(9), Khinchin(10), Glaisher(11)
}

private fun r(v: J.Rational) = Rational(v.p(), v.q())
private fun p(v: J.Pell) = Pell(v.x(), v.y())
private fun nb(v: J.Neighbors) = Neighbors(v.leftNum(), v.leftDen(), v.rightNum(), v.rightDen())

/**
 * Kotlin layer over the Java package. Each function calls the Java method of the same name.
 * A C error is thrown as [ExpmathException]. The `F32` suffix marks a 32-bit form that has no float input.
 */
object Expmath {
    /** Version text of the native library. */
    fun version(): String = J.version()

    /** Kind of the C error [code]. */
    fun errorKind(code: Int): ExpmathException.Kind = J.errorKind(code)

    /** Name of the C error kind of [code]. */
    fun errorKindName(code: Int): String = J.errorKindName(code)

    /** The constant [c] as a double. */
    fun constant(c: Constant): Double = J.constant(c.code)

    /** The constant [c] as a float. */
    fun constantF32(c: Constant): Float = J.constantF32(c.code)

    /** The constant [c] as a [DoubleDouble]. */
    fun constantDd(c: Constant): DoubleDouble = J.constantDd(c.code).let { DoubleDouble(it.hi(), it.lo()) }

    /** Continued fraction terms of [x] into [terms]. */
    fun cfTerms(x: Double, terms: LongArray): Terms = J.cfTerms(x, terms).let { Terms(it.n(), it.complete()) }

    /** Continued fraction terms of the float [x] into [terms]. */
    fun cfTerms(x: Float, terms: LongArray): Terms = J.cfTerms(x, terms).let { Terms(it.n(), it.complete()) }

    /** Fractions [p] / [q] of the continued fraction [terms]. */
    fun convergents(terms: LongArray, p: LongArray, q: LongArray) = J.convergents(terms, p, q)

    /** Value of the continued fraction [terms] as a double. */
    fun cfValue(terms: LongArray): Double = J.cfValue(terms)

    /** Value of the continued fraction [terms] as a float. */
    fun cfValueF32(terms: LongArray): Float = J.cfValueF32(terms)

    /** Closest fraction to [x] with a denominator up to [maxDen]. */
    fun bestRational(x: Double, maxDen: Long = 1000): Rational = r(J.bestRational(x, maxDen))

    /** Closest fraction to the float [x] with a denominator up to [maxDen]. */
    fun bestRational(x: Float, maxDen: Long = 1000): Rational = r(J.bestRational(x, maxDen))

    /** Simplest fraction within [tol] of [x]. */
    fun rationalWithin(x: Double, tol: Double = 1e-6): Rational = r(J.rationalWithin(x, tol))

    /** Simplest fraction within [tol] of the float [x]. */
    fun rationalWithin(x: Float, tol: Float = 1e-6f): Rational = r(J.rationalWithin(x, tol))

    /** Continued fraction of the square root of [n]; the repeating terms go to [terms]. */
    fun sqrtCf(n: Long, terms: LongArray = LongArray(0)): SquareRoot = J.sqrtCf(n, terms).let { SquareRoot(it.a0(), it.period()) }

    /** Smallest solution of x*x - n*y*y = 1. */
    fun pell(n: Long): Pell = p(J.pell(n))

    /** Smallest solution of x*x - n*y*y = -1. */
    fun pellNegative(n: Long): Pell = p(J.pellNegative(n))

    /** Same as [pellNegative]; the name marks the 32-bit C form. */
    fun pellNegativeF32(n: Long): Pell = p(J.pellNegativeF32(n))

    /** The [k]-th solution of the Pell equation of [n]. */
    fun pellNth(n: Long, k: Long): Pell = p(J.pellNth(n, k))

    /** 32-bit C form of [pellNth]. */
    fun pellNthF32(n: Long, k: Long): Pell = p(J.pellNthF32(n, k))

    /** Next solution after ([x], [y]) of the Pell equation of [n]. */
    fun pellGeneralNext(n: Long, x: Long, y: Long): Pell = p(J.pellGeneralNext(n, x, y))

    /** 32-bit C form of [pellGeneralNext]. */
    fun pellGeneralNextF32(n: Long, x: Long, y: Long): Pell = p(J.pellGeneralNextF32(n, x, y))

    /** Solutions of x*x - n*y*y = [c] into [out]; gives the count. */
    fun pellGeneral(n: Long, c: Long, out: LongArray): Long = J.pellGeneral(n, c, out)

    /** 32-bit C form of [pellGeneral]. */
    fun pellGeneralF32(n: Long, c: Long, out: LongArray): Long = J.pellGeneralF32(n, c, out)

    /** Padé fraction of the series [c] into [num] and [den]; [work] is scratch space. */
    fun pade(c: DoubleArray, num: DoubleArray, den: DoubleArray, work: DoubleArray) = J.pade(c, num, den, work)

    /** Padé fraction of the float series [c] into [num] and [den]; [work] is scratch space. */
    fun pade(c: FloatArray, num: FloatArray, den: FloatArray, work: FloatArray) = J.pade(c, num, den, work)

    /** Value of [num] / [den] at [x]. */
    fun padeEval(num: DoubleArray, den: DoubleArray, x: Double): Double = J.padeEval(num, den, x)

    /** Value of the float fraction [num] / [den] at [x]. */
    fun padeEval(num: FloatArray, den: FloatArray, x: Float): Float = J.padeEval(num, den, x)

    /** Integer relation of [x] into [rel]; gives the step count. */
    fun pslq(x: DoubleArray, rel: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000): Long = J.pslq(x, maxCoeff, maxIter, rel)

    /** Integer relation of the float [x] into [rel]; gives the step count. */
    fun pslq(x: FloatArray, rel: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000): Long = J.pslq(x, maxCoeff, maxIter, rel)

    /** Reduce the lattice [basis] of vectors of length [dim]; gives the swap count. */
    fun lllReduce(basis: LongArray, dim: Long): Long = J.lllReduce(basis, dim)

    /** Integer polynomial with root [x] into [coeffs]. */
    fun findPoly(x: Double, coeffs: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000) = J.findPoly(x, maxCoeff, maxIter, coeffs)

    /** Integer polynomial with root [x] (float) into [coeffs]. */
    fun findPoly(x: Float, coeffs: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000) = J.findPoly(x, maxCoeff, maxIter, coeffs)

    /** Relation of [x] with the known numbers [basis] into [coeffs]. */
    fun identifyLinear(x: Double, basis: DoubleArray, coeffs: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000) =
        J.identifyLinear(x, basis, maxCoeff, maxIter, coeffs)

    /** Relation of the float [x] with the known numbers [basis] into [coeffs]. */
    fun identifyLinear(x: Float, basis: FloatArray, coeffs: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000) =
        J.identifyLinear(x, basis, maxCoeff, maxIter, coeffs)

    /** Series of 1 / [f] into [out]. */
    fun seriesReciprocal(f: DoubleArray, out: DoubleArray) = J.seriesReciprocal(f, out)

    /** Series of 1 / [f] (float) into [out]. */
    fun seriesReciprocal(f: FloatArray, out: FloatArray) = J.seriesReciprocal(f, out)

    /** Series of exp([f]) into [out]. */
    fun seriesExp(f: DoubleArray, out: DoubleArray) = J.seriesExp(f, out)

    /** Series of exp([f]) (float) into [out]. */
    fun seriesExp(f: FloatArray, out: FloatArray) = J.seriesExp(f, out)

    /** Series of log([f]) into [out]. */
    fun seriesLog(f: DoubleArray, out: DoubleArray) = J.seriesLog(f, out)

    /** Series of log([f]) (float) into [out]. */
    fun seriesLog(f: FloatArray, out: FloatArray) = J.seriesLog(f, out)

    /** Hermite normal form of the matrix [a] with [cols] columns; gives the rank. */
    fun hermiteNormalForm(a: LongArray, cols: Long): Long = J.hermiteNormalForm(a, cols)

    /** 32-bit C form of [hermiteNormalForm]. */
    fun hermiteNormalFormF32(a: LongArray, cols: Long): Long = J.hermiteNormalFormF32(a, cols)

    /** Smith normal form of [a] with [cols] columns into [diag]; gives the rank. */
    fun smithNormalForm(a: LongArray, cols: Long, diag: LongArray): Long = J.smithNormalForm(a, cols, diag)

    /** 32-bit C form of [smithNormalForm]. */
    fun smithNormalFormF32(a: LongArray, cols: Long, diag: LongArray): Long = J.smithNormalFormF32(a, cols, diag)

    /** Integer kernel of [a] with [cols] columns into [kernel]; gives its dimension. */
    fun integerKernel(a: LongArray, cols: Long, kernel: LongArray): Long = J.integerKernel(a, cols, kernel)

    /** 32-bit C form of [integerKernel]. */
    fun integerKernelF32(a: LongArray, cols: Long, kernel: LongArray): Long = J.integerKernelF32(a, cols, kernel)

    /** Integer solution [x] of [a] x = [b]. */
    fun solveInteger(a: LongArray, cols: Long, b: LongArray, x: LongArray) = J.solveInteger(a, cols, b, x)

    /** 32-bit C form of [solveInteger]. */
    fun solveIntegerF32(a: LongArray, cols: Long, b: LongArray, x: LongArray) = J.solveIntegerF32(a, cols, b, x)

    /** Simplest fraction between [p1] / [q1] and [p2] / [q2]. */
    fun simplestBetween(p1: Long, q1: Long, p2: Long, q2: Long): Rational = r(J.simplestBetween(p1, q1, p2, q2))

    /** 32-bit C form of [simplestBetween]. */
    fun simplestBetweenF32(p1: Long, q1: Long, p2: Long, q2: Long): Rational = r(J.simplestBetweenF32(p1, q1, p2, q2))

    /** Farey neighbours of [p] / [q] in the sequence of order [n]. */
    fun fareyNeighbors(p: Long, q: Long, n: Long): Neighbors = nb(J.fareyNeighbors(p, q, n))

    /** 32-bit C form of [fareyNeighbors]. */
    fun fareyNeighborsF32(p: Long, q: Long, n: Long): Neighbors = nb(J.fareyNeighborsF32(p, q, n))

    /** Continued fraction of (p + sqrt(d)) / q into [terms]. */
    fun quadraticCf(p: Long, q: Long, d: Long, terms: LongArray): Quadratic = J.quadraticCf(p, q, d, terms).let { Quadratic(it.k(), it.period()) }

    /** 32-bit C form of [quadraticCf]. */
    fun quadraticCfF32(p: Long, q: Long, d: Long, terms: LongArray): Quadratic = J.quadraticCfF32(p, q, d, terms).let { Quadratic(it.k(), it.period()) }
}
