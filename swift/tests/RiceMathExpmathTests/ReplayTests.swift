import Foundation
import RiceMathExpmath
import XCTest

private let names = [
    "cf_terms", "convergents", "cf_value", "lll_reduce", "hermite_normal_form",
    "smith_normal_form", "integer_kernel", "solve_integer", "pade", "pade_eval",
    "series_reciprocal", "series_exp", "series_log", "pslq", "find_poly",
    "identify_linear", "sqrt_cf", "pell", "quadratic_cf", "pell_negative", "pell_nth",
    "pell_general", "pell_general_next", "farey_neighbors", "simplest_between",
    "best_rational", "rational_within",
]
// One letter for each input: d is a double, i is an integer. The last letter repeats.
private let inputKinds = [
    "dd", "i", "i", "di", "di", "ddi", "ddi", "dddi", "d", "d", "d", "d", "d",
    "idd", "didd", "didd", "id", "i", "iiid", "i", "id", "iid", "i", "idd", "idid", "dd", "dd",
]
// C parameter position for each core position of an error.
private let cPositions: [[Int]] = [
    [0, 1], [0, 2, 4], [0], [0, 2], [0, 2], [0, 2, 3], [0, 2, 3], [0, 2, 3, 5],
    [0, 2, 4, 6], [0, 2, 4], [0, 2], [0, 2], [0, 2], [0, 2, 3, 4], [0, 1, 2, 3],
    [0, 1, 3, 4, 5], [0, 1], [0], [0, 1, 2, 3], [0], [0, 1], [0, 1, 2], [0, 1, 2],
    [0, 1, 2], [0, 1, 2, 3], [0, 1], [0, 1],
]

private func hex(_ v: UInt64) -> String {
    let s = String(v, radix: 16)
    return String(repeating: "0", count: 16 - s.count) + s
}
private func bi(_ v: Int64) -> String { hex(UInt64(bitPattern: v)) }
private func bu(_ v: UInt64) -> String { hex(v) }
private func bd(_ v: Double) -> String { hex(v.bitPattern) }
private func bn(_ v: Int) -> String { bd(Double(v)) }
/// Java `Number.longValue()` of a double: truncate, saturate, NaN gives 0.
private func javaLong(_ d: Double) -> Int64 {
    if d.isNaN { return 0 }
    if d >= 9.223372036854775807e18 { return Int64.max }
    if d <= -9.223372036854775808e18 { return Int64.min }
    return Int64(d)
}

/// The decoded input of one replay row.
private struct Input {
    let kinds: String
    let raw: [UInt64]
    func isInt(_ j: Int) -> Bool { Array(kinds)[min(j, kinds.count - 1)] == "i" }
    func lng(_ j: Int) -> Int64 { isInt(j) ? Int64(bitPattern: raw[j]) : javaLong(Double(bitPattern: raw[j])) }
    func dbl(_ j: Int) -> Double { isInt(j) ? Double(Int64(bitPattern: raw[j])) : Double(bitPattern: raw[j]) }
    func cnt(_ j: Int) -> Int { Int(lng(j)) }
    func ints(_ s: Int, _ e: Int) -> [Int64] { (s..<e).map { lng($0) } }
    func dbls(_ s: Int, _ e: Int) -> [Double] { (s..<e).map { dbl($0) } }
    func flts(_ s: Int, _ e: Int) -> [Float] { (s..<e).map { Float(dbl($0)) } }
    var len: Int { raw.count }
}

private func ints(_ a: [Int64]) -> [String] { a.map(bi) }
private func uints(_ a: [UInt64]) -> [String] { a.map(bu) }
private func dbls(_ a: [Double]) -> [String] { a.map(bd) }
private func flts(_ a: [Float]) -> [String] { a.map { bd(Double($0)) } }

