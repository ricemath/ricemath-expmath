import CRiceMathExpmath

/// Calls into the ricemath-expmath C library. Each call that fails throws `ExpmathError`.
public enum Expmath {
    private static func check(_ code: Int32, _ detail: rm_expmath_error_detail) throws {
        if code != 0 { throw ExpmathError(code: code, detail: detail) }
    }
    private static func blank() -> rm_expmath_error_detail { rm_expmath_error_detail() }

    // MARK: helpers

    /// The kind of an encoded C error code.
    public static func errorKind(_ code: Int32) -> ExpmathErrorKind {
        ExpmathErrorKind(rawValue: rm_expmath_error_kind(code)) ?? .unknownError
    }
    /// The C name of the kind of an encoded error code, such as `invalid_input`.
    public static func errorKindName(_ code: Int32) -> String {
        String(cString: rm_expmath_error_kind_name(code))
    }
    /// The version of the C library.
    public static func version() -> String { String(cString: rm_expmath_version()) }

    // MARK: constants

    public static func constant(_ c: Int32) throws -> Double {
        var out = 0.0; var d = blank()
        try check(rm_expmath_constant(c, &out, &d), d); return out
    }
    public static func constantF32(_ c: Int32) throws -> Float {
        var out: Float = 0; var d = blank()
        try check(rm_expmath_constant_f32(c, &out, &d), d); return out
    }
    public static func constantDd(_ c: Int32) throws -> DoubleDouble {
        var hi = 0.0; var lo = 0.0; var d = blank()
        try check(rm_expmath_constant_dd(c, &hi, &lo, &d), d)
        return DoubleDouble(hi: hi, lo: lo)
    }

    // MARK: continued fractions

