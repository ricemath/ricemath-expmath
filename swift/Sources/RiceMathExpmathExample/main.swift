import RiceMathExpmath

do {
    let fraction = try Expmath.bestRational(Double.pi, maxDen: 113)
    print("\(fraction.p)/\(fraction.q)")
    let solution = try Expmath.pell(2)
    print("\(solution.x), \(solution.y)")
    do {
        _ = try Expmath.bestRational(Double.nan, maxDen: 113)
    } catch let error as ExpmathError {
        print("\(error.kind): \(error.field)")
    }
} catch {
    print("unexpected error: \(error)")
}
