import Foundation
import XCTest

/// Given the C headers, when inspected, then each function has a call in the wrapper, or a reason.
final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let functions = headerFunctions()
        XCTAssertFalse(functions.isEmpty, "no function found in the C headers")
        var sources = ""
        let dir = repoRoot.appendingPathComponent("swift/Sources/RiceMathExpmath")
        let names = try FileManager.default.contentsOfDirectory(atPath: dir.path)
        for n in names.sorted() where n.hasSuffix(".swift") {
            sources += try String(contentsOf: dir.appendingPathComponent(n), encoding: .utf8)
        }
        XCTAssertFalse(sources.isEmpty, "no wrapper source")
        var reasons: [String: String] = [:]
        for line in readRepoFile("swift/not-in-this-package.tsv").split(separator: "\n") where !line.hasPrefix("#") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            if parts.count == 2 { reasons[parts[0]] = parts[1] }
        }
        let readme = readRepoFile("swift/README.md")
        for f in functions {
            let full = "rm_expmath_\(f.name)"
            let called = sources.contains("\(full)(")
            if !called {
                XCTAssertNotNil(reasons[full] ?? reasons[f.name], "function without a Swift call or a reason: \(full)")
                print("not in this package: \(full): \(reasons[full] ?? reasons[f.name] ?? "")")
            } else {
                XCTAssertNil(reasons[full], "function has a call and a reason line: \(full)")
            }
            // The page names each function that the package wraps, in its table.
            if called && !f.name.hasSuffix("_f32") {
                XCTAssertTrue(readme.contains("`\(camel(f.name))("), "function missing in the table of the page: \(f.name)")
            }
        }
    }
}