    public static func cfTerms(_ x: Double, terms: inout [Int64]) throws -> Terms {
        var n = 0; var done: Int32 = 0; var d = blank(); let len = terms.count
        try check(rm_expmath_cf_terms(x, &terms, len, &n, &done, &d), d)
        return Terms(n: n, complete: done != 0)
    }
    public static func cfTerms(_ x: Float, terms: inout [Int64]) throws -> Terms {
        var n = 0; var done: Int32 = 0; var d = blank(); let len = terms.count
        try check(rm_expmath_cf_terms_f32(x, &terms, len, &n, &done, &d), d)
        return Terms(n: n, complete: done != 0)
    }
    public static func convergents(_ terms: [Int64], p: inout [Int64], q: inout [Int64]) throws {
        var d = blank(); let n = terms.count; let pn = p.count; let qn = q.count
        try check(rm_expmath_convergents(terms, n, &p, pn, &q, qn, &d), d)
    }
    public static func cfValue(_ terms: [Int64]) throws -> Double {
        var out = 0.0; var d = blank()
        try check(rm_expmath_cf_value(terms, terms.count, &out, &d), d); return out
    }
    public static func cfValueF32(_ terms: [Int64]) throws -> Float {
        var out: Float = 0; var d = blank()
        try check(rm_expmath_cf_value_f32(terms, terms.count, &out, &d), d); return out
    }
    public static func bestRational(_ x: Double, maxDen: UInt32) throws -> Rational {
        var p: Int64 = 0; var q: UInt32 = 0; var d = blank()
        try check(rm_expmath_best_rational(x, maxDen, &p, &q, &d), d)
        return Rational(p: p, q: q)
    }
    public static func bestRational(_ x: Float, maxDen: UInt32) throws -> Rational {
        var p: Int64 = 0; var q: UInt32 = 0; var d = blank()
        try check(rm_expmath_best_rational_f32(x, maxDen, &p, &q, &d), d)
        return Rational(p: p, q: q)
    }
    public static func rationalWithin(_ x: Double, tol: Double) throws -> Rational {
        var p: Int64 = 0; var q: UInt32 = 0; var d = blank()
        try check(rm_expmath_rational_within(x, tol, &p, &q, &d), d)
        return Rational(p: p, q: q)
    }
    public static func rationalWithin(_ x: Float, tol: Float) throws -> Rational {
        var p: Int64 = 0; var q: UInt32 = 0; var d = blank()
        try check(rm_expmath_rational_within_f32(x, tol, &p, &q, &d), d)
        return Rational(p: p, q: q)
    }
    public static func sqrtCf(_ n: UInt64, terms: inout [UInt64]) throws -> SquareRoot {
        var a0: UInt64 = 0; var period = 0; var d = blank(); let len = terms.count
        try check(rm_expmath_sqrt_cf(n, &terms, len, &a0, &period, &d), d)
        return SquareRoot(a0: a0, period: period)
    }
    public static func simplestBetween(_ p1: Int64, _ q1: UInt32, _ p2: Int64, _ q2: UInt32) throws -> Rational {
        var p: Int64 = 0; var q: UInt32 = 0; var d = blank()
        try check(rm_expmath_simplest_between(p1, q1, p2, q2, &p, &q, &d), d)
        return Rational(p: p, q: q)
    }
    public static func simplestBetweenF32(_ p1: Int64, _ q1: UInt32, _ p2: Int64, _ q2: UInt32) throws -> Rational {
        var p: Int64 = 0; var q: UInt32 = 0; var d = blank()
        try check(rm_expmath_simplest_between_f32(p1, q1, p2, q2, &p, &q, &d), d)
        return Rational(p: p, q: q)
    }
    public static func fareyNeighbors(_ p: Int64, _ q: UInt32, n: UInt32) throws -> Neighbors {
        var ln: Int64 = 0; var ld: UInt32 = 0; var rn: Int64 = 0; var rd: UInt32 = 0; var d = blank()
        try check(rm_expmath_farey_neighbors(p, q, n, &ln, &ld, &rn, &rd, &d), d)
        return Neighbors(leftNum: ln, leftDen: ld, rightNum: rn, rightDen: rd)
    }
    public static func fareyNeighborsF32(_ p: Int64, _ q: UInt32, n: UInt32) throws -> Neighbors {
        var ln: Int64 = 0; var ld: UInt32 = 0; var rn: Int64 = 0; var rd: UInt32 = 0; var d = blank()
        try check(rm_expmath_farey_neighbors_f32(p, q, n, &ln, &ld, &rn, &rd, &d), d)
        return Neighbors(leftNum: ln, leftDen: ld, rightNum: rn, rightDen: rd)
    }
    public static func quadraticCf(_ p: Int64, _ q: Int64, d dd: UInt64, terms: inout [Int64]) throws -> Quadratic {
        var k = 0; var period = 0; var d = blank(); let len = terms.count
        try check(rm_expmath_quadratic_cf(p, q, dd, &terms, len, &k, &period, &d), d)
        return Quadratic(k: k, period: period)
    }
    public static func quadraticCfF32(_ p: Int64, _ q: Int64, d dd: UInt64, terms: inout [Int64]) throws -> Quadratic {
        var k = 0; var period = 0; var d = blank(); let len = terms.count
        try check(rm_expmath_quadratic_cf_f32(p, q, dd, &terms, len, &k, &period, &d), d)
        return Quadratic(k: k, period: period)
    }

    // MARK: Pell equations

