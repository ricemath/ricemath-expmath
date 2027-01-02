# ricemath-expmath for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

`ricemath-expmath` helps you find simple number patterns. It works with continued
fractions, rational approximations, Pell equations, power series, integer relations,
small integer matrices, and mathematical constants. It is for Swift users who do
engineering and scientific calculations.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this
release. The package is not on a package index: use it from a copy of this repository.

## Install

Use Swift 6.0 or later on Linux. The package has no Swift dependency.

1. Build the C library with cargo, in a copy of this repository:

```sh
cargo build --release -p ricemath-expmath-capi
```

2. Add the `swift/` folder as a path dependency in your `Package.swift`:

```swift
dependencies: [
    .package(path: "/path/to/ricemath-expmath/swift")
],
targets: [
    .executableTarget(
        name: "App",
        dependencies: [.product(name: "RiceMathExpmath", package: "swift")]
    )
]
```

3. Tell the linker where the C library is, and build and run:

```sh
swift build -Xlinker -L/path/to/ricemath-expmath/target/release \
    -Xlinker -rpath -Xlinker /path/to/ricemath-expmath/target/release
swift run -Xlinker -L/path/to/ricemath-expmath/target/release \
    -Xlinker -rpath -Xlinker /path/to/ricemath-expmath/target/release App
```

## Complete example

Use this code as `main.swift` of an executable target:

```swift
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
```

Output:

```text
355/113
3, 2
invalidInput: x
```

## Errors and numbers

Each call that can fail is marked `throws`. Catch `ExpmathError` for a C error. Its
`kind` is an `ExpmathErrorKind`: `ok`, `invalidInput`, `noValue`, `nullPointer`,
`panic` or `unknownError`. `field` names the input, `reason` explains the failure,
and `position` gives the zero-based C argument position, including hidden length
and output arguments. A position of -1 means that no parameter applies. `set` holds
validity bits for `expected`, `found`, `index`, `expectedValue` and `foundValue`.
Those five fields and `set` are zero in the current C library. The program can
continue after an error.

The library has no call that returns a result with a standard deviation and a note.
All inputs and results are unitless. `Double` is the 64-bit floating-point form;
`Float` is the 32-bit form. A `Float` argument or array selects the `Float` overload.
When no floating-point input exists, the 32-bit function has an `F32` suffix.
The library has no `bulk` or `batch` call in this release.

Array arguments hold the buffers that each function fills. Pass them with `inout`.
The function uses the length of the array as the length of the buffer. Native writes
are copied back, including partial writes when the C library reports an error.
Calls from different threads use separate storage; use separate arrays for
simultaneous calls.

## Functions