/// Call the function of row `n` and return its result and buffers as hex words, like the Java replay.
private func call(_ n: Int, _ a: Input, f32: Bool) throws -> [String] {
    let len = a.len
    switch n {
    case 0:
        var t = [Int64](repeating: 0, count: Int(a.dbl(1)))
        let r = f32 ? try Expmath.cfTerms(Float(a.dbl(0)), terms: &t) : try Expmath.cfTerms(a.dbl(0), terms: &t)
        return [bn(r.n), bd(r.complete ? 1 : 0)] + ints(t)
    case 1:
        var p = [Int64](repeating: 0, count: len), q = [Int64](repeating: 0, count: len)
        try Expmath.convergents(a.ints(0, len), p: &p, q: &q)
        return ints(p) + ints(q)
    case 2:
        let v: Double = f32 ? Double(try Expmath.cfValueF32(a.ints(0, len))) : try Expmath.cfValue(a.ints(0, len))
        return [bd(v)]
    case 3:
        var b = a.ints(1, len)
        let r = try Expmath.lllReduce(&b, dim: a.cnt(0))
        return [bn(r)] + ints(b)
    case 4:
        var m = a.ints(1, len)
        let r = f32 ? try Expmath.hermiteNormalFormF32(&m, cols: a.cnt(0)) : try Expmath.hermiteNormalForm(&m, cols: a.cnt(0))
        return [bn(r)] + ints(m)
    case 5:
        var m = a.ints(2, len); var diag = [Int64](repeating: 0, count: a.cnt(1))
        let r = f32 ? try Expmath.smithNormalFormF32(&m, cols: a.cnt(0), diag: &diag)
            : try Expmath.smithNormalForm(&m, cols: a.cnt(0), diag: &diag)
        return [bn(r)] + ints(diag) + ints(m)
    case 6:
        var k = [Int64](repeating: 0, count: a.cnt(1))
        let r = f32 ? try Expmath.integerKernelF32(a.ints(2, len), cols: a.cnt(0), kernel: &k)
            : try Expmath.integerKernel(a.ints(2, len), cols: a.cnt(0), kernel: &k)
        return [bn(r)] + ints(k)
    case 7:
        let bl = a.cnt(1)
        var x = [Int64](repeating: 0, count: a.cnt(2))
        let am = a.ints(3, len - bl), bv = a.ints(len - bl, len)
        if f32 { try Expmath.solveIntegerF32(am, cols: a.cnt(0), b: bv, x: &x) }
        else { try Expmath.solveInteger(am, cols: a.cnt(0), b: bv, x: &x) }
        return ints(x)
    case 8:
        if f32 {
            var nu = [Float](repeating: 0, count: a.cnt(0)), de = [Float](repeating: 0, count: a.cnt(1))
            var w = [Float](repeating: 0, count: a.cnt(2))
            try Expmath.pade(a.flts(3, len), num: &nu, den: &de, work: &w)
            return flts(nu) + flts(de)
        }
        var nu = [Double](repeating: 0, count: a.cnt(0)), de = [Double](repeating: 0, count: a.cnt(1))
        var w = [Double](repeating: 0, count: a.cnt(2))
        try Expmath.pade(a.dbls(3, len), num: &nu, den: &de, work: &w)
        return dbls(nu) + dbls(de)
    case 9:
        let nl = a.cnt(1)
        if f32 {
            return [bd(Double(try Expmath.padeEval(a.flts(2, 2 + nl), den: a.flts(2 + nl, len), x: Float(a.dbl(0)))))]
        }
        return [bd(try Expmath.padeEval(a.dbls(2, 2 + nl), den: a.dbls(2 + nl, len), x: a.dbl(0)))]
    case 10, 11, 12:
        if f32 {
            var o = [Float](repeating: 0, count: len); let f = a.flts(0, len)
            if n == 10 { try Expmath.seriesReciprocal(f, out: &o) }
            else if n == 11 { try Expmath.seriesExp(f, out: &o) } else { try Expmath.seriesLog(f, out: &o) }
            return flts(o)
        }
        var o = [Double](repeating: 0, count: len); let f = a.dbls(0, len)
        if n == 10 { try Expmath.seriesReciprocal(f, out: &o) }
        else if n == 11 { try Expmath.seriesExp(f, out: &o) } else { try Expmath.seriesLog(f, out: &o) }
        return dbls(o)
    case 13:
        var rel = [Int64](repeating: 0, count: len - 2)
        let mc = a.lng(0), mi = UInt32(truncatingIfNeeded: a.lng(1))
        let r = f32 ? try Expmath.pslq(a.flts(2, len), maxCoeff: mc, maxIter: mi, rel: &rel)
            : try Expmath.pslq(a.dbls(2, len), maxCoeff: mc, maxIter: mi, rel: &rel)
        return [bn(r)] + ints(rel)
    case 14:
        var c = [Int64](repeating: 0, count: a.cnt(3))
        let mc = a.lng(1), mi = UInt32(truncatingIfNeeded: a.lng(2))
        if f32 { try Expmath.findPoly(Float(a.dbl(0)), maxCoeff: mc, maxIter: mi, coeffs: &c) }
        else { try Expmath.findPoly(a.dbl(0), maxCoeff: mc, maxIter: mi, coeffs: &c) }
        return ints(c)
    case 15:
        var c = [Int64](repeating: 0, count: len - 2)
        let mc = a.lng(1), mi = UInt32(truncatingIfNeeded: a.lng(2))
        if f32 { try Expmath.identifyLinear(Float(a.dbl(0)), basis: a.flts(3, len), maxCoeff: mc, maxIter: mi, coeffs: &c) }
        else { try Expmath.identifyLinear(a.dbl(0), basis: a.dbls(3, len), maxCoeff: mc, maxIter: mi, coeffs: &c) }
        return ints(c)
    case 16:
        var t = [UInt64](repeating: 0, count: a.cnt(1))
        let r = try Expmath.sqrtCf(UInt64(bitPattern: a.lng(0)), terms: &t)
        return [bu(r.a0), bn(r.period)] + uints(t)
    case 17, 19, 20, 22:
        let nn = UInt64(bitPattern: a.lng(0))
        let r: Pell
        switch (n, f32) {
        case (17, _): r = try Expmath.pell(nn)
        case (19, false): r = try Expmath.pellNegative(nn)
        case (19, true): r = try Expmath.pellNegativeF32(nn)
        case (20, false): r = try Expmath.pellNth(nn, k: UInt32(truncatingIfNeeded: a.lng(1)))
        case (20, true): r = try Expmath.pellNthF32(nn, k: UInt32(truncatingIfNeeded: a.lng(1)))
        case (_, false): r = try Expmath.pellGeneralNext(nn, x: UInt64(bitPattern: a.lng(1)), y: UInt64(bitPattern: a.lng(2)))
        default: r = try Expmath.pellGeneralNextF32(nn, x: UInt64(bitPattern: a.lng(1)), y: UInt64(bitPattern: a.lng(2)))
        }
        return [bu(r.x), bu(r.y)]
    case 18:
        var t = [Int64](repeating: 0, count: a.cnt(3))
        let d = UInt64(bitPattern: a.lng(2))
        let r = f32 ? try Expmath.quadraticCfF32(a.lng(0), a.lng(1), d: d, terms: &t)
            : try Expmath.quadraticCf(a.lng(0), a.lng(1), d: d, terms: &t)
        return [bn(r.k), bn(r.period)] + ints(t)
    case 21:
        var o = [UInt64](repeating: 0, count: 2 * a.cnt(2))
        let nn = UInt64(bitPattern: a.lng(0))
        let r = f32 ? try Expmath.pellGeneralF32(nn, c: a.lng(1), out: &o) : try Expmath.pellGeneral(nn, c: a.lng(1), out: &o)
        return [bn(r)] + uints(o)
    case 23:
        let p = a.lng(0), q = UInt32(truncatingIfNeeded: a.lng(1)), k = UInt32(truncatingIfNeeded: a.lng(2))
        let r = f32 ? try Expmath.fareyNeighborsF32(p, q, n: k) : try Expmath.fareyNeighbors(p, q, n: k)
        return [bi(r.leftNum), bn(Int(r.leftDen)), bi(r.rightNum), bn(Int(r.rightDen))]
    case 24:
        let q1 = UInt32(truncatingIfNeeded: a.lng(1)), q2 = UInt32(truncatingIfNeeded: a.lng(3))
        let r = f32 ? try Expmath.simplestBetweenF32(a.lng(0), q1, a.lng(2), q2) : try Expmath.simplestBetween(a.lng(0), q1, a.lng(2), q2)
        return [bi(r.p), bn(Int(r.q))]
    case 25:
        let md = UInt32(truncatingIfNeeded: a.lng(1))
        let r = f32 ? try Expmath.bestRational(Float(a.dbl(0)), maxDen: md) : try Expmath.bestRational(a.dbl(0), maxDen: md)
        return [bi(r.p), bn(Int(r.q))]
    case 26:
        let r = f32 ? try Expmath.rationalWithin(Float(a.dbl(0)), tol: Float(a.dbl(1)))
            : try Expmath.rationalWithin(a.dbl(0), tol: a.dbl(1))
        return [bi(r.p), bn(Int(r.q))]
    default:
        throw NSError(domain: "replay", code: n)
    }
}