    public static func pell(_ n: UInt64) throws -> Pell {
        var x: UInt64 = 0; var y: UInt64 = 0; var d = blank()
        try check(rm_expmath_pell(n, &x, &y, &d), d); return Pell(x: x, y: y)
    }
    public static func pellNegative(_ n: UInt64) throws -> Pell {
        var x: UInt64 = 0; var y: UInt64 = 0; var d = blank()
        try check(rm_expmath_pell_negative(n, &x, &y, &d), d); return Pell(x: x, y: y)
    }
    public static func pellNegativeF32(_ n: UInt64) throws -> Pell {
        var x: UInt64 = 0; var y: UInt64 = 0; var d = blank()
        try check(rm_expmath_pell_negative_f32(n, &x, &y, &d), d); return Pell(x: x, y: y)
    }
    public static func pellNth(_ n: UInt64, k: UInt32) throws -> Pell {
        var x: UInt64 = 0; var y: UInt64 = 0; var d = blank()
        try check(rm_expmath_pell_nth(n, k, &x, &y, &d), d); return Pell(x: x, y: y)
    }
    public static func pellNthF32(_ n: UInt64, k: UInt32) throws -> Pell {
        var x: UInt64 = 0; var y: UInt64 = 0; var d = blank()
        try check(rm_expmath_pell_nth_f32(n, k, &x, &y, &d), d); return Pell(x: x, y: y)
    }
    public static func pellGeneralNext(_ n: UInt64, x: UInt64, y: UInt64) throws -> Pell {
        var ox: UInt64 = 0; var oy: UInt64 = 0; var d = blank()
        try check(rm_expmath_pell_general_next(n, x, y, &ox, &oy, &d), d); return Pell(x: ox, y: oy)
    }
    public static func pellGeneralNextF32(_ n: UInt64, x: UInt64, y: UInt64) throws -> Pell {
        var ox: UInt64 = 0; var oy: UInt64 = 0; var d = blank()
        try check(rm_expmath_pell_general_next_f32(n, x, y, &ox, &oy, &d), d); return Pell(x: ox, y: oy)
    }
    /// Fills `out` with interleaved x, y pairs and returns the full count of solutions.
    public static func pellGeneral(_ n: UInt64, c: Int64, out: inout [UInt64]) throws -> Int {
        var count = 0; var d = blank(); let len = out.count / 2
        try check(rm_expmath_pell_general(n, c, &out, len, &count, &d), d); return count
    }
    public static func pellGeneralF32(_ n: UInt64, c: Int64, out: inout [UInt64]) throws -> Int {
        var count = 0; var d = blank(); let len = out.count / 2
        try check(rm_expmath_pell_general_f32(n, c, &out, len, &count, &d), d); return count
    }

    // MARK: Pade, relations, series