| Function | Swift call | Inputs (with units) | Result (with unit) |
| --- | --- | --- | --- |
| `cfTerms` | `cfTerms(_ x: Double, terms: inout [Int64]) throws -> Terms` (also `Float` and `F32` forms) | `x` number (no unit), `terms` list to fill | `Terms`: count `n` and `complete`, no unit |
| `convergents` | `convergents(_ terms: [Int64], p: inout [Int64], q: inout [Int64]) throws` | `terms`, `p`, `q` lists of whole numbers (no unit) | nothing; `p` and `q` are filled |
| `cfValue` | `cfValue(_ terms: [Int64]) throws -> Double` (also `Float` and `F32` forms) | `terms` list of whole numbers (no unit) | `Double` or `Float`, no unit |
| `bestRational` | `bestRational(_ x: Double, maxDen: UInt32) throws -> Rational` (also `Float` and `F32` forms) | `x` number, `maxDen` largest denominator (no unit) | `Rational`: `p` and `q`, no unit |
| `rationalWithin` | `rationalWithin(_ x: Double, tol: Double) throws -> Rational` (also `Float` and `F32` forms) | `x` number, `tol` error limit (same unit as `x`) | `Rational`: `p` and `q`, no unit |
| `sqrtCf` | `sqrtCf(_ n: UInt64, terms: inout [UInt64]) throws -> SquareRoot` | `n` whole number, `terms` list to fill (no unit) | `SquareRoot`: `a0` and `period`, no unit |
| `pell` | `pell(_ n: UInt64) throws -> Pell` | `n` whole number (no unit) | `Pell`: `x` and `y`, no unit |
| `pade` | `pade(_ c: [Double], num: inout [Double], den: inout [Double], work: inout [Double]) throws` (also `Float` and `F32` forms) | `c` series coefficients, `num`, `den`, `work` lists (no unit) | nothing; `num` and `den` are filled |
| `padeEval` | `padeEval(_ num: [Double], den: [Double], x: Double) throws -> Double` (also `Float` and `F32` forms) | `num`, `den` coefficients, `x` point (no unit) | `Double` or `Float`, no unit |
| `pslq` | `pslq(_ x: [Double], maxCoeff: Int64, maxIter: UInt32, rel: inout [Int64]) throws -> Int` (also `Float` and `F32` forms) | `x` numbers, `maxCoeff`, `maxIter` limits, `rel` list to fill (no unit) | count of steps (no unit); `rel` is filled |
| `lllReduce` | `lllReduce(_ basis: inout [Int64], dim: Int) throws -> Int` | `basis` whole numbers, `dim` row length (no unit) | count of swaps (no unit); `basis` is changed |
| `constant` | `constant(_ c: Int32) throws -> Double` (also `Float` and `F32` forms) | `c` constant code (no unit) | `Double` or `Float`, no unit |
| `constantDd` | `constantDd(_ c: Int32) throws -> DoubleDouble` | `c` constant code (no unit) | `DoubleDouble`: `hi` and `lo`, no unit |
| `findPoly` | `findPoly(_ x: Double, maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws` (also `Float` and `F32` forms) | `x` number, limits, `coeffs` list to fill (no unit) | nothing; `coeffs` is filled |
| `identifyLinear` | `identifyLinear(_ x: Double, basis: [Double], maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws` (also `Float` and `F32` forms) | `x` number, `basis` numbers, limits (no unit) | nothing; `coeffs` is filled |
| `hermiteNormalForm` | `hermiteNormalForm(_ a: inout [Int64], cols: Int) throws -> Int` (also `Float` and `F32` forms) | `a` matrix by rows, `cols` (no unit) | rank (no unit); `a` is changed |
| `smithNormalForm` | `smithNormalForm(_ a: inout [Int64], cols: Int, diag: inout [Int64]) throws -> Int` (also `Float` and `F32` forms) | `a` matrix by rows, `cols`, `diag` list (no unit) | count (no unit); `diag` is filled |
| `integerKernel` | `integerKernel(_ a: [Int64], cols: Int, kernel: inout [Int64]) throws -> Int` (also `Float` and `F32` forms) | `a` matrix by rows, `cols`, `kernel` list (no unit) | count of vectors (no unit); `kernel` is filled |
| `solveInteger` | `solveInteger(_ a: [Int64], cols: Int, b: [Int64], x: inout [Int64]) throws` (also `Float` and `F32` forms) | `a` matrix by rows, `cols`, `b` right side (no unit) | nothing; `x` is filled |
| `seriesReciprocal` | `seriesReciprocal(_ f: [Double], out: inout [Double]) throws` (also `Float` and `F32` forms) | `f` series coefficients (no unit) | nothing; `out` is filled |
| `seriesExp` | `seriesExp(_ f: [Double], out: inout [Double]) throws` (also `Float` and `F32` forms) | `f` series coefficients (no unit) | nothing; `out` is filled |
| `seriesLog` | `seriesLog(_ f: [Double], out: inout [Double]) throws` (also `Float` and `F32` forms) | `f` series coefficients (no unit) | nothing; `out` is filled |
| `quadraticCf` | `quadraticCf(_ p: Int64, _ q: Int64, d: UInt64, terms: inout [Int64]) throws -> Quadratic` (also `Float` and `F32` forms) | `p`, `q`, `d` whole numbers, `terms` list (no unit) | `Quadratic`: `k` and `period`, no unit |
| `pellNegative` | `pellNegative(_ n: UInt64) throws -> Pell` (also `Float` and `F32` forms) | `n` whole number (no unit) | `Pell`: `x` and `y`, no unit |
| `pellNth` | `pellNth(_ n: UInt64, k: UInt32) throws -> Pell` (also `Float` and `F32` forms) | `n`, `k` whole numbers (no unit) | `Pell`: `x` and `y`, no unit |
| `pellGeneral` | `pellGeneral(_ n: UInt64, c: Int64, out: inout [UInt64]) throws -> Int` (also `Float` and `F32` forms) | `n`, `c` whole numbers, `out` list (no unit) | count of solutions (no unit); `out` is filled with x, y pairs |
| `pellGeneralNext` | `pellGeneralNext(_ n: UInt64, x: UInt64, y: UInt64) throws -> Pell` (also `Float` and `F32` forms) | `n`, `x`, `y` whole numbers (no unit) | `Pell`: `x` and `y`, no unit |
| `fareyNeighbors` | `fareyNeighbors(_ p: Int64, _ q: UInt32, n: UInt32) throws -> Neighbors` (also `Float` and `F32` forms) | `p`, `q` fraction, `n` limit (no unit) | `Neighbors`: two fractions, no unit |
| `simplestBetween` | `simplestBetween(_ p1: Int64, _ q1: UInt32, _ p2: Int64, _ q2: UInt32) throws -> Rational` (also `Float` and `F32` forms) | two fractions `p1/q1`, `p2/q2` (no unit) | `Rational`: `p` and `q`, no unit |
| `errorKind` | `errorKind(_ code: Int32) -> ExpmathErrorKind` | `code` C error code (no unit) | the kind |
| `errorKindName` | `errorKindName(_ code: Int32) -> String` | `code` C error code (no unit) | the name |
| `version` | `version() -> String` | none | the version text |

Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

