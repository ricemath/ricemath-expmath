# ricemath-expmath for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md)

`ricemath-expmath` helps you find simple number patterns. It works with continued
fractions, rational approximations, Pell equations, power series, integer relations,
small integer matrices, and mathematical constants. It is for Java users who do
engineering and scientific calculations.

## Install

Use a JDK version 22 or later. There are no third-party Java dependencies.

Until then, build it from the source. Use a copy of this repository:

```sh
cargo build --release -p ricemath-expmath-capi
mkdir -p build/classes
javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')
jar --create --file build/ricemath-expmath.jar -C build/classes .
```

Then run your program with the jar and name the C library with the system property
`ricemath.expmath.lib`:

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.expmath.lib="$PWD/target/release/libricemath_expmath_capi.so" -cp .:build/ricemath-expmath.jar Example
```

Use the file name for your system (see below). The jar from the source has no C library inside.

When the package is on Maven Central, this command installs it. The jar then includes the
C library, so you do not need a separate C installation. Add this dependency:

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

Run with `--enable-native-access=ALL-UNNAMED`. For example, with the jar on disk:

```sh
javac --release 22 -cp ricemath-expmath-0.1.2.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp .:ricemath-expmath-0.1.2.jar Example
```

On Windows, use `;` instead of `:` in the class path.

| Operating system | Process architecture | Jar resource folder |
| --- | --- | --- |
| Linux (glibc, Ubuntu 24.04 or compatible) | x86_64 | `native/linux-x86_64` |
| Linux (glibc, Ubuntu 24.04 or compatible) | aarch64 | `native/linux-aarch64` |
| macOS | x86_64 | `native/macos-x86_64` |
| macOS | aarch64 | `native/macos-aarch64` |
| Windows | x86_64 | `native/windows-x86_64` |

The release matrix matches the C archives. Windows aarch64 is not bundled.
The loader recognizes `amd64`, `x64`, and `x86_64` as x86_64, and `arm64`
and `aarch64` as aarch64. macOS names include `Mac OS X` and `Darwin`.
It extracts the matching library into a private process temporary folder,
closes the native lookup at JVM shutdown, and removes the library and folder.
Abrupt termination can prevent shutdown cleanup.

The loader tries these locations in order:

1. The file set by the system property `ricemath.expmath.lib`.
2. The file set by the environment variable `RICEMATH_EXPMATH_LIB`.
3. A jar resource at `/native/<os>-<arch>/<filename>`, then legacy `/native/<filename>`.
4. The system library path (`java.library.path`).

The file name is `libricemath_expmath_capi.so` on Linux,
`libricemath_expmath_capi.dylib` on macOS, or `ricemath_expmath_capi.dll` on Windows.
If loading fails, the error names the normalized platform and the override property.
For an unbundled platform, build the C library and pass
`-Dricemath.expmath.lib=/absolute/path/to/library`.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.expmath.Expmath;
import com.ricemath.expmath.ExpmathException;

public class Example {
    public static void main(String[] args) {
        var fraction = Expmath.bestRational(Math.PI, 113);
        System.out.println(fraction.p() + "/" + fraction.q());
        var solution = Expmath.pell(2);
        System.out.println(solution.x() + ", " + solution.y());
        try {
            Expmath.bestRational(Double.NaN, 113);
        } catch (ExpmathException error) {
            System.out.println(error.kind + ": " + error.field);
        }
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

Catch `ExpmathException` for a C error. Its `kind` is an enum: `INVALID_INPUT`,
`NO_VALUE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`. `field` names the input,
`reason` explains the failure, and `position` gives the zero-based C argument
position, including hidden length and output arguments. A position of -1 means
that no parameter applies. `set` holds validity bits for `expected`, `found`,
`index`, `expectedValue`, and `foundValue`. Those five fields and `set` are zero
in the current C library. The message contains the kind, field, and reason.
The process can continue after an error. No status code is returned to the caller.
A Java null array throws `NullPointerException`. An integer that cannot fit its
C argument throws `IllegalArgumentException` before the native call.

All inputs and results are unitless. `double` is the 64-bit floating-point form;
`float` is the 32-bit form. A float argument or array selects the float overload.
When no floating-point input exists, the 32-bit method has an `F32` suffix.
Signed 64-bit integers use `long`. Unsigned 32-bit values use `long` from 0 through
4294967295. Unsigned 64-bit values use the bits of a `long`; use
`Long.parseUnsignedLong` and `Long.toUnsignedString` for values above 2^63 - 1.
Counts use nonnegative `long` values. Java arrays have Java's normal length limit.

Array arguments hold the buffers that each function fills. Native writes are
copied back, including partial writes when the C library reports an error.
Every call closes its confined arena before it returns. Returned records and
arrays keep no native memory. Calls from different threads use separate storage;
use separate mutable arrays for simultaneous calls.

The header has no callback parameters, so no callback interface is needed.
Every exported C function has a Java method. There are no excluded C exports.
Rust-only functions without a C export are not part of this package.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Functions

### cfTerms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Inputs:** `x`: the number to expand (`f32` or `f64`, no unit). It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. `terms`: an empty list that the function fills. It must have room for at least 1 term.
- **Result:** the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.
- **It fails when:** `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number.
- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps with 128-bit whole numbers.

