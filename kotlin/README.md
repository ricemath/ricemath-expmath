# ricemath-expmath for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

`ricemath-expmath` helps you find simple number patterns. It works with continued
fractions, rational approximations, Pell equations, power series, integer relations,
small integer matrices, and mathematical constants. This Kotlin package is a thin layer over the
[Java package](../java/README.md). It adds named and default arguments and results with field names.
It does no calculation and makes no native call of its own.

It runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-expmath</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
repositories { mavenCentral() }
dependencies { implementation 'com.ricemath:ricemath-expmath:0.1.2' }
```

If the registry does not have this version, build it from the source:
You need a JDK 22 or later, `kotlinc`, and a copy of this repository:

```sh
cargo build --release -p ricemath-expmath-capi
mkdir -p build/java build/kotlin
javac --release 22 -d build/java java/src/main/java/com/ricemath/expmath/*.java
kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin/com/ricemath/expmath/kotlin/*.kt
```

Compile your program with `kotlinc -cp build/java:build/kotlin`. Run it with the files of the
Kotlin standard library (`kotlin-stdlib.jar`, in the `lib` folder of your Kotlin install), and name the C library
with the system property `ricemath.expmath.lib`:

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.expmath.lib="$PWD/target/release/libricemath_expmath_capi.so" \
  -cp .:build/java:build/kotlin:/path/to/kotlin-stdlib.jar ExampleKt
```

The file name of the C library is `libricemath_expmath_capi.so` on Linux,
`libricemath_expmath_capi.dylib` on macOS, and `ricemath_expmath_capi.dll` on Windows.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.expmath.ExpmathException
import com.ricemath.expmath.kotlin.Expmath

fun main() {
    val fraction = Expmath.bestRational(Math.PI, maxDen = 113)
    println("${fraction.p}/${fraction.q}")
    val solution = Expmath.pell(2)
    println("${solution.x}, ${solution.y}")
    try {
        Expmath.bestRational(Double.NaN, 113)
    } catch (error: ExpmathException) {
        println("${error.kind}: ${error.field}")
    }
}
```

Output:

```text
355/113
3, 2
INVALID_INPUT: x
```

## Errors and numbers

A C error is an `ExpmathException`. Its `kind` is one of `INVALID_INPUT`, `NO_VALUE`,
`NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field` names the input and `reason` explains the failure.
`position` is the zero-based C argument position; -1 means that no parameter applies.
The message holds the kind, the field and the reason. The program can go on after an error.

All inputs and results have no unit. `Double` is the 64-bit form and `Float` is the 32-bit form.
A `Float` argument or array selects the 32-bit call. When a function has no floating-point input,
the 32-bit call has the suffix `F32`. Whole numbers are `Long`. Arrays that you give are filled by the
function; use a separate array for each call that runs at the same time.

No function of this library returns a standard deviation or an uncertain value, so there is no
note of uncertainty to read. Each result is the value that the function states.
The library has no `bulk` call and no `batch` call in its C header.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

These C forms have no Kotlin call: `cf_terms_ratio`, `cf_terms_i64`,
`find_poly_ratio`, `find_poly_i64`, `best_rational_ratio`, `best_rational_i64`,
`rational_within_ratio`, `rational_within_i64`, and `constant_dd_f32`.
The forms of this language come with its own task. The existing `Double`, `Float`,
and `Long` calls keep the input and result types shown below.

## Functions

The table shows each Kotlin call with its inputs and its result. A `Float` form shares the line of
its `Double` form. Defaults: `maxDen` is 1000, `tol` is 1e-6, `maxCoeff` is 1000 and `maxIter` is 10000.

| Kotlin call | Inputs (units) | Result (unit) |
| --- | --- | --- |
| `constant(c: Constant)`: `Double` | `c`: the name of the constant, from the list `Constant`: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`. | the constant as `f32` or `f64`, as you choose. |
| `constantF32(c: Constant)`: `Float` | `c`: the name of the constant, from the list `Constant`: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`. | the constant as `f32` or `f64`, as you choose. |
| `constantDd(c: Constant)`: `DoubleDouble` | `c`: the name of the constant, from the list `Constant` (see `constant`). | two `f64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`. |
| `cfTerms(x: Double, terms: LongArray)`: `Terms` | `x`: the number to expand (`f32` or `f64`, no unit). It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. `terms`: an empty list that the function fills. It must have room for at least 1 term. | the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short. Float form: same name with `Float` arguments. |
| `convergents(terms: LongArray, p: LongArray, q: LongArray)` | `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. `p`: a list for the numerators. It must have one entry for each term. `q`: a list for the denominators. It must have one entry for each term. | nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term. |
| `cfValue(terms: LongArray)`: `Double` | `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. | the value as `f32` or `f64`, as you choose. |
| `cfValueF32(terms: LongArray)`: `Float` | `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. | the value as `f32` or `f64`, as you choose. |
| `bestRational(x: Double, maxDen: Long = 1000)`: `Rational` | `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `max_den`: the largest denominator allowed (whole number). It must be from 1 up to 2^31. | the numerator and the denominator, as a pair of whole numbers. Float form: same name with `Float` arguments. |
| `rationalWithin(x: Double, tol: Double = 1e-6)`: `Rational` | `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `tol`: the largest error that you accept, same type as `x`. It must be finite and from 2^-30 to 2^30. | the numerator and the denominator, as a pair of whole numbers. Float form: same name with `Float` arguments. |
| `sqrtCf(n: Long, terms: LongArray = LongArray(0))`: `SquareRoot` | `n`: the whole number (0 to 2^64 minus 1). `terms`: a list that the function fills with the repeating terms. It may be empty or short. | the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period. |
| `pell(n: Long)`: `Pell` | `n`: the whole number in the equation (0 to 2^64 minus 1). It must not be a perfect square. | the pair (x, y), the smallest solution with y above 0. |
| `pellNegative(n: Long)`: `Pell` | `n`: Nonsquare; 2 through 2^64 - 1. | x and y: whole numbers, solution coordinates. All entries have no unit. |
| `pellNegativeF32(n: Long)`: `Pell` | `n`: Nonsquare; 2 through 2^64 - 1. | x and y: whole numbers, solution coordinates. All entries have no unit. |
| `pellNth(n: Long, k: Long)`: `Pell` | `n`: Nonsquare; 2 through 2^64 - 1. `k`: 1 through 2^32 - 1. | x and y: whole numbers, solution coordinates. All entries have no unit. |
| `pellNthF32(n: Long, k: Long)`: `Pell` | `n`: Nonsquare; 2 through 2^64 - 1. `k`: 1 through 2^32 - 1. | x and y: whole numbers, solution coordinates. All entries have no unit. |
| `pellGeneralNext(n: Long, x: Long, y: Long)`: `Pell` | `n`: Nonsquare; 2 through 2^64 - 1. `x`: 0 through 2^64 - 1; residual and primitivity are not checked. `y`: 1 through 2^64 - 1. | x and y: whole numbers, solution coordinates. All entries have no unit. |
| `pellGeneralNextF32(n: Long, x: Long, y: Long)`: `Pell` | `n`: Nonsquare; 2 through 2^64 - 1. `x`: 0 through 2^64 - 1; residual and primitivity are not checked. `y`: 1 through 2^64 - 1. | x and y: whole numbers, solution coordinates. All entries have no unit. |
| `pellGeneral(n: Long, c: Long, out: LongArray)`: `Long` | `n`: Nonsquare; 2 through 2^64 - 1. `c`: 0 < c*c < n. `out`: Storage for solution pairs. It may be empty or short. | count: whole number, full count of primitive pairs; out: list of coordinate pairs, up to the output capacity; each pair has whole-number x and y coordinates. Unused pairs remain unchanged. All entries have no unit. |
| `pellGeneralF32(n: Long, c: Long, out: LongArray)`: `Long` | `n`: Nonsquare; 2 through 2^64 - 1. `c`: 0 < c*c < n. `out`: Storage for solution pairs. It may be empty or short. | count: whole number, full count of primitive pairs; out: list of coordinate pairs, up to the output capacity; each pair has whole-number x and y coordinates. Unused pairs remain unchanged. All entries have no unit. |
| `pade(c: DoubleArray, num: DoubleArray, den: DoubleArray, work: DoubleArray)` | `c`: the series factors, from the lowest power up (`f32` or `f64`, no unit). It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. `num`: a list for the top polynomial. It must not be empty. `den`: a list for the bottom polynomial. It must not be empty. `work`: a scratch list. It needs at least M times (M + 1) entries. | nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1. Float form: same name with `Float` arguments. |
| `padeEval(num: DoubleArray, den: DoubleArray, x: Double)`: `Double` | `num`: the top polynomial factors, from the lowest power up. It must be finite and not empty. `den`: the bottom polynomial factors, from the lowest power up. It must be finite and not empty. `x`: the point (same type, no unit). It must be finite. | the value of the top divided by the bottom at `x`. Float form: same name with `Float` arguments. |
| `pslq(x: DoubleArray, rel: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000)`: `Long` | `x`: the numbers (`f32` or `f64`, no unit). There must be 2 to 8, all finite. `max_coeff`: the largest whole-number factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `rel`: a list for the answer. It must have one entry for each number in `x`. | the count of steps that the search took. `rel` holds the whole-number factors. Float form: same name with `Float` arguments. |
| `lllReduce(basis: LongArray, dim: Long)`: `Long` | `basis`: the vectors, one after the other, as whole numbers. Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. `dim`: the length of each vector. It must be from 1 to 8. | the count of swaps made. `basis` holds the reduced vectors. |
| `findPoly(x: Double, coeffs: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000)` | `x`: the number (`f32` or `f64`, no unit). It must be finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors, from the lowest power up. It must have 2 to 8 entries. The length sets the highest power plus 1. | nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2. Float form: same name with `Float` arguments. |
| `identifyLinear(x: Double, basis: DoubleArray, coeffs: LongArray, maxCoeff: Long = 1000, maxIter: Long = 10000)` | `x`: the number (`f32` or `f64`, no unit). It must be finite. `basis`: the known numbers. There must be 1 to 7, all finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors. It must have one entry for `x` and one for each known number, so 2 to 8 entries. | nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero. Float form: same name with `Float` arguments. |
| `seriesReciprocal(f: DoubleArray, out: DoubleArray)` | `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be nonzero. `out`: 1 through 32 entries. `out_len`: 1 through 32. | The requested count of series coefficients in increasing powers. All entries have no unit. Float form: same name with `Float` arguments. |
| `seriesExp(f: DoubleArray, out: DoubleArray)` | `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. `out`: 1 through 32 entries. `out_len`: 1 through 32. | The requested count of series coefficients in increasing powers. All entries have no unit. Float form: same name with `Float` arguments. |
| `seriesLog(f: DoubleArray, out: DoubleArray)` | `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be positive. `out`: 1 through 32 entries. `out_len`: 1 through 32. | The requested count of series coefficients in increasing powers. All entries have no unit. Float form: same name with `Float` arguments. |
| `hermiteNormalForm(a: LongArray, cols: Long)`: `Long` | `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. | rank: whole number, independent row count; a: list of whole numbers, standard row form. All entries have no unit. |
| `hermiteNormalFormF32(a: LongArray, cols: Long)`: `Long` | `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. | rank: whole number, independent row count; a: list of whole numbers, standard row form. All entries have no unit. |
| `smithNormalForm(a: LongArray, cols: Long, diag: LongArray)`: `Long` | `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. `diag`: At least min(rows, cols) entries.  | rank: whole number, nonzero factor count; diag: list of whole numbers, positive factors dividing the next, then zeros; a: list of whole numbers, overwritten work matrix. All entries have no unit. |
| `smithNormalFormF32(a: LongArray, cols: Long, diag: LongArray)`: `Long` | `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. `diag`: At least min(rows, cols) entries.  | rank: whole number, nonzero factor count; diag: list of whole numbers, positive factors dividing the next, then zeros; a: list of whole numbers, overwritten work matrix. All entries have no unit. |
| `integerKernel(a: LongArray, cols: Long, kernel: LongArray)`: `Long` | `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `kernel`: At least cols * cols entries.  | rank: whole number, kernel dimension; kernel: list of whole numbers, first rank * cols entries form a row basis, remaining entries zero. All entries have no unit. |
| `integerKernelF32(a: LongArray, cols: Long, kernel: LongArray)`: `Long` | `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `kernel`: At least cols * cols entries.  | rank: whole number, kernel dimension; kernel: list of whole numbers, first rank * cols entries form a row basis, remaining entries zero. All entries have no unit. |
| `solveInteger(a: LongArray, cols: Long, b: LongArray, x: LongArray)` | `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `b`: One entry per row; abs(entry) <= 2^20. `x`: At least cols entries.  | One integer solution, one entry per column; extra entries are zero. All entries have no unit. |
| `solveIntegerF32(a: LongArray, cols: Long, b: LongArray, x: LongArray)` | `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `b`: One entry per row; abs(entry) <= 2^20. `x`: At least cols entries.  | One integer solution, one entry per column; extra entries are zero. All entries have no unit. |
| `simplestBetween(p1: Long, q1: Long, p2: Long, q2: Long)`: `Rational` | `p1`: abs(p1) <= 2^31; coprime to q1. `q1`: 1 through 2^31. `p2`: abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. `q2`: 1 through 2^31. | p and q: whole numbers, numerator and positive denominator. All entries have no unit. |
| `simplestBetweenF32(p1: Long, q1: Long, p2: Long, q2: Long)`: `Rational` | `p1`: abs(p1) <= 2^31; coprime to q1. `q1`: 1 through 2^31. `p2`: abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. `q2`: 1 through 2^31. | p and q: whole numbers, numerator and positive denominator. All entries have no unit. |
| `fareyNeighbors(p: Long, q: Long, n: Long)`: `Neighbors` | `p`: abs(p) <= 2^31; coprime to q. `q`: 1 through 2^31. `n`: q through 2^31. | p1: whole number and q1: whole number, left numerator and denominator; p2: whole number and q2: whole number, right numerator and denominator. All entries have no unit. |
| `fareyNeighborsF32(p: Long, q: Long, n: Long)`: `Neighbors` | `p`: abs(p) <= 2^31; coprime to q. `q`: 1 through 2^31. `n`: q through 2^31. | p1: whole number and q1: whole number, left numerator and denominator; p2: whole number and q2: whole number, right numerator and denominator. All entries have no unit. |
| `quadraticCf(p: Long, q: Long, d: Long, terms: LongArray)`: `Quadratic` | `p`: abs(p) <= 2^20. `q`: Nonzero; abs(q) <= 2^20; divides d - p*p. `d`: Nonsquare; at most 2^40. `terms`: May be empty or short.  | n: whole number, prefix length; period: whole number, repeating length; terms: list of whole numbers, prefix then period, including the integer part, truncated to capacity. Unused entries remain unchanged. All entries have no unit. |
| `quadraticCfF32(p: Long, q: Long, d: Long, terms: LongArray)`: `Quadratic` | `p`: abs(p) <= 2^20. `q`: Nonzero; abs(q) <= 2^20; divides d - p*p. `d`: Nonsquare; at most 2^40. `terms`: May be empty or short.  | n: whole number, prefix length; period: whole number, repeating length; terms: list of whole numbers, prefix then period, including the integer part, truncated to capacity. Unused entries remain unchanged. All entries have no unit. |
| `version()` | none | the version text of the C library (text, no unit). |
| `errorKind(code)` | `code`: the C error code (whole number, no unit). | the `ExpmathException.Kind`. |
| `errorKindName(code)` | `code`: the C error code (whole number, no unit). | the name of the kind (text). |

The sections below give the use of the main functions.

### constant
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.

### constant_dd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

### cf_terms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

### cf_value
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

### convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

### find_poly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

### identify_linear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

### lll_reduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

### pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

### pade_eval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

### pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

### pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

### sqrt_cf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

### best_rational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

### rational_within
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

## Release notes

Version 0.1.2 is the first Kotlin layer. Use the Maven or Gradle install command above. If the registry does not have this version, build it from the source.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
