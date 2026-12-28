import Foundation
import RiceMathExpmath
import XCTest

/// Given invalid inputs, when called, then the error keeps its details and later calls work.
final class ErrorTests: XCTestCase {
    func testInvalidInputKeepsDetail() throws {
        XCTAssertThrowsError(try Expmath.bestRational(Double.nan, maxDen: 113)) { error in
            guard let e = error as? ExpmathError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "x")
            XCTAssertEqual(e.position, 0)
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertTrue(e.description.contains("invalidInput"))
            XCTAssertEqual(e.set, 0)
        }
    }
    func testSquareIsRejectedWithAReason() {
        XCTAssertThrowsError(try Expmath.pell(4)) { error in
            XCTAssertFalse((error as? ExpmathError)?.reason.isEmpty ?? true)
        }
    }
    func testCallsWorkAfterErrors() throws {
        _ = try? Expmath.bestRational(Double.nan, maxDen: 113)
        XCTAssertEqual(try Expmath.bestRational(Double.pi, maxDen: 113).p, 355)
        var empty: [UInt64] = []
        XCTAssertEqual(try Expmath.sqrtCf(2, terms: &empty).period, 1)
        XCTAssertEqual(try Expmath.bestRational(0.5, maxDen: 0x8000_0000).q, 2)
    }
    func testFloatOverload() throws {
        XCTAssertEqual(try Expmath.bestRational(Float.pi, maxDen: 113).p, 355)
        XCTAssertThrowsError(try Expmath.rationalWithin(Float.nan, tol: 0.1))
    }
    func testErrorKindHelpers() {
        XCTAssertEqual(Expmath.errorKind(1 + 256), .invalidInput)
        XCTAssertEqual(Expmath.errorKindName(1), "invalid_input")
        XCTAssertFalse(Expmath.version().isEmpty)
    }
}