Java calls:

- `cfTerms(double x, long[] terms)` returns `Terms`.
- `cfTerms(float x, long[] terms)` returns `Terms`.

### convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. `p`: a list for the numerators. It must have one entry for each term. `q`: a list for the denominators. It must have one entry for each term.
- **Result:** nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.
- **It fails when:** `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number.
- **Method:** It uses the rule that each new numerator and denominator is the term times the last one, plus the one before.

Java calls:

- `convergents(long[] terms, long[] p, long[] q)` returns `void`.

### cfValue
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more.
- **Result:** the value as `f32` or `f64`, as you choose.
- **It fails when:** `terms` is empty or has a term below 1 after the first; or the value is not finite.
- **Method:** It works from the last term back to the first, with one division for each term.

Java calls:

- `cfValue(long[] terms)` returns `double`.
- `cfValueF32(long[] terms)` returns `float`.

### bestRational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Inputs:** `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `max_den`: the largest denominator allowed (whole number). It must be from 1 up to 2^31.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

Java calls:

- `bestRational(double x, long maxDen)` returns `Rational`.
- `bestRational(float x, long maxDen)` returns `Rational`.

### rationalWithin
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Inputs:** `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `tol`: the largest error that you accept, same type as `x`. It must be finite and from 2^-30 to 2^30.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

Java calls:

- `rationalWithin(double x, double tol)` returns `Rational`.
- `rationalWithin(float x, float tol)` returns `Rational`.

### sqrtCf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Inputs:** `n`: the whole number (0 to 2^64 minus 1). `terms`: a list that the function fills with the repeating terms. It may be empty or short.
- **Result:** the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.
- **It fails when:** it never fails. A short `terms` list only means that some terms are not written.
- **Method:** It uses the exact integer steps of the continued fraction of a square root.

Java calls:

- `sqrtCf(long n, long[] terms)` returns `SquareRoot`.

### pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Inputs:** `n`: the whole number in the equation (0 to 2^64 minus 1). It must not be a perfect square.
- **Result:** the pair (x, y), the smallest solution with y above 0.
- **It fails when:** `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number.
- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

Java calls:

- `pell(long n)` returns `Pell`.

### pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Inputs:** `c`: the series factors, from the lowest power up (`f32` or `f64`, no unit). It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. `num`: a list for the top polynomial. It must not be empty. `den`: a list for the bottom polynomial. It must not be empty. `work`: a scratch list. It needs at least M times (M + 1) entries.
- **Result:** nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **It fails when:** `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite.
- **Method:** It solves a small set of linear equations by Gaussian elimination.

Java calls:

- `pade(double[] c, double[] num, double[] den, double[] work)` returns `void`.
- `pade(float[] c, float[] num, float[] den, float[] work)` returns `void`.

### padeEval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Inputs:** `num`: the top polynomial factors, from the lowest power up. It must be finite and not empty. `den`: the bottom polynomial factors, from the lowest power up. It must be finite and not empty. `x`: the point (same type, no unit). It must be finite.
- **Result:** the value of the top divided by the bottom at `x`.
- **It fails when:** `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite.
- **Method:** It computes both polynomials with Horner's rule and divides.

Java calls:

- `padeEval(double[] num, double[] den, double x)` returns `double`.
- `padeEval(float[] num, float[] den, float x)` returns `float`.

### pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Inputs:** `x`: the numbers (`f32` or `f64`, no unit). There must be 2 to 8, all finite. `max_coeff`: the largest whole-number factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `rel`: a list for the answer. It must have one entry for each number in `x`.
- **Result:** the count of steps that the search took. `rel` holds the whole-number factors.
- **It fails when:** `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps.
- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

Java calls:

- `pslq(double[] x, long maxCoeff, long maxIter, long[] rel)` returns `long`.
- `pslq(float[] x, long maxCoeff, long maxIter, long[] rel)` returns `long`.

### lllReduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Inputs:** `basis`: the vectors, one after the other, as whole numbers. Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. `dim`: the length of each vector. It must be from 1 to 8.
- **Result:** the count of swaps made. `basis` holds the reduced vectors.
- **It fails when:** `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows.
- **Method:** It runs the LLL method with exact whole numbers.

Java calls:

- `lllReduce(long[] basis, long dim)` returns `long`.