### cfTerms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Inputs:** `x`: the number to expand (`Float` or `Double`, no unit). It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. `terms`: an empty list that the function fills. It must have room for at least 1 term.
- **Result:** the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.
- **It fails when:** `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number.
- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.


Swift calls:

- `cfTerms(_ x: Double, terms: inout [Int64]) throws -> Terms`.
- `cfTerms(_ x: Float, terms: inout [Int64]) throws -> Terms`.

### convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. `p`: a list for the numerators. It must have one entry for each term. `q`: a list for the denominators. It must have one entry for each term.
- **Result:** nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.
- **It fails when:** `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number.
- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.


Swift calls:

- `convergents(_ terms: [Int64], p: inout [Int64], q: inout [Int64]) throws`.

### cfValue
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more.
- **Result:** the value as `Float` or `Double`, as you choose.
- **It fails when:** `terms` is empty or has a term below 1 after the first; or the value is not finite.
- **Method:** It works from the last term back to the first, with one division for each term.


Swift calls:

- `cfValue(_ terms: [Int64]) throws -> Double`.
- `cfValueF32(_ terms: [Int64]) throws -> Float`.

### bestRational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Inputs:** `x`: the number to approximate (`Float` or `Double`, no unit). It must be finite. `max_den`: the largest denominator allowed (whole number). It must be from 1 up to 2^31.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.


Swift calls:

- `bestRational(_ x: Double, maxDen: UInt32) throws -> Rational`.
- `bestRational(_ x: Float, maxDen: UInt32) throws -> Rational`.

### rationalWithin
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Inputs:** `x`: the number to approximate (`Float` or `Double`, no unit). It must be finite. `tol`: the largest error that you accept, same type as `x`. It must be finite and from 2^-30 to 2^30.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.


Swift calls:

- `rationalWithin(_ x: Double, tol: Double) throws -> Rational`.
- `rationalWithin(_ x: Float, tol: Float) throws -> Rational`.

### sqrtCf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Inputs:** `n`: the whole number (0 to 2^64 minus 1). `terms`: a list that the function fills with the repeating terms. It may be empty or short.
- **Result:** the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.
- **It fails when:** it never fails. A short `terms` list only means that some terms are not written.
- **Method:** It uses the exact integer steps of the continued fraction of a square root.


Swift calls:

- `sqrtCf(_ n: UInt64, terms: inout [UInt64]) throws -> SquareRoot`.

### pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Inputs:** `n`: the whole number in the equation (0 to 2^64 minus 1). It must not be a perfect square.
- **Result:** the pair (x, y), the smallest solution with y above 0.
- **It fails when:** `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number.
- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.


Swift calls:

- `pell(_ n: UInt64) throws -> Pell`.

### pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Inputs:** `c`: the series factors, from the lowest power up (`Float` or `Double`, no unit). It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. `num`: a list for the top polynomial. It must not be empty. `den`: a list for the bottom polynomial. It must not be empty. `work`: a scratch list. It needs at least M times (M + 1) entries.
- **Result:** nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **It fails when:** `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite.
- **Method:** It solves a small set of linear equations by Gaussian elimination.


Swift calls:

- `pade(_ c: [Double], num: inout [Double], den: inout [Double], work: inout [Double]) throws`.
- `pade(_ c: [Float], num: inout [Float], den: inout [Float], work: inout [Float]) throws`.

### padeEval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Inputs:** `num`: the top polynomial factors, from the lowest power up. It must be finite and not empty. `den`: the bottom polynomial factors, from the lowest power up. It must be finite and not empty. `x`: the point (same type, no unit). It must be finite.
- **Result:** the value of the top divided by the bottom at `x`.
- **It fails when:** `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite.
- **Method:** It computes both polynomials with Horner's rule and divides.


Swift calls:

- `padeEval(_ num: [Double], den: [Double], x: Double) throws -> Double`.
- `padeEval(_ num: [Float], den: [Float], x: Float) throws -> Float`.

### pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Inputs:** `x`: the numbers (`Float` or `Double`, no unit). There must be 2 to 8, all finite. `max_coeff`: the largest whole-number factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `rel`: a list for the answer. It must have one entry for each number in `x`.
- **Result:** the count of steps that the search took. `rel` holds the whole-number factors.
- **It fails when:** `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps.
- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.


Swift calls:

- `pslq(_ x: [Double], maxCoeff: Int64, maxIter: UInt32, rel: inout [Int64]) throws -> Int`.
- `pslq(_ x: [Float], maxCoeff: Int64, maxIter: UInt32, rel: inout [Int64]) throws -> Int`.

### lllReduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Inputs:** `basis`: the vectors, one after the other, as whole numbers. Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. `dim`: the length of each vector. It must be from 1 to 8.
- **Result:** the count of swaps made. `basis` holds the reduced vectors.
- **It fails when:** `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows.
- **Method:** It runs the LLL method with exact whole numbers.


Swift calls:

- `lllReduce(_ basis: inout [Int64], dim: Int) throws -> Int`.

### constant
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.
- **Inputs:** `c`: the name of the constant, from the list `Constant`: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`.
- **Result:** the constant as `Float` or `Double`, as you choose.
- **It fails when:** it never fails.
- **Method:** It reads a table of values that were set once, and rounds to the type that you choose.


Swift calls:

- `constant(_ c: Int32) throws -> Double`.
- `constantF32(_ c: Int32) throws -> Float`.

### constantDd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.
- **Inputs:** `c`: the name of the constant, from the list `Constant` (see `constant`).
- **Result:** two `Double` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`.
- **It fails when:** it never fails.
- **Method:** It reads a table of values that were set once. `hi` is the nearest `Double` and `lo` is the rest.


Swift calls:

- `constantDd(_ c: Int32) throws -> DoubleDouble`.

### findPoly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Inputs:** `x`: the number (`Float` or `Double`, no unit). It must be finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors, from the lowest power up. It must have 2 to 8 entries. The length sets the highest power plus 1.
- **Result:** nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.
- **It fails when:** `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits.
- **Method:** It runs PSLQ on the powers of `x`.


Swift calls:

- `findPoly(_ x: Double, maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws`.
- `findPoly(_ x: Float, maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws`.

### identifyLinear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Inputs:** `x`: the number (`Float` or `Double`, no unit). It must be finite. `basis`: the known numbers. There must be 1 to 7, all finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors. It must have one entry for `x` and one for each known number, so 2 to 8 entries.
- **Result:** nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.
- **It fails when:** `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`.
- **Method:** It runs PSLQ on `x` followed by the caller's known numbers.


Swift calls:

- `identifyLinear(_ x: Double, basis: [Double], maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws`.
- `identifyLinear(_ x: Float, basis: [Float], maxCoeff: Int64, maxIter: UInt32, coeffs: inout [Int64]) throws`.

