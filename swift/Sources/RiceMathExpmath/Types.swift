import CRiceMathExpmath

/// The kind of a C error.
public enum ExpmathErrorKind: Int32, Sendable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// A C error with a copy of every detail field.
public struct ExpmathError: Error, Sendable, CustomStringConvertible {
    /// The decoded error kind.
    public let kind: ExpmathErrorKind
    /// The zero-based C argument position, or -1 when no parameter applies.
    public let position: Int
    /// Validity bits of the numeric detail fields.
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double
    /// The name of the input that caused the error.
    public let field: String
    /// The reason for the error.
    public let reason: String

    public var description: String { "\(kind): \(field): \(reason)" }

    init(code: Int32, detail d: rm_expmath_error_detail) {
        let k = rm_expmath_error_kind(code)
        kind = ExpmathErrorKind(rawValue: k) ?? .unknownError
        position = code >= 256 ? Int(code >> 8) - 1 : -1
        set = d.set
        expected = d.expected
        found = d.found
        index = d.index
        expectedValue = d.expected_value
        foundValue = d.found_value
        field = ExpmathError.text(d.field)
        reason = ExpmathError.text(d.reason)
    }

    private static func text<T>(_ tuple: T) -> String {
        withUnsafeBytes(of: tuple) { raw in
            String(decoding: raw.prefix(while: { $0 != 0 }), as: UTF8.self)
        }
    }
}

/// Count of terms written, and whether the list holds the whole expansion.
public struct Terms: Sendable, Equatable { public let n: Int; public let complete: Bool }
/// A fraction.
public struct Rational: Sendable, Equatable { public let p: Int64; public let q: UInt32 }
/// Integer part and period length of a square root.
public struct SquareRoot: Sendable, Equatable { public let a0: UInt64; public let period: Int }
/// A solution of a Pell equation.
public struct Pell: Sendable, Equatable { public let x: UInt64; public let y: UInt64 }
/// Prefix and period lengths of a quadratic irrational.
public struct Quadratic: Sendable, Equatable { public let k: Int; public let period: Int }
/// The two Farey neighbours of a fraction.
public struct Neighbors: Sendable, Equatable {
    public let leftNum: Int64
    public let leftDen: UInt32
    public let rightNum: Int64
    public let rightDen: UInt32
}
/// A double-double number: the sum of `hi` and `lo`.
public struct DoubleDouble: Sendable, Equatable { public let hi: Double; public let lo: Double }