### constant
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.
- **Inputs:** `c`: the name of the constant, from the list `Constant`: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`.
- **Result:** the constant as `f32` or `f64`, as you choose.
- **It fails when:** it never fails.
- **Method:** It reads a table of values that were set once, and rounds to the type that you choose.

Java calls:

- `constant(int c)` returns `double`.
- `constantF32(int c)` returns `float`.

### constantDd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.
- **Inputs:** `c`: the name of the constant, from the list `Constant` (see `constant`).
- **Result:** two `f64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`.
- **It fails when:** it never fails.
- **Method:** It reads a table of values that were set once. `hi` is the nearest `f64` and `lo` is the rest.

Java calls:

- `constantDd(int c)` returns `DoubleDouble`.

### findPoly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Inputs:** `x`: the number (`f32` or `f64`, no unit). It must be finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors, from the lowest power up. It must have 2 to 8 entries. The length sets the highest power plus 1.
- **Result:** nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.
- **It fails when:** `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits.
- **Method:** It runs PSLQ on the powers of `x`.

Java calls:

- `findPoly(double x, long maxCoeff, long maxIter, long[] coeffs)` returns `void`.
- `findPoly(float x, long maxCoeff, long maxIter, long[] coeffs)` returns `void`.

### identifyLinear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Inputs:** `x`: the number (`f32` or `f64`, no unit). It must be finite. `basis`: the known numbers. There must be 1 to 7, all finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors. It must have one entry for `x` and one for each known number, so 2 to 8 entries.
- **Result:** nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.
- **It fails when:** `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`.
- **Method:** It runs PSLQ on `x` followed by the caller's known numbers.

Java calls:

- `identifyLinear(double x, double[] basis, long maxCoeff, long maxIter, long[] coeffs)` returns `void`.
- `identifyLinear(float x, float[] basis, long maxCoeff, long maxIter, long[] coeffs)` returns `void`.

### hermiteNormalForm
**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.
- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20.
- **Result:** rank: whole number, independent row count; a: list of whole numbers, standard row form. All entries have no unit.
- **It fails when:** invalid_input: wrong shape or entry above 2^20; correct cols and a. no_value: integer overflow; use smaller entries.
- **Method:** It uses Euclid division on rows and makes each pivot positive.

Java calls:

- `hermiteNormalForm(long[] a, long cols)` returns `long`.
- `hermiteNormalFormF32(long[] a, long cols)` returns `long`.

### smithNormalForm
**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.
- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. `diag`: At least min(rows, cols) entries. 
- **Result:** rank: whole number, nonzero factor count; diag: list of whole numbers, positive factors dividing the next, then zeros; a: list of whole numbers, overwritten work matrix. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short diag; correct the matrix and provide min(rows, cols) output entries. no_value: integer overflow; use smaller entries.
- **Method:** It uses checked Euclid row and column steps.

Java calls:

- `smithNormalForm(long[] a, long cols, long[] diag)` returns `long`.
- `smithNormalFormF32(long[] a, long cols, long[] diag)` returns `long`.

### integerKernel
**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.
- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `kernel`: At least cols * cols entries. 
- **Result:** rank: whole number, kernel dimension; kernel: list of whole numbers, first rank * cols entries form a row basis, remaining entries zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short kernel; meet rows + cols <= 8 and provide cols squared entries. no_value: integer overflow; use smaller entries.
- **Method:** It uses Hermite form of the transposed matrix with an identity matrix.

Java calls:

- `integerKernel(long[] a, long cols, long[] kernel)` returns `long`.
- `integerKernelF32(long[] a, long cols, long[] kernel)` returns `long`.

### solveInteger
**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.
- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `b`: One entry per row; abs(entry) <= 2^20. `x`: At least cols entries. 
- **Result:** One integer solution, one entry per column; extra entries are zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries, wrong b length or short x; correct the listed limits. no_value: integer overflow or no integer solution; reduce entries or change the equation.
- **Method:** It uses Hermite form and checked substitution.

Java calls:

- `solveInteger(long[] a, long cols, long[] b, long[] x)` returns `void`.
- `solveIntegerF32(long[] a, long cols, long[] b, long[] x)` returns `void`.

### seriesReciprocal
**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be nonzero. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence for a product equal to one.

Java calls:

- `seriesReciprocal(double[] f, double[] out)` returns `void`.
- `seriesReciprocal(float[] f, float[] out)` returns `void`.

### seriesExp
**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence from the derivative of exp(f).

Java calls:

- `seriesExp(double[] f, double[] out)` returns `void`.
- `seriesExp(float[] f, float[] out)` returns `void`.

### seriesLog
**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).
- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be positive. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.
- **Method:** It uses the coefficient recurrence from f times the derivative of log(f).

Java calls:

- `seriesLog(double[] f, double[] out)` returns `void`.
- `seriesLog(float[] f, float[] out)` returns `void`.

