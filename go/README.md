# expmath, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-expmath/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/expmath.svg)](https://pkg.go.dev/ricemath.com/expmath)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

In Go, the package is `expmath`. It works with `float32` and `float64`. It is pure Go: it needs no cgo and no other module. Each function in this page has a section with its call, inputs, result, errors and an example.

## Install

Install the Go package `ricemath.com/expmath` with `go get`. Version v0.1.2 is on the Go module proxy:

```sh
go get ricemath.com/expmath@v0.1.2
```

To build it from a checkout of this repository instead, use:

```sh
git clone https://github.com/ricemath/ricemath-expmath.git
cd your-project
go mod edit -require=ricemath.com/expmath@v0.0.0 -replace=ricemath.com/expmath=../ricemath-expmath/go
```

- Go version: 1.24 or later.
- Platforms: any platform that Go supports. The package builds for Linux, macOS, Windows, WebAssembly and big-endian s390x.
- Import line:

```
import expmath "ricemath.com/expmath"
```

## Quick start

A program that gets a result:

```go
package main

import (
	"fmt"

	expmath "ricemath.com/expmath"
)

func main() {
	terms := make([]int64, 40)
	n, complete, err := expmath.CfTerms(3.141592653589793, terms)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("count=%d complete=%t\nterms=%v\n", n, complete, terms[:n])
}
```

```text
count=27 complete=true
terms=[3 7 15 1 292 1 1 1 2 1 3 1 14 3 3 2 1 3 3 7 2 1 1 3 2 42 2]
```

A program that shows an error. It gives `NaN` (not a number) to `CfTerms`, so the call fails:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	expmath "ricemath.com/expmath"
)

func main() {
	_, _, err := expmath.CfTerms(math.NaN(), make([]int64, 5))
	fmt.Printf("invalid input: %t\n", errors.Is(err, expmath.ErrInvalidInput))
	var detail *expmath.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument=%s reason=%s\n", detail.Name, detail.Reason)
	}
}
```

```text
invalid input: true
argument=x reason=must be finite
```

## Functions

Each name links to its section. The list also has `Version`, the package version string, and `Float`, the type set of the number types (see [Number types](#number-types)).

| Name | What it does |
|---|---|
| [`CfTerms`](#cfterms) | Writes a number as a continued fraction, a list of whole numbers. |
| [`Convergents`](#convergents) | Turns a list of continued-fraction terms into the simple fractions that they give. |
| [`CfValue`](#cfvalue) | Gives the number that a list of continued-fraction terms stands for. |
| [`BestRational`](#bestrational) | Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. |
| [`RationalWithin`](#rationalwithin) | Finds the fraction with the smallest bottom number that is still close enough to a number. |
| [`FareyNeighbors`](#fareyneighbors) | Finds the two fractions that stand next to a fraction in the Farey list. |
| [`SimplestBetween`](#simplestbetween) | Finds the fraction with the smallest denominator that lies strictly between two fractions. |
| [`SqrtCf`](#sqrtcf) | Gives the continued fraction of the square root of a whole number. |
| [`Pell`](#pell) | Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. |
| [`QuadraticCf`](#quadraticcf) | Gives the continued fraction of (p + the square root of d) divided by q. |
| [`PellNegative`](#pellnegative) | Solves the negative Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to -1. |
| [`PellNth`](#pellnth) | Gives the k-th solution of the Pell equation, counted from the smallest. |
| [`PellGeneral`](#pellgeneral) | Lists the basic whole-number solutions of x times x minus n times y times y equal to c, for a small c. |
| [`PellGeneralNext`](#pellgeneralnext) | Gives the next solution of a Pell equation from a known solution. |
| [`Pade`](#pade) | Turns the first terms of a power series into a fraction of two short polynomials. |
| [`PadeEval`](#padeeval) | Gives the value of a fraction of two polynomials at one point. |
| [`SeriesReciprocal`](#seriesreciprocal) | Gives the power series of one divided by a power series. |
| [`SeriesExp`](#seriesexp) | Gives the power series of the exponential of a power series. |
| [`SeriesLog`](#serieslog) | Gives the power series of the natural logarithm of a power series. |
| [`Pslq`](#pslq) | Looks for whole numbers that combine a list of numbers into zero. |
| [`LllReduce`](#lllreduce) | Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. |
| [`HermiteNormalForm`](#hermitenormalform) | Turns a whole-number matrix into its row Hermite form, a standard stair-step form. |
| [`SmithNormalForm`](#smithnormalform) | Finds the Smith form of a whole-number matrix: a list of factors where each one divides the next. |
| [`IntegerKernel`](#integerkernel) | Finds whole-number vectors that a matrix sends to zero. |
| [`SolveInteger`](#solveinteger) | Finds a whole-number solution of A x = b. |
| [`FindPoly`](#findpoly) | Looks for a polynomial with whole-number factors that has your number as a root. |
| [`IdentifyLinear`](#identifylinear) | Looks for a simple rule that ties your number to known numbers, such as pi. |

| [`Constant`](#constant) | Gives a well-known constant, such as pi or e, as a `float32` or `float64` number. |
| [`ConstantDD`](#constantdd) | Gives a well-known constant with about twice the digits of a `float64`, as two numbers. |

PSLQ and recognition give candidates, not proofs.

### `CfTerms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:** `func CfTerms[T Float](x T, terms []int64) (count int, complete bool, failure error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T (float32 or float64)` | none | The number to expand. | Finite. 0, or from 2^-62 up to (not including) 2^62 in size. |
  | `terms` | `[]int64` | none | Output list that the function fills. | At least 1 entry. |