/// Given the replay data that the Java tests replay, when called, then each result agrees bit for bit.
final class ReplayTests: XCTestCase {
    func testReplayAgreesAtTheJavaTolerance() throws {
        let text = readRepoFile("target/swift/replay.tsv")
        var covered = Set<Int>()
        var count = 0, errorsSeen = 0
        var ended = false
        for line in text.split(separator: "\n", omittingEmptySubsequences: true) {
            XCTAssertFalse(ended, "row after END")
            if line.hasPrefix("END ") {
                XCTAssertEqual(count, Int(line.dropFirst(4)), "END count")
                ended = true
            } else if line.hasPrefix("R\t") {
                let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
                let n = Int(c[2])!
                let input = Input(kinds: inputKinds[n], raw: c[4] == "-" ? [] : c[4].split(separator: ",").map { UInt64($0, radix: 16)! })
                let status = Int32(c[6])!
                do {
                    let actual = try call(n, input, f32: c[1] == "f32")
                    XCTAssertEqual(status, 0, "expected an error: \(line)")
                    let expected = c[5] == "-" ? "" : c[5]
                    XCTAssertEqual(actual.joined(separator: ","), expected, "bits differ: \(c[3])")
                } catch let e as ExpmathError {
                    errorsSeen += 1
                    XCTAssertNotEqual(status, 0, "unexpected \(e) for \(line)")
                    XCTAssertEqual(Expmath.errorKind(status), e.kind, "kind \(c[3])")
                    let k = Int(status >> 8) - 1
                    let position = status >= 256 ? cPositions[n][k] : -1
                    XCTAssertEqual(e.position, position, "position \(c[3])")
                    XCTAssertEqual(e.field.isEmpty ? "-" : e.field, c[7], "field \(c[3])")
                    XCTAssertFalse(e.reason.isEmpty)
                    XCTAssertTrue(e.description.contains("\(e.kind)"))
                    XCTAssertTrue(e.set == 0 && e.expected == 0 && e.found == 0 && e.index == 0
                        && e.expectedValue == 0 && e.foundValue == 0, "detail numbers")
                }
                covered.insert(n)
                count += 1
            } else {
                XCTAssertTrue(line.hasPrefix("S\t"), "unknown replay row")
            }
        }
        XCTAssertTrue(ended, "no END row")
        XCTAssertEqual(covered.count, names.count, "a function has no replay row")
        XCTAssertGreaterThan(errorsSeen, 0, "no error row was replayed")
        print("replay rows: \(count), error rows: \(errorsSeen)")
        print("replay data absent, not a failure: constant and constant_dd rows come from the constants test; version, error_kind, error_kind_name have no data")
    }

    /// Given the constant rows of the fixture files, when called at each precision, then the bits agree.
    func testConstantRows() throws {
        var count = 0
        for f32 in [false, true] {
            let text = readRepoFile("tests/fixtures/" + (f32 ? "cases_f32.tsv" : "cases.tsv"))
            for line in text.split(separator: "\n") where line.hasPrefix("constant\t") || line.hasPrefix("constant_dd\t") {
                let row = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
                let c = Int32(row[2])!
                var expected = Double(row[5])!
                let actual: Double
                if row[0] == "constant_dd" {
                    let dd = try Expmath.constantDd(c)
                    actual = row[3] == "0" ? dd.hi : dd.lo
                } else if f32 {
                    actual = Double(try Expmath.constantF32(c)); expected = Double(Float(expected))
                } else { actual = try Expmath.constant(c) }
                XCTAssertEqual(actual.bitPattern, expected.bitPattern, "constant \(line)")
                count += 1
            }
        }
        XCTAssertGreaterThanOrEqual(count, 48, "missing constant rows")
    }
}