### quadraticCf
**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.
- **Inputs:** `p`: abs(p) <= 2^20. `q`: Nonzero; abs(q) <= 2^20; divides d - p*p. `d`: Nonsquare; at most 2^40. `terms`: May be empty or short. 
- **Result:** n: whole number, prefix length; period: whole number, repeating length; terms: list of whole numbers, prefix then period, including the integer part, truncated to capacity. Unused entries remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square or large d, invalid p or q, or q does not divide d - p*p; correct those values.
- **Method:** It uses exact complete quotients and cycle detection.

Java calls:

- `quadraticCf(long p, long q, long d, long[] terms)` returns `Quadratic`.
- `quadraticCfF32(long p, long q, long d, long[] terms)` returns `Quadratic`.

### pellNegative
**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: n is square; choose nonsquare n. no_value: the period is even or a coordinate overflows; choose another n or a wider external method.
- **Method:** It uses the odd square-root period and its convergents.

Java calls:

- `pellNegative(long n)` returns `Pell`.
- `pellNegativeF32(long n)` returns `Pell`.

### pellNth
**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `k`: 1 through 2^32 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or k is zero; choose nonsquare n and positive k. no_value: a coordinate overflows; reduce k or choose another n.
- **Method:** It raises the fundamental Pell unit to power k by repeated squaring.

Java calls:

- `pellNth(long n, long k)` returns `Pell`.
- `pellNthF32(long n, long k)` returns `Pell`.

### pellGeneral
**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `c`: 0 < c*c < n. `out`: Storage for solution pairs. It may be empty or short.
- **Result:** count: whole number, full count of primitive pairs; out: list of coordinate pairs, up to the output capacity; each pair has whole-number x and y coordinates. Unused pairs remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square n or c fails 0 < c*c < n; correct n or c. no_value: the fundamental solution or an intermediate value overflows; choose smaller inputs.
- **Method:** It checks convergents below the fundamental positive Pell solution.

Java calls:

- `pellGeneral(long n, long c, long[] out)` returns `long`.
- `pellGeneralF32(long n, long c, long[] out)` returns `long`.

### pellGeneralNext
**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.
- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `x`: 0 through 2^64 - 1; residual and primitivity are not checked. `y`: 1 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or y is zero; use nonsquare n and positive y. no_value: the fundamental solution or successor overflows; choose smaller inputs.
- **Method:** It multiplies the pair by the fundamental positive Pell unit.

Java calls:

- `pellGeneralNext(long n, long x, long y)` returns `Pell`.
- `pellGeneralNextF32(long n, long x, long y)` returns `Pell`.

### fareyNeighbors
**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.
- **Inputs:** `p`: abs(p) <= 2^31; coprime to q. `q`: 1 through 2^31. `n`: q through 2^31.
- **Result:** p1: whole number and q1: whole number, left numerator and denominator; p2: whole number and q2: whole number, right numerator and denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail or p and q are not coprime; reduce the fraction and correct the bounds.
- **Method:** It uses a modular inverse and determinant-one neighboring fractions.

Java calls:

- `fareyNeighbors(long p, long q, long n)` returns `Neighbors`.
- `fareyNeighborsF32(long p, long q, long n)` returns `Neighbors`.

### simplestBetween
**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.
- **Inputs:** `p1`: abs(p1) <= 2^31; coprime to q1. `q1`: 1 through 2^31. `p2`: abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. `q2`: 1 through 2^31.
- **Result:** p and q: whole numbers, numerator and positive denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail, fractions are not reduced or endpoints are not ordered; reduce and order them.
- **Method:** It uses exact continued-fraction interval steps.

Java calls:

- `simplestBetween(long p1, long q1, long p2, long q2)` returns `Rational`.
- `simplestBetweenF32(long p1, long q1, long p2, long q2)` returns `Rational`.

### errorKind
`errorKind(int code)` returns the `ExpmathException.Kind` enum for an encoded C error.
This helper is for users who also call C; ordinary Java calls throw an exception.

### errorKindName
`errorKindName(int code)` returns the C error name, such as `invalid_input`.

### version
`version()` returns the C library version as a string.

## Constant codes

Use 0 for pi, 1 for e, 2 for ln 2, 3 for ln 10, 4 for sqrt 2, 5 for sqrt 3,
6 for the golden ratio, 7 for Euler's gamma, 8 for Catalan's constant,
9 for zeta 3, 10 for Khinchin's constant, and 11 for Glaisher's constant.
`constantF32(int c)` returns a `float`. `constantDd(int c)` returns a
`DoubleDouble` record; add `hi()` and `lo()` to interpret the number.

## Release notes

- 0.1.2: Java 22 FFM methods for every C export, with structured errors,
  float and double calls, and independent storage for simultaneous calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