- **Result:** `count int`: the count of terms written. `complete bool`: true if the list holds the whole expansion. `failure error`: nil on success.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `x` is not finite.
  - `terms` is empty.
  - `x` is not 0 and is outside the allowed size.
  - A term does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```go
terms := make([]int64, 8)
n, complete, err := expmath.CfTerms(0.75, terms)
fmt.Println(n, complete, err, terms[:n])
```

```text
3 true <nil> [0 1 3]
```

- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps.

### `Convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:** `func Convergents(terms, p, q []int64) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `terms` | `[]int64` | none | The continued-fraction terms. | At least 1 entry. After the first, each term is 1 or more. |
  | `p` | `[]int64` | none | Output list for the numerators. | Same length as `terms`. |
  | `q` | `[]int64` | none | Output list for the denominators. | Same length as `terms`. |

- **Result:** `error`: nil on success. The lists `p` and `q` hold the fractions p/q.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `terms` is empty, or a term after the first is below 1.
  - `p` or `q` has the wrong length.
  - A number does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```go
terms := []int64{3, 7, 15, 1}
p := make([]int64, 4)
q := make([]int64, 4)
err := expmath.Convergents(terms, p, q)
fmt.Println(p, q, err)
```

```text
[3 22 333 355] [1 7 106 113] <nil>
```

- **Method:** Each new numerator and denominator is the term times the last one, plus the one before.

### `CfValue`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:** `func CfValue[T Float](terms []int64) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `terms` | `[]int64` | none | The continued-fraction terms. | At least 1 entry. After the first, each term is 1 or more. |

- **Result:** `T` (float32 or float64, as you choose: `CfValue[float32]` with a `terms` slice) and `error`.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `terms` is empty, or a term after the first is below 1.
  - The value is not finite.
  Correct the input that the error names.
- **Example:**

```go
v, err := expmath.CfValue[float64]([]int64{3, 7, 15, 1})
fmt.Println(v, err)
```

```text
3.1415929203539825 <nil>
```

- **Method:** It works from the last term back to the first, with one division for each term.

### `BestRational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:** `func BestRational[T Float](x T, maxDen uint32) (num int64, den uint32, failure error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | The number to approximate. | Finite. 0, or from 2^-30 up to (not including) 2^30 in size. |
  | `maxDen (Perl: max_den)` | `uint32` | none | The largest denominator that you accept. | From 1 up to 2^31. |