### hermiteNormalForm
**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.
- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20.
- **Result:** rank: whole number, independent row count; a: list of whole numbers, standard row form. All entries have no unit.
- **It fails when:** invalid_input: wrong shape or entry above 2^20; correct cols and a. no_value: integer overflow; use smaller entries.
- **Method:** It uses Euclid division on rows and makes each pivot positive.


Swift calls:

- `hermiteNormalForm(_ a: inout [Int64], cols: Int) throws -> Int`.
- `hermiteNormalFormF32(_ a: inout [Int64], cols: Int) throws -> Int`.

### smithNormalForm
**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.
- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. `diag`: At least min(rows, cols) entries. 
- **Result:** rank: whole number, nonzero factor count; diag: list of whole numbers, positive factors dividing the next, then zeros; a: list of whole numbers, overwritten work matrix. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short diag; correct the matrix and provide min(rows, cols) output entries. no_value: integer overflow; use smaller entries.
- **Method:** It uses checked Euclid row and column steps.


Swift calls:

- `smithNormalForm(_ a: inout [Int64], cols: Int, diag: inout [Int64]) throws -> Int`.
- `smithNormalFormF32(_ a: inout [Int64], cols: Int, diag: inout [Int64]) throws -> Int`.

### integerKernel
**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.
- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `kernel`: At least cols * cols entries. 
- **Result:** rank: whole number, kernel dimension; kernel: list of whole numbers, first rank * cols entries form a row basis, remaining entries zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short kernel; meet rows + cols <= 8 and provide cols squared entries. no_value: integer overflow; use smaller entries.
- **Method:** It uses Hermite form of the transposed matrix with an identity matrix.


Swift calls:

- `integerKernel(_ a: [Int64], cols: Int, kernel: inout [Int64]) throws -> Int`.
- `integerKernelF32(_ a: [Int64], cols: Int, kernel: inout [Int64]) throws -> Int`.

### solveInteger
**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.
- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `b`: One entry per row; abs(entry) <= 2^20. `x`: At least cols entries. 
- **Result:** One integer solution, one entry per column; extra entries are zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries, wrong b length or short x; correct the listed limits. no_value: integer overflow or no integer solution; reduce entries or change the equation.
- **Method:** It uses Hermite form and checked substitution.


Swift calls:

- `solveInteger(_ a: [Int64], cols: Int, b: [Int64], x: inout [Int64]) throws`.
- `solveIntegerF32(_ a: [Int64], cols: Int, b: [Int64], x: inout [Int64]) throws`.

### seriesReciprocal
**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be nonzero. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence for a product equal to one.


Swift calls:

- `seriesReciprocal(_ f: [Double], out: inout [Double]) throws`.
- `seriesReciprocal(_ f: [Float], out: inout [Float]) throws`.

### seriesExp
**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence from the derivative of exp(f).


Swift calls:

- `seriesExp(_ f: [Double], out: inout [Double]) throws`.
- `seriesExp(_ f: [Float], out: inout [Float]) throws`.

### seriesLog
**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be positive. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence from f times the derivative of log(f).


Swift calls:

- `seriesLog(_ f: [Double], out: inout [Double]) throws`.
- `seriesLog(_ f: [Float], out: inout [Float]) throws`.

### quadraticCf
**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.
- **Inputs:** `p`: abs(p) <= 2^20. `q`: Nonzero; abs(q) <= 2^20; divides d - p*p. `d`: Nonsquare; at most 2^40. `terms`: May be empty or short. 
- **Result:** n: whole number, prefix length; period: whole number, repeating length; terms: list of whole numbers, prefix then period, including the integer part, truncated to capacity. Unused entries remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square or large d, invalid p or q, or q does not divide d - p*p; correct those values.
- **Method:** It uses exact complete quotients and cycle detection.


Swift calls:

- `quadraticCf(_ p: Int64, _ q: Int64, d: UInt64, terms: inout [Int64]) throws -> Quadratic`.
- `quadraticCfF32(_ p: Int64, _ q: Int64, d: UInt64, terms: inout [Int64]) throws -> Quadratic`.

### pellNegative
**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: n is square; choose nonsquare n. no_value: the period is even or a coordinate overflows; choose another n or a wider external method.
- **Method:** It uses the odd square-root period and its convergents.


Swift calls:

- `pellNegative(_ n: UInt64) throws -> Pell`.
- `pellNegativeF32(_ n: UInt64) throws -> Pell`.

### pellNth
**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `k`: 1 through 2^32 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or k is zero; choose nonsquare n and positive k. no_value: a coordinate overflows; reduce k or choose another n.
- **Method:** It raises the fundamental Pell unit to power k by repeated squaring.


Swift calls:

- `pellNth(_ n: UInt64, k: UInt32) throws -> Pell`.
- `pellNthF32(_ n: UInt64, k: UInt32) throws -> Pell`.

### pellGeneral
**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `c`: 0 < c*c < n. `out`: Storage for solution pairs. It may be empty or short.
- **Result:** count: whole number, full count of primitive pairs; out: list of coordinate pairs, up to the output capacity; each pair has whole-number x and y coordinates. Unused pairs remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square n or c fails 0 < c*c < n; correct n or c. no_value: the fundamental solution or an intermediate value overflows; choose smaller inputs.
- **Method:** It checks convergents below the fundamental positive Pell solution.


Swift calls:

- `pellGeneral(_ n: UInt64, c: Int64, out: inout [UInt64]) throws -> Int`.
- `pellGeneralF32(_ n: UInt64, c: Int64, out: inout [UInt64]) throws -> Int`.

### pellGeneralNext
**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `x`: 0 through 2^64 - 1; residual and primitivity are not checked. `y`: 1 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or y is zero; use nonsquare n and positive y. no_value: the fundamental solution or successor overflows; choose smaller inputs.
- **Method:** It multiplies the pair by the fundamental positive Pell unit.


Swift calls:

- `pellGeneralNext(_ n: UInt64, x: UInt64, y: UInt64) throws -> Pell`.
- `pellGeneralNextF32(_ n: UInt64, x: UInt64, y: UInt64) throws -> Pell`.

### fareyNeighbors
**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.
- **Inputs:** `p`: abs(p) <= 2^31; coprime to q. `q`: 1 through 2^31. `n`: q through 2^31.
- **Result:** p1: whole number and q1: whole number, left numerator and denominator; p2: whole number and q2: whole number, right numerator and denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail or p and q are not coprime; reduce the fraction and correct the bounds.
- **Method:** It uses a modular inverse and determinant-one neighboring fractions.


Swift calls:

- `fareyNeighbors(_ p: Int64, _ q: UInt32, n: UInt32) throws -> Neighbors`.
- `fareyNeighborsF32(_ p: Int64, _ q: UInt32, n: UInt32) throws -> Neighbors`.

### simplestBetween
**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.
- **Inputs:** `p1`: abs(p1) <= 2^31; coprime to q1. `q1`: 1 through 2^31. `p2`: abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. `q2`: 1 through 2^31.
- **Result:** p and q: whole numbers, numerator and positive denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail, fractions are not reduced or endpoints are not ordered; reduce and order them.
- **Method:** It uses exact continued-fraction interval steps.


Swift calls:

- `simplestBetween(_ p1: Int64, _ q1: UInt32, _ p2: Int64, _ q2: UInt32) throws -> Rational`.
- `simplestBetweenF32(_ p1: Int64, _ q1: UInt32, _ p2: Int64, _ q2: UInt32) throws -> Rational`.

### errorKind
`errorKind(_ code: Int32)` returns the `ExpmathErrorKind` of an encoded C error.
This helper is for users who also call C; ordinary Swift calls throw an error.

### errorKindName
`errorKindName(_ code: Int32)` returns the C error name, such as `invalid_input`.

### version
`version()` returns the C library version as a string.

## Constant codes

Use `ExpmathConstant.pi` (0), `e` (1), `ln2` (2), `ln10` (3), `sqrt2` (4),
`sqrt3` (5), `goldenRatio` (6), `eulerGamma` (7), `catalan` (8), `zeta3` (9),
`khinchin` (10) and `glaisher` (11). `constantF32(_:)` returns a `Float`.
`constantDd(_:)` returns a `DoubleDouble`; add `hi` and `lo` to get the number.

## Release notes

- 0.1.2: Swift 6 package for Linux over the C library, with functions that throw,
  `Double` and `Float` forms, and structured errors. The parts for iPhone and Mac
  are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
