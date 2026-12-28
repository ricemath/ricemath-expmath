import Foundation
import XCTest

/// The root of the repository, found from the place of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read a text file of the repository. A missing file is a failure, never a skip.
func readRepoFile(_ relative: String, file: StaticString = #filePath, line: UInt = #line) -> String {
    let url = repoRoot.appendingPathComponent(relative)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        XCTFail("missing file: \(relative)", file: file, line: line)
        return ""
    }
    return text
}

/// Turn `rm_expmath_best_rational` into `bestRational` and `rm_expmath_pell_nth_f32` into `pellNth`.
func camel(_ name: String) -> String {
    var out = ""
    var up = false
    for ch in name {
        if ch == "_" { up = true } else { out += up ? ch.uppercased() : String(ch); up = false }
    }
    return out
}

/// One function of the C header: its name without the prefix, and its parameter text.
struct HeaderFunction { let name: String; let params: String }

func headerFunctions() -> [HeaderFunction] {
    let header = readRepoFile("capi/include/ricemath_expmath.h")
    var result: [HeaderFunction] = []
    guard let re = try? NSRegularExpression(
        pattern: "^(?:int32_t |const char \\*)rm_expmath_(\\w+)\\(([^;]*)\\);", options: [.anchorsMatchLines])
    else { return [] }
    let ns = header as NSString
    for m in re.matches(in: header, range: NSRange(location: 0, length: ns.length)) {
        result.append(HeaderFunction(name: ns.substring(with: m.range(at: 1)), params: ns.substring(with: m.range(at: 2))))
    }
    return result
}