    public static func pade(_ c: [Double], num: inout [Double], den: inout [Double], work: inout [Double]) throws {
        var d = blank(); let a = num.count; let b = den.count; let w = work.count
        try check(rm_expmath_pade(c, c.count, &num, a, &den, b, &work, w, &d), d)
    }
    public static func pade(_ c: [Float], num: inout [Float], den: inout [Float], work: inout [Float]) throws {
        var d = blank(); let a = num.count; let b = den.count; let w = work.count
        try check(rm_expmath_pade_f32(c, c.count, &num, a, &den, b, &work, w, &d), d)
    }
    public static func padeEval(_ num: [Double], den: [Double], x: Double) throws -> Double {
        var out = 0.0; var d = blank()
        try check(rm_expmath_pade_eval(num, num.count, den, den.count, x, &out, &d), d); return out
    }
    public static func padeEval(_ num: [Float], den: [Float], x: Float) throws -> Float {
        var out: Float = 0; var d = blank()
        try check(rm_expmath_pade_eval_f32(num, num.count, den, den.count, x, &out, &d), d); return out
    }
    public static func pslq(_ x: [Double], maxCoeff: Int64, maxIter: UInt32, rel: inout [Int64]) throws -> Int {
        var out: UInt32 = 0; var d = blank(); let n = rel.count
        try check(rm_expmath_pslq(x, x.count, maxCoeff, maxIter, &rel, n, &out, &d), d); return Int(out)
    }
    public static func pslq(_ x: [Float], maxCoeff: Int64, maxIter: UInt32, rel: inout [Int64]) throws -> Int {
        var out: UInt32 = 0; var d = blank(); let n = rel.count
        try check(rm_expmath_pslq_f32(x, x.count, maxCoeff, maxIter, &rel, n, &out, &d), d); return Int(out)
    }
    public static func lllReduce(_ basis: inout [Int64], dim: Int) throws -> Int {
        var out: UInt32 = 0; var d = blank(); let n = basis.count
        try check(rm_expmath_lll_reduce(&basis, n, dim, &out, &d), d); return Int(out)
    }
    public static func findPoly(_ x: Double, maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws {
        var d = blank(); let n = coeffs.count
        try check(rm_expmath_find_poly(x, maxCoeff, maxIter, &coeffs, n, &d), d)
    }
    public static func findPoly(_ x: Float, maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws {
        var d = blank(); let n = coeffs.count
        try check(rm_expmath_find_poly_f32(x, maxCoeff, maxIter, &coeffs, n, &d), d)
    }
    public static func identifyLinear(_ x: Double, basis: [Double], maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws {
        var d = blank(); let n = coeffs.count
        try check(rm_expmath_identify_linear(x, basis, basis.count, maxCoeff, maxIter, &coeffs, n, &d), d)
    }
    public static func identifyLinear(_ x: Float, basis: [Float], maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws {
        var d = blank(); let n = coeffs.count
        try check(rm_expmath_identify_linear_f32(x, basis, basis.count, maxCoeff, maxIter, &coeffs, n, &d), d)
    }
    public static func seriesReciprocal(_ f: [Double], out: inout [Double]) throws {
        var d = blank(); let n = out.count
        try check(rm_expmath_series_reciprocal(f, f.count, &out, n, &d), d)
    }
    public static func seriesReciprocal(_ f: [Float], out: inout [Float]) throws {
        var d = blank(); let n = out.count
        try check(rm_expmath_series_reciprocal_f32(f, f.count, &out, n, &d), d)
    }
    public static func seriesExp(_ f: [Double], out: inout [Double]) throws {
        var d = blank(); let n = out.count
        try check(rm_expmath_series_exp(f, f.count, &out, n, &d), d)
    }
    public static func seriesExp(_ f: [Float], out: inout [Float]) throws {
        var d = blank(); let n = out.count
        try check(rm_expmath_series_exp_f32(f, f.count, &out, n, &d), d)
    }
    public static func seriesLog(_ f: [Double], out: inout [Double]) throws {
        var d = blank(); let n = out.count
        try check(rm_expmath_series_log(f, f.count, &out, n, &d), d)
    }
    public static func seriesLog(_ f: [Float], out: inout [Float]) throws {
        var d = blank(); let n = out.count
        try check(rm_expmath_series_log_f32(f, f.count, &out, n, &d), d)
    }

    // MARK: integer matrices

    public static func hermiteNormalForm(_ a: inout [Int64], cols: Int) throws -> Int {
        var out = 0; var d = blank(); let n = a.count
        try check(rm_expmath_hermite_normal_form(&a, n, cols, &out, &d), d); return out
    }
    public static func hermiteNormalFormF32(_ a: inout [Int64], cols: Int) throws -> Int {
        var out = 0; var d = blank(); let n = a.count
        try check(rm_expmath_hermite_normal_form_f32(&a, n, cols, &out, &d), d); return out
    }
    public static func smithNormalForm(_ a: inout [Int64], cols: Int, diag: inout [Int64]) throws -> Int {
        var out = 0; var d = blank(); let n = a.count; let m = diag.count
        try check(rm_expmath_smith_normal_form(&a, n, cols, &diag, m, &out, &d), d); return out
    }
    public static func smithNormalFormF32(_ a: inout [Int64], cols: Int, diag: inout [Int64]) throws -> Int {
        var out = 0; var d = blank(); let n = a.count; let m = diag.count
        try check(rm_expmath_smith_normal_form_f32(&a, n, cols, &diag, m, &out, &d), d); return out
    }
    public static func integerKernel(_ a: [Int64], cols: Int, kernel: inout [Int64]) throws -> Int {
        var out = 0; var d = blank(); let m = kernel.count
        try check(rm_expmath_integer_kernel(a, a.count, cols, &kernel, m, &out, &d), d); return out
    }
    public static func integerKernelF32(_ a: [Int64], cols: Int, kernel: inout [Int64]) throws -> Int {
        var out = 0; var d = blank(); let m = kernel.count
        try check(rm_expmath_integer_kernel_f32(a, a.count, cols, &kernel, m, &out, &d), d); return out
    }
    public static func solveInteger(_ a: [Int64], cols: Int, b: [Int64], x: inout [Int64]) throws {
        var d = blank(); let m = x.count
        try check(rm_expmath_solve_integer(a, a.count, cols, b, b.count, &x, m, &d), d)
    }
    public static func solveIntegerF32(_ a: [Int64], cols: Int, b: [Int64], x: inout [Int64]) throws {
        var d = blank(); let m = x.count
        try check(rm_expmath_solve_integer_f32(a, a.count, cols, b, b.count, &x, m, &d), d)
    }
}