- **Result:** `num int64`, `den uint32`, `failure error`. The fraction is num/den.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `x` is not finite.
  - `maxDen` is outside 1 to 2^31.
  - `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
  Correct the input that the error names.
- **Example:**

```go
p, q, err := expmath.BestRational(math.Pi, 1000)
fmt.Printf("%d/%d %v\n", p, q, err)
```

```text
355/113 <nil>
```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### `RationalWithin`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:** `func RationalWithin[T Float](x, tol T) (num int64, den uint32, failure error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | The number to approximate. | Finite. 0, or from 2^-30 up to (not including) 2^30 in size. |
  | `tol` | `T` | none | The largest error that you accept. | Finite, from 2^-30 to 2^30. |

- **Result:** `num int64`, `den uint32`, `failure error`. The fraction is num/den.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `x` or `tol` is not finite.
  - `tol` is outside 2^-30 to 2^30.
  - `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
  Correct the input that the error names.
- **Example:**

```go
p, q, err := expmath.RationalWithin(0.3333, 0.001)
fmt.Printf("%d/%d %v\n", p, q, err)
```

```text
1/3 <nil>
```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

### `FareyNeighbors`

- **In plain words:** Finds the two fractions that stand next to a fraction in the Farey list. The Farey list holds all reduced fractions with a denominator up to a limit `n`. Use it to find the closest fractions on each side of a fraction.
- **Call:** `func FareyNeighbors(p int64, q, n uint32) (a int64, b uint32, c int64, d uint32, err error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `int64` | none | The numerator of the fraction. | Reduced with `q`. Size up to 2^31. |
  | `q` | `uint32` | none | The denominator of the fraction. | Not 0. |
  | `n` | `uint32` | none | The largest denominator allowed in the list. | From `q` up to 2^31. |

- **Result:** `a int64, b uint32, c int64, d uint32, err error`. The left neighbor is a/b. The right neighbor is c/d.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `q` is 0.
  - `p` and `q` have a common factor, or the size of `p` is above 2^31.
  - `n` is outside `q` to 2^31.
  Correct the input that the error names.
- **Example:**

```go
a, b, c, d, err := expmath.FareyNeighbors(1, 2, 5)
fmt.Printf("%d/%d %d/%d %v\n", a, b, c, d, err)
```

```text
2/5 3/5 <nil>
```

- **Method:** It uses the continued fraction of p/q to find the neighbors.

### `SimplestBetween`

- **In plain words:** Finds the fraction with the smallest denominator that lies strictly between two fractions. Use it to find the simplest fraction in a range.
- **Call:** `func SimplestBetween(p1 int64, q1 uint32, p2 int64, q2 uint32) (num int64, den uint32, failure error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p1` | `int64` | none | The numerator of the lower end. | Size up to 2^31. |
  | `q1` | `uint32` | none | The denominator of the lower end. | Not 0. |
  | `p2` | `int64` | none | The numerator of the upper end. | Size up to 2^31. |
  | `q2` | `uint32` | none | The denominator of the upper end. | Not 0. The lower end must be below the upper end. |

- **Result:** `num int64, den uint32, failure error`. The fraction is num/den.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `q1` or `q2` is 0.
  - `p1` or `p2` has a size above 2^31.
  - The ends are not in order.
  - The result does not fit in its type.
  Correct the input that the error names.
- **Example:**

```go
p, q, err := expmath.SimplestBetween(1, 3, 1, 2)
fmt.Printf("%d/%d %v\n", p, q, err)
```

```text
2/5 <nil>
```

- **Method:** It walks down the continued fractions of both ends until they differ.

### `SqrtCf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:** `func SqrtCf(n uint64, terms []uint64) (intPart uint64, period int)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none | The whole number. | 0 to 2^64 minus 1. |
  | `terms` | `[]uint64` | none | Output list for the repeating terms. | May be empty or short. |

- **Result:** `intPart uint64`: the first term. `period int`: the length of the repeating part. There is no error value.
- **Errors:** This function never fails. A short `terms` list only means that some terms are not written.
- **Example:**

```go
terms := make([]uint64, 4)
root, period := expmath.SqrtCf(23, terms)
fmt.Println(root, period, terms)
```

```text
4 4 [1 3 1 8]
```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `Pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:** `func Pell(n uint64) (x, y uint64, err error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none | The whole number in the equation. | 0 to 2^64 minus 1. Not a perfect square. |

- **Result:** `x, y uint64, err error`: the smallest solution with y above 0.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square (this includes 0 and 1).
  - x or y does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```go
x, y, err := expmath.Pell(61)
fmt.Println(x, y, err)
```

```text
1766319049 226153980 <nil>
```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `QuadraticCf`

- **In plain words:** Gives the continued fraction of (p + the square root of d) divided by q. The terms have a start part and then repeat. Use it to see the pattern of a number that has a square root in it.
- **Call:** `func QuadraticCf(p, q int64, d uint64, terms []int64) (pre, per int, failure error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `int64` | none | The whole number added to the root. | Size up to 2^20. |
  | `q` | `int64` | none | The divisor. | Not 0. Size up to 2^20. It must divide d minus p times p. |
  | `d` | `uint64` | none | The number under the root. | Not a perfect square. Up to 2^40. |
  | `terms` | `[]int64` | none | Output list for the terms. | May be short. The function writes the part that fits. |

- **Result:** `pre int`: the length of the start part. `per int`: the length of the repeating part. `failure error`.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `d` is a perfect square or is above 2^40.
  - `q` is 0 or its size is above 2^20.
  - The size of `p` is above 2^20.
  - `q` does not divide d minus p times p.
  Correct the input that the error names.
- **Example:**

```go
terms := make([]int64, 6)
pre, per, err := expmath.QuadraticCf(0, 1, 7, terms)
fmt.Println(pre, per, terms, err)
```

```text
1 4 [2 1 1 1 4 0] <nil>
```

- **Method:** It uses the exact integer steps of the continued fraction of a quadratic irrational, and it stops when a state comes back.

### `PellNegative`

- **In plain words:** Solves the negative Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to -1. Not every n has a solution. Use it when you need that equation.
- **Call:** `func PellNegative(n uint64) (x, y uint64, err error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none | The whole number in the equation. | Not a perfect square. |

- **Result:** `x, y uint64, err error`: the smallest solution.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square.
  - The equation has no solution for `n` (the repeating part is even).
  - x or y does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```go
x, y, err := expmath.PellNegative(13)
fmt.Println(x, y, err)
```

```text
18 5 <nil>
```

- **Method:** It runs the continued fraction of the square root of `n` and uses the length of its repeating part.

### `PellNth`

- **In plain words:** Gives the k-th solution of the Pell equation, counted from the smallest. Use it when you need more than the smallest solution.
- **Call:** `func PellNth(n uint64, k uint32) (uint64, uint64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none | The whole number in the equation. | Not a perfect square. |
  | `k` | `uint32` | none | Which solution you want. | 1 or more. |

- **Result:** `uint64, uint64, error`: x and y of the k-th solution.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square.
  - `k` is 0.
  - x or y does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```go
x, y, err := expmath.PellNth(2, 3)
fmt.Println(x, y, err)
```

```text
99 70 <nil>
```

- **Method:** It raises the smallest solution to the power k with whole-number steps.

### `PellGeneral`

- **In plain words:** Lists the basic whole-number solutions of x times x minus n times y times y equal to c, for a small c. Use it when the right side is not 1.
- **Call:** `func PellGeneral(n uint64, c int64, out [][2]uint64) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none | The whole number in the equation. | Not a perfect square. At least 2. |
  | `c` | `int64` | none | The right side. | Not 0. The square of c is below n. |
  | `out` | `[][2]uint64` | none | Output list of `[x, y]` pairs. | May be short. The function writes the part that fits. |

- **Result:** `int`: the full count of solutions, and `error`. `out` holds the pairs that fit.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square or below 2.
  - `c` is 0, or the square of `c` is not below `n`.
  - A number does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```go
out := make([][2]uint64, 4)
count, err := expmath.PellGeneral(13, 3, out)
fmt.Println(count, out[:count], err)
```

```text
2 [[4 1] [256 71]] <nil>
```

- **Method:** It checks the small values of y up to the smallest Pell solution and keeps those that give a whole x.

### `PellGeneralNext`

- **In plain words:** Gives the next solution of a Pell equation from a known solution. Use it to walk along the solutions of x times x minus n times y times y equal to c.
- **Call:** `func PellGeneralNext(n, x, y uint64) (uint64, uint64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none | The whole number in the equation. | Not a perfect square. At least 2. |
  | `x` | `uint64` | none | The x of the known solution. | The function does not check it. |
  | `y` | `uint64` | none | The y of the known solution. | Above 0. |

- **Result:** `uint64, uint64, error`: the next x and y.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square or below 2.
  - `y` is 0.
  - The result does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```go
x, y, err := expmath.PellGeneralNext(2, 3, 2)
fmt.Println(x, y, err)
```

```text
17 12 <nil>
```

- **Method:** It multiplies the known solution by the smallest solution of the Pell equation.

### `Pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:** `func Pade[T Float](c, num, den, work []T) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `[]T` | none | The series factors, from the lowest power up. | At least L + M + 1 entries, all finite. L is the length of `num` minus 1. M is the length of `den` minus 1. |
  | `num` | `[]T` | none | Output list for the top polynomial. | Not empty. |
  | `den` | `[]T` | none | Output list for the bottom polynomial. | Not empty. |
  | `work` | `[]T` | none | A scratch list. | At least M times (M + 1) entries. |

- **Result:** `error`: nil on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `num` or `den` is empty.
  - `c` is too short or has a value that is not finite.
  - `work` is too short.
  - The equations have no single answer, or an answer is not finite.
  Correct the input that the error names.
- **Example:**

```go
c := []float64{1, 1, 0.5, 1.0 / 6, 1.0 / 24}
num := make([]float64, 3)
den := make([]float64, 3)
work := make([]float64, 6)
err := expmath.Pade(c, num, den, work)
fmt.Printf("%.4f %.4f %v\n", num, den, err)
```

```text
[1.0000 0.5000 0.0833] [1.0000 -0.5000 0.0833] <nil>
```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `PadeEval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:** `func PadeEval[T Float](num, den []T, x T) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `num` | `[]T` | none | The top polynomial factors, from the lowest power up. | Finite. Not empty. |
  | `den` | `[]T` | none | The bottom polynomial factors, from the lowest power up. | Finite. Not empty. |
  | `x` | `T` | none | The point. | Finite. |

- **Result:** `T` and `error`: the top divided by the bottom at `x`.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `num`, `den` or `x` is empty or not finite.
  - The bottom is zero at `x`.
  - The result is not finite.
  Correct the input that the error names.
- **Example:**

```go
v, err := expmath.PadeEval([]float64{1, 1}, []float64{1, -1}, 0.5)
fmt.Println(v, err)
```

```text
3 <nil>
```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `SeriesReciprocal`

- **In plain words:** Gives the power series of one divided by a power series. Use it to invert a series.
- **Call:** `func SeriesReciprocal[T Float](f, out []T) error { return seriesFill(f, out, seriesReciprocal) }`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `[]T` | none | The factors of the series, from the lowest power up. | Finite. The first factor is not 0. |
  | `out` | `[]T` | none | Output list for the factors of 1/f. | 1 to 32 entries. The function reads that many factors of `f`. |

- **Result:** `error`: nil on success. `out` holds the factors from the lowest power up.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `out` has fewer than 1 or more than 32 entries.
  - `f` has too few entries, or a value that is not finite.
  - The first factor of `f` is not allowed. The first factor is not 0.
  - An output value is not finite.
  Correct the input that the error names.
- **Example:**

```go
f := []float64{1, -1, 0, 0, 0}
out := make([]float64, 5)
err := expmath.SeriesReciprocal(f, out)
fmt.Printf("%.4f %v\n", out, err)
```

```text
[1.0000 1.0000 1.0000 1.0000 1.0000] <nil>
```

- **Method:** It uses the recurrence for the factors of 1/f, one factor after the other.

### `SeriesExp`

- **In plain words:** Gives the power series of the exponential of a power series. Use it to get exp(f) as a sum of powers.
- **Call:** `func SeriesExp[T Float](f, out []T) error { return seriesFill(f, out, seriesExponential) }`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `[]T` | none | The factors of the series, from the lowest power up. | Finite. Finite. |
  | `out` | `[]T` | none | Output list for the factors of exp(f). | 1 to 32 entries. The function reads that many factors of `f`. |

- **Result:** `error`: nil on success. `out` holds the factors from the lowest power up.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `out` has fewer than 1 or more than 32 entries.
  - `f` has too few entries, or a value that is not finite.
  - The first factor of `f` is not allowed. Finite.
  - An output value is not finite.
  Correct the input that the error names.
- **Example:**

```go
f := []float64{0, 1, 0, 0, 0}
out := make([]float64, 5)
err := expmath.SeriesExp(f, out)
fmt.Printf("%.4f %v\n", out, err)
```

```text
[1.0000 1.0000 0.5000 0.1667 0.0417] <nil>
```

- **Method:** It uses the recurrence for the factors of exp(f), one factor after the other.

### `SeriesLog`

- **In plain words:** Gives the power series of the natural logarithm of a power series. Use it to get log(f) as a sum of powers.
- **Call:** `func SeriesLog[T Float](f, out []T) error { return seriesFill(f, out, seriesLogarithm) }`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `[]T` | none | The factors of the series, from the lowest power up. | Finite. The first factor is above 0. |
  | `out` | `[]T` | none | Output list for the factors of log(f). | 1 to 32 entries. The function reads that many factors of `f`. |

- **Result:** `error`: nil on success. `out` holds the factors from the lowest power up.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `out` has fewer than 1 or more than 32 entries.
  - `f` has too few entries, or a value that is not finite.
  - The first factor of `f` is not allowed. The first factor is above 0.
  - An output value is not finite.
  Correct the input that the error names.
- **Example:**

```go
f := []float64{1, 1, 0, 0, 0}
out := make([]float64, 5)
err := expmath.SeriesLog(f, out)
fmt.Printf("%.4f %v\n", out, err)
```

```text
[0.0000 1.0000 -0.5000 0.3333 -0.2500] <nil>
```

- **Method:** It uses the recurrence for the factors of log(f), one factor after the other.

### `Pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:** `func Pslq[T Float](x []T, maxCoeff int64, maxIter uint32, rel []int64) (uint32, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[]T` | none | The numbers. | 2 to 8 entries, all finite. |
  | `maxCoeff (Perl: max_coeff)` | `int64` | none | The largest factor that you accept. | 1 or more. |
  | `maxIter (Perl: max_iter)` | `uint32` | steps | The most steps that the search may take. | Any whole number. |
  | `rel` | `[]int64` | none | Output list for the answer. | One entry for each number in `x`. |

- **Result:** `uint32` and `error`: the count of steps. `rel` holds the whole-number factors.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `x` has fewer than 2 or more than 8 entries, or a value is not finite.
  - `rel` has the wrong length.
  - `max_coeff` is below 1.
  - No relation is found within `max_coeff`, the norm bound or `max_iter` steps.
  Correct the input that the error names.
- **Example:**

```go
x := []float64{math.Log(2), math.Log(3), math.Log(6)}
rel := make([]int64, 3)
steps, err := expmath.Pslq(x, 100, 1000, rel)
fmt.Println(steps, rel, err)
```

```text
1 [1 1 -1] <nil>
```

- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### `LllReduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:** `func LllReduce(basis []int64, dim int) (uint32, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `basis` | `[]int64` | none | The vectors, one after the other. | Each entry has a size up to 2^20. 1 to 8 vectors that do not depend on each other. |
  | `dim` | `int` | none | The length of each vector. | From 1 to 8. |

- **Result:** `uint32` and `error`: the count of swaps. `basis` holds the reduced vectors.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `dim` is outside 1 to 8.
  - The length of `basis` is not `dim` times 1 to 8.
  - An entry has a size above 2^20.
  - The vectors depend on each other (this includes a zero vector), or a number overflows.
  Correct the input that the error names.
- **Example:**

```go
basis := []int64{201, 37, 1648, 297}
swaps, err := expmath.LllReduce(basis, 2)
fmt.Println(swaps, basis, err)
```

```text
2 [1 32 40 1] <nil>
```

- **Method:** It runs the LLL method with exact whole numbers.

### `HermiteNormalForm`

- **In plain words:** Turns a whole-number matrix into its row Hermite form, a standard stair-step form. Use it to find the rank of a matrix of whole numbers and a simple form of its rows.
- **Call:** `func HermiteNormalForm(a []int64, cols int) (int, error) { return latticeNormal(a, cols, nil, false) }`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `[]int64` | none | The matrix, row by row. The function changes it. | Rows plus columns is at most 8. |
  | `cols` | `int` | none | The count of columns. | 1 or more. It divides the length of `a`. |

- **Result:** `int` and `error`: the rank. `a` holds the Hermite form.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `cols` or the shape of `a` is not allowed.
  - A number overflows.
  Correct the input that the error names.
- **Example:**

```go
a := []int64{2, 4, 6, 4, 8, 12, 1, 1, 1}
rank, err := expmath.HermiteNormalForm(a, 3)
fmt.Println(rank, a, err)
```

```text
2 [1 1 1 0 2 4 0 0 0] <nil>
```

- **Method:** It uses whole-number row operations.

### `SmithNormalForm`

- **In plain words:** Finds the Smith form of a whole-number matrix: a list of factors where each one divides the next. Use it to learn the structure of a matrix of whole numbers.
- **Call:** `func SmithNormalForm(a []int64, cols int, diag []int64) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `[]int64` | none | The matrix, row by row. The function uses it as work space. | Rows plus columns is at most 8. |
  | `cols` | `int` | none | The count of columns. | 1 or more. |
  | `diag` | `[]int64` | none | Output list for the factors. | At least the smaller of the row count and the column count. |

- **Result:** `int` and `error`: the rank. `diag` holds the factors.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `cols`, the shape of `a` or the length of `diag` is not allowed.
  - A number overflows.
  Correct the input that the error names.
- **Example:**

```go
a := []int64{2, 4, 4, -6, 6, 12, 10, -4, 16}
diag := make([]int64, 3)
rank, err := expmath.SmithNormalForm(a, 3, diag)
fmt.Println(rank, diag, err)
```

```text
3 [2 2 252] <nil>
```

- **Method:** It uses whole-number row and column operations.

### `IntegerKernel`

- **In plain words:** Finds whole-number vectors that a matrix sends to zero. Use it to find the whole-number solutions of A x = 0.
- **Call:** `func IntegerKernel(a []int64, cols int, kernel []int64) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `[]int64` | none | The matrix, row by row. | Rows plus columns is at most 8. |
  | `cols` | `int` | none | The count of columns. | 1 or more. |
  | `kernel` | `[]int64` | none | Output list for the vectors, one after the other. | At least `cols` times `cols` entries. |

- **Result:** `int` and `error`: the count of vectors. `kernel` holds them, and the rest is zero.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `cols`, the shape of `a` or the length of `kernel` is not allowed.
  - A number overflows.
  Correct the input that the error names.
- **Example:**

```go
a := []int64{1, 2, 3, 4, 5, 6}
kernel := make([]int64, 9)
n, err := expmath.IntegerKernel(a, 3, kernel)
fmt.Println(n, kernel, err)
```

```text
1 [1 -2 1 0 0 0 0 0 0] <nil>
```

- **Method:** It uses whole-number row operations.

### `SolveInteger`

- **In plain words:** Finds a whole-number solution of A x = b. Use it when only whole numbers are allowed in the answer.
- **Call:** `func SolveInteger(a []int64, cols int, b, x []int64) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `[]int64` | none | The matrix, row by row. | Rows plus columns is at most 8. |
  | `cols` | `int` | none | The count of columns. | 1 or more. |
  | `b` | `[]int64` | none | The right side. | One entry for each row. |
  | `x` | `[]int64` | none | Output list for the solution. | At least `cols` entries. |

- **Result:** `error`: nil on success. `x` holds the solution. Free values are 0.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `cols`, `a`, `b` or `x` has a shape that is not allowed.
  - A number overflows.
  - The equations have no whole-number solution.
  Correct the input that the error names.
- **Example:**

```go
a := []int64{2, 0, 0, 3}
b := []int64{4, 9}
x := make([]int64, 2)
err := expmath.SolveInteger(a, 2, b, x)
fmt.Println(x, err)
```

```text
[2 3] <nil>
```

- **Method:** It uses whole-number row operations.

### `FindPoly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:** `func FindPoly[T Float](x T, maxCoeff int64, maxIter uint32, coeffs []int64) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | The number. | Finite. |
  | `maxCoeff (Perl: max_coeff)` | `int64` | none | The largest factor that you accept. | 1 or more. |
  | `maxIter (Perl: max_iter)` | `uint32` | steps | The most steps that the search may take. | Any whole number. |
  | `coeffs` | `[]int64` | none | Output list for the factors, from the lowest power up. | 2 to 8 entries. The length sets the highest power plus 1. |

- **Result:** `error`: nil on success. `coeffs` holds the factors.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `x` is not finite.
  - `coeffs` has fewer than 2 or more than 8 entries.
  - `max_coeff` is below 1.
  - No relation is found within the limits.
  Correct the input that the error names.
- **Example:**

```go
coeffs := make([]int64, 3)
err := expmath.FindPoly(math.Sqrt2, 100, 1000, coeffs)
fmt.Println(coeffs, err)
```

```text
[-2 0 1] <nil>
```

- **Method:** It runs PSLQ on the powers of `x`.

### `IdentifyLinear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:** `func IdentifyLinear[T Float](x T, basis []T, maxCoeff int64, maxIter uint32, coeffs []int64) error`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | The number. | Finite. |
  | `basis` | `[]T` | none | The known numbers. Add 1 to the list if the relation may have a constant part. | 1 to 7 entries, all finite. |
  | `maxCoeff (Perl: max_coeff)` | `int64` | none | The largest factor that you accept. | 1 or more. |
  | `maxIter (Perl: max_iter)` | `uint32` | steps | The most steps that the search may take. | Any whole number. |
  | `coeffs` | `[]int64` | none | Output list for the factors. | One entry for `x` and one for each known number: 2 to 8 entries. |

- **Result:** `error`: nil on success. `coeffs` holds the factor of `x` first, then the factor of each known number.
- **Errors:** Each error is `*InvalidInputError` or `*NoValueError` (see [Errors](#errors)). The function gives an error when:
  - `x` or a known number is not finite.
  - `basis` has fewer than 1 or more than 7 entries.
  - `coeffs` has the wrong length.
  - `max_coeff` is below 1.
  - No relation is found within the limits, or the relation does not use `x`.
  Correct the input that the error names.
- **Example:**

```go
coeffs := make([]int64, 3)
err := expmath.IdentifyLinear(0.5+2*math.Pi, []float64{1, math.Pi}, 100, 1000, coeffs)
fmt.Println(coeffs, err)
```

```text
[2 -1 -4] <nil>
```

- **Method:** It runs PSLQ on `x` and the known numbers.

### `Constant`

- **In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.
- **Call:** `func Constant[T Float](c ConstantKind) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `ConstantKind` | none | The name of the constant: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` or `Glaisher`. | One of the 12 names. |

- **Result:** `T` and an `error`: the constant rounded once to the type `T`. There is no unit.
- **Errors:** The function gives `*InvalidInputError` for `c` when `c` is not one of the 12 names (see [Errors](#errors)). Use one of the names.
- **Example:**

```go
constant := expmath.Constant[float64]
v, err := constant(expmath.Pi)
fmt.Println(v, err)
```

```text
3.141592653589793 <nil>
```

- **Method:** It reads a table of values that was set once.

### `ConstantDD`

- **In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.
- **Call:** `func ConstantDD(c ConstantKind) (hi, lo float64, err error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `ConstantKind` | none | The name of the constant: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` or `Glaisher`. | One of the 12 names. |

- **Result:** two `float64` numbers, `hi` and `lo`, and an `error`. Add them to get the value. `hi` is the nearest `float64` and `lo` is the nearest to the rest. There is no unit and no `float32` pair.
- **Errors:** The function gives `*InvalidInputError` for `c` when `c` is not one of the 12 names (see [Errors](#errors)). Use one of the names.
- **Example:**

```go
hi, lo, err := expmath.ConstantDD(expmath.Pi)
fmt.Println(hi, lo, err)
```

```text
3.141592653589793 1.2246467991473532e-16 <nil>
```

- **Method:** It reads a table of values that was set once.

## Errors

A function that can fail returns an `error` as its last value. A nil error means success. There are two kinds:

- `*InvalidInputError`: an argument is wrong. The fields are `Name` (the argument, in the Rust name such as `max_coeff`) and `Reason`. The text is `invalid input {name}: {reason}`.
- `*NoValueError`: the inputs are valid, but no result exists. The field is `Reason`. The text is `no value: {reason}`.

Test the kind with `errors.Is(err, expmath.ErrInvalidInput)` or `errors.Is(err, expmath.ErrNoValue)`. Read the fields with `errors.As`. The Quick start shows both calls.

## Number types

- `T` in a signature is `float32` or `float64`, or a type with one of them as its underlying type. The type set is `expmath.Float`. The compiler picks `T` from the arguments. For `CfValue`, write `expmath.CfValue[float32]` and pass the terms slice.
- Whole numbers have fixed width: `int64`, `uint32` and `uint64`. Lengths and counts are `int`.
- All values are plain numbers with no unit. Lengths, ranks and steps are counts.
- You supply the output slices and the work slices. Coefficients go from the lowest power up. Matrices go row by row in one slice.
- Single precision: pass `float32` values, and the function computes and returns `float32`. Go computes some `float32` math in `float64` and rounds the result, so a `float32` result can differ from the Rust result in the last bits.

## Accuracy

The tests compare each Go function with exact whole-number answers and with high-precision reference values, for `float64` and for `float32`.
For every function that gives whole numbers, the largest difference is 0: the answers are exact.
For float results, each test row has its own error bound, and the largest error in all rows stays inside it.
Go results are not bit-identical to Rust results, because Go `math` uses other algorithms.
This is a result of the test rows. It is not a bound for every input.
The [validation report](https://github.com/ricemath/ricemath-expmath/blob/main/docs/validation-report.json) lists the rows and the largest error of each function that has reference rows. The test `tests/validation_report_coverage.rs` names the functions that are not in the report.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

- **Next release:** plain-language pages for the library and for each function.
- **0.1.1 (2026-12-08):** the version of the Rust crate. The Go package gives the same functions: continued fractions, rational approximations, Pell equations, Padé approximants, series, PSLQ, recognition of polynomials and linear relations, LLL, normal forms and integer systems. The Go package is on the Go module proxy: `go get ricemath.com/expmath@v0.1.2`. To build it from a checkout, see [Install](#install).
- **0.1.0 (2026-12-08):** first release of the Rust crate.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

The batch functions are in the Rust library only.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Technical notes

This part is for people who work on the package.

- The Go functions follow the steps of the Rust code. Products that feed a sum are written `T(x*y) + z`, so that no machine fuses the operations.
- Package documentation: https://pkg.go.dev/ricemath.com/expmath. Full maintainer notes: [docs/go.md](https://github.com/ricemath/ricemath-expmath/blob/main/docs/go.md).
- The Go tests replay the generated test data of the repository and compare results with the bounds of each row.
- Each example in this page is checked by `TestReadmeExamplesRun` in `go/readme_examples_test.go`: it runs the example and compares the printed text with the block after it.
- Run `nice -n 10 tools/gate.sh` from the repository root. A good run ends with `GATE GREEN`.
- Optional cgo package `ricemath.com/expmath/cgo` (`expmathcgo`): it gives the Rust results through the C library. It needs cgo and the Rust static library: `cargo build --release -p ricemath-expmath-capi`, then `cd go && go test -race ./cgo/`.
- Each release is the git tag `go/vX.Y.Z`. Version v0 makes no stability promise.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
