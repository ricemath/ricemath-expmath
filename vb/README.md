# ricemath-expmath for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

`ricemath-expmath` helps you find simple number patterns. It works with continued
fractions, rational approximations, Pell equations, power series, integer relations,
small integer matrices, and mathematical constants. Visual Basic has no wrapper of its own.
A VB.NET program calls the assembly `RiceMath.Expmath` of the [C# and .NET](../csharp/README.md)
package. This page shows how to do that from Visual Basic.

The page is for VB.NET with .NET 10 or newer. It does not cover VBA in Office. For Excel, read
the page [Excel](../docs/excel.md).

## Install

```sh
dotnet add package RiceMath.Expmath
```

If the registry does not have this version, build it from the source:
You need the .NET SDK 10 or newer, a Rust toolchain, and a copy of this repository:

```sh
cargo build --release -p ricemath-expmath-capi
export RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so"
```

Add a project reference to the C# project in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/ricemath-expmath/csharp/src/RiceMath.Expmath.csproj" />
</ItemGroup>
```

`RICEMATH_EXPMATH_LIB` names the built C library. The file name is
`libricemath_expmath_capi.so` on Linux, `libricemath_expmath_capi.dylib` on macOS, and
`ricemath_expmath_capi.dll` on Windows.

## Complete example

Save this as `Program.vb` in a project that has the reference:

```vb
Imports RiceMath.Expmath

Module Example
    Sub Main()
        Dim fraction As Rational = Expmath.BestRational(Math.PI, 113UI)
        Console.WriteLine("{0}/{1}", fraction.P, fraction.Q)
        Dim solution As PellSolution = Expmath.Pell(2UL)
        Console.WriteLine("{0}, {1}", solution.X, solution.Y)
        Dim value As Double = Expmath.CfValue(New Long() {3L, 7L, 15L, 1L})
        Console.WriteLine(value.ToString("F6", Globalization.CultureInfo.InvariantCulture))
        Try
            Expmath.BestRational(Double.NaN, 113UI)
        Catch failure As ExpmathException
            Console.WriteLine("{0}: {1}", failure.Kind, failure.Field)
        End Try
    End Sub
End Module
```

Output:

```text
355/113
3, 2
3.141593
InvalidInput: x
```

## Errors and numbers

A C error is an `ExpmathException`. Catch it with `Try` and `Catch`. Its `Kind` is one of
`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. `Field` names the input and
`Reason` explains the failure. `Position` is the zero-based C argument position; -1 means that no
parameter applies. The message holds the kind, the field and the reason. The program can go on
after an error.

All inputs and results have no unit. `Double` is the 64-bit form and `Single` is the 32-bit form.
A `Single` argument or array selects the 32-bit call. When a function has no floating-point input,
the 32-bit call has the suffix `F32`. Give a list as an array, such as `New Long() {3L, 7L}`. A
function that fills a list writes into the array that you give; use a separate array for each call
that runs at the same time. Write a whole-number argument with its type, such as `113UI` or `2UL`.

No function of this library returns a standard deviation or an uncertain value, so there is no
note of uncertainty to read. Each result is the value that the function states.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Functions

The table shows each Visual Basic call with its result. The sections below give the use of each
function. The names are the names of the C# assembly.

| Visual Basic call | Result |
| --- | --- |
| `CfTerms(x As Double, terms As Long())` | Terms |
| `CfTerms(x As Single, terms As Long())` | Terms |
| `Convergents(terms As Long(), p As Long(), q As Long())` | nothing (the lists that you give are filled) |
| `CfValue(terms As Long())` | Double |
| `CfValueF32(terms As Long())` | Single |
| `BestRational(x As Double, maxDen As UInteger)` | Rational |
| `BestRational(x As Single, maxDen As UInteger)` | Rational |
| `RationalWithin(x As Double, tol As Double)` | Rational |
| `RationalWithin(x As Single, tol As Single)` | Rational |
| `SqrtCf(n As ULong, terms As ULong())` | SquareRoot |
| `Pell(n As ULong)` | PellSolution |
| `Pade(c As Double(), num As Double(), den As Double(), work As Double())` | nothing (the lists that you give are filled) |
| `Pade(c As Single(), num As Single(), den As Single(), work As Single())` | nothing (the lists that you give are filled) |
| `PadeEval(num As Double(), den As Double(), x As Double)` | Double |
| `PadeEval(num As Single(), den As Single(), x As Single)` | Single |
| `Pslq(x As Double(), maxCoeff As Long, maxIter As UInteger, rel As Long())` | UInteger |
| `Pslq(x As Single(), maxCoeff As Long, maxIter As UInteger, rel As Long())` | UInteger |
| `LllReduce(basis As Long(), dim As Long)` | UInteger |
| `Constant(code As Integer)` | Double |
| `ConstantF32(code As Integer)` | Single |
| `ConstantDd(code As Integer)` | DoubleDouble |
| `FindPoly(x As Double, maxCoeff As Long, maxIter As UInteger, coeffs As Long())` | nothing (the lists that you give are filled) |
| `FindPoly(x As Single, maxCoeff As Long, maxIter As UInteger, coeffs As Long())` | nothing (the lists that you give are filled) |
| `IdentifyLinear(x As Double, basis As Double(), maxCoeff As Long, maxIter As UInteger, coeffs As Long())` | nothing (the lists that you give are filled) |
| `IdentifyLinear(x As Single, basis As Single(), maxCoeff As Long, maxIter As UInteger, coeffs As Long())` | nothing (the lists that you give are filled) |
| `HermiteNormalForm(a As Long(), cols As Long)` | Long |
| `HermiteNormalFormF32(a As Long(), cols As Long)` | Long |
| `SmithNormalForm(a As Long(), cols As Long, diag As Long())` | Long |
| `SmithNormalFormF32(a As Long(), cols As Long, diag As Long())` | Long |
| `IntegerKernel(a As Long(), cols As Long, kernel As Long())` | Long |
| `IntegerKernelF32(a As Long(), cols As Long, kernel As Long())` | Long |
| `SolveInteger(a As Long(), cols As Long, b As Long(), x As Long())` | nothing (the lists that you give are filled) |
| `SolveIntegerF32(a As Long(), cols As Long, b As Long(), x As Long())` | nothing (the lists that you give are filled) |
| `SeriesReciprocal(f As Double(), output As Double())` | nothing (the lists that you give are filled) |
| `SeriesReciprocal(f As Single(), output As Single())` | nothing (the lists that you give are filled) |
| `SeriesExp(f As Double(), output As Double())` | nothing (the lists that you give are filled) |
| `SeriesExp(f As Single(), output As Single())` | nothing (the lists that you give are filled) |
| `SeriesLog(f As Double(), output As Double())` | nothing (the lists that you give are filled) |
| `SeriesLog(f As Single(), output As Single())` | nothing (the lists that you give are filled) |
| `QuadraticCf(p As Long, q As Long, d As ULong, terms As Long())` | Quadratic |
| `QuadraticCfF32(p As Long, q As Long, d As ULong, terms As Long())` | Quadratic |
| `PellNegative(n As ULong)` | PellSolution |
| `PellNegativeF32(n As ULong)` | PellSolution |
| `PellNth(n As ULong, k As UInteger)` | PellSolution |
| `PellNthF32(n As ULong, k As UInteger)` | PellSolution |
| `PellGeneral(n As ULong, c As Long, output As ULong())` | Long |
| `PellGeneralF32(n As ULong, c As Long, output As ULong())` | Long |
| `PellGeneralNext(n As ULong, x As ULong, y As ULong)` | PellSolution |
| `PellGeneralNextF32(n As ULong, x As ULong, y As ULong)` | PellSolution |
| `FareyNeighbors(p As Long, q As UInteger, n As UInteger)` | Neighbors |
| `FareyNeighborsF32(p As Long, q As UInteger, n As UInteger)` | Neighbors |
| `SimplestBetween(p1 As Long, q1 As UInteger, p2 As Long, q2 As UInteger)` | Rational |
| `SimplestBetweenF32(p1 As Long, q1 As UInteger, p2 As Long, q2 As UInteger)` | Rational |
| `Version()` | String |
| `Constant(code As Integer)` | Double |
| `ConstantF32(code As Integer)` | Single |
| `ConstantDd(code As Integer)` | DoubleDouble |

### CfTerms
**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

### Convergents
**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

### CfValue
**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

### BestRational
**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

### RationalWithin
**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

### SqrtCf
**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

### Pell
**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

### Pade
**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

### PadeEval
**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

### Pslq
**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

### LllReduce
**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

### Constant
**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.

### ConstantDd
**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

### FindPoly
**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

### IdentifyLinear
**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

### HermiteNormalForm
**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

### SmithNormalForm
**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

### IntegerKernel
**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

### SolveInteger
**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

### SeriesReciprocal
**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

### SeriesExp
**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

### SeriesLog
**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

### QuadraticCf
**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

### PellNegative
**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

### PellNth
**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

### PellGeneral
**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

### PellGeneralNext
**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

### FareyNeighbors
**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

### SimplestBetween
**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

### Version
Version() gives the version text of the C library.

### Constant codes

Give 0 for pi, 1 for e, 2 for ln 2, 3 for ln 10, 4 for sqrt 2, 5 for sqrt 3, 6 for the golden ratio, 7 for Euler's gamma, 8 for Catalan's constant, 9 for zeta 3, 10 for Khinchin's constant, and 11 for Glaisher's constant. ConstantDd gives a DoubleDouble: add Hi and Lo to get the number.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
