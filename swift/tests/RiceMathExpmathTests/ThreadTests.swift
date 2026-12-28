import Foundation
import RiceMathExpmath
import XCTest

private final class Failures: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [String] = []
    func add(_ s: String) { lock.lock(); items.append(s); lock.unlock() }
    var all: [String] { lock.lock(); defer { lock.unlock() }; return items }
}

/// Given four threads, when the calls overlap, then outputs and details stay separate.
final class ThreadTests: XCTestCase {
    func testFourThreads() {
        let failures = Failures()
        let group = DispatchGroup()
        let barrier = DispatchSemaphore(value: 0)
        for _ in 0..<4 {
            group.enter()
            let t = Thread {
                barrier.wait()
                for _ in 0..<40 {
                    if (try? Expmath.bestRational(Double.pi, maxDen: 113))?.p != 355 { failures.add("rational") }
                    var terms = [Int64](repeating: 0, count: 4)
                    if let r = try? Expmath.cfTerms(Double.pi, terms: &terms) {
                        if r.n != 4 || terms[0] != 3 { failures.add("buffer") }
                    } else { failures.add("cfTerms") }
                    do {
                        _ = try Expmath.rationalWithin(Double.nan, tol: 0.1)
                        failures.add("invalid accepted")
                    } catch let e as ExpmathError {
                        if e.field != "x" { failures.add("detail") }
                    } catch { failures.add("type") }
                }
                group.leave()
            }
            t.start()
        }
        for _ in 0..<4 { barrier.signal() }
        XCTAssertEqual(group.wait(timeout: .now() + 20), .success)
        XCTAssertEqual(failures.all, [])
    }
}
