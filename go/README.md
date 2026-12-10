# expmath

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/expmath.svg)](https://pkg.go.dev/ricemath.com/expmath)

Package `expmath` calculates continued fractions, rational approximations, Pell equations, Padé approximants, PSLQ integer relations, LLL lattice reduction and constant recognition for `float32` and `float64`.
It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/expmath@latest
```

This module needs Go 1.24 or later. It needs no cgo and no other module.

## Example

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

## Functions

| Name | Result or effect |
|---|---|
| `CfTerms` | Exact binary-float continued-fraction terms; count and completeness |
| `Convergents` | Integer numerator and denominator arrays |
| `CfValue` | Continued-fraction value in the selected float type |
| `BestRational` | Nearest rational with a denominator bound |
| `RationalWithin` | Smallest denominator within an absolute tolerance |
| `FareyNeighbors` | Left and right Farey neighbors |
| `SimplestBetween` | Smallest denominator strictly between rational endpoints |
| `SqrtCf` | Integer part and full period length; writes the period prefix |
| `Pell` | Fundamental positive solution of x² − n y² = 1 |
| `QuadraticCf` | Preperiod and period of (p + √d)/q; writes the prefix |
| `PellNegative` | Fundamental positive solution of x² − n y² = −1 |
| `PellNth` | kth positive Pell solution |
| `PellGeneral` | Primitive positive solutions of x² − n y² = c; full count |
| `PellGeneralNext` | Successor by multiplication with the fundamental Pell unit |
| `Pade` | Padé numerator and denominator coefficients |
| `PadeEval` | Rational value by Horner's method |
| `SeriesReciprocal` | Coefficients of 1/f |
| `SeriesExp` | Coefficients of exp(f) |
| `SeriesLog` | Coefficients of log(f) |
| `Pslq` | Integer relation; iteration count |
| `FindPoly` | Integer polynomial coefficients |
| `IdentifyLinear` | Integer relation involving caller constants |
| `LllReduce` | Basis reduced in place; swap count |
| `HermiteNormalForm` | Row Hermite form; rank |
| `SmithNormalForm` | Invariant factors; rank; matrix used as workspace |
| `IntegerKernel` | Integer kernel vectors; vector count |
| `SolveInteger` | Integer solution of A x = b |
| `Float` | Type set `~float32 \| ~float64` |
| `Version` | Package version string |

PSLQ and recognition return candidates, not proofs.

## Errors

Use `errors.Is(err, expmath.ErrInvalidInput)` or `errors.Is(err, expmath.ErrNoValue)` to check the kind.
Invalid arguments return `*InvalidInputError`. Unrepresentable results return `*NoValueError`.
Use `errors.As` to read the fields `Name` and `Reason`.
The texts match the `Display` texts of the Rust crate.

## Accuracy

Go results are not bit-identical to Rust results.
Go `math` functions use different algorithms from Rust `libm`.
Go computes `float32` transcendental operations in `float64` and then rounds.
The tests hold every replayed result within the tolerance of its fixture row. Integer results are checked exactly.
This is a fixture guarantee. It is not a bound for every input.

## Versions

Each release is the git tag `go/vX.Y.Z`, for example `go/v0.1.1`.
The version is the version of the Rust crate.
Version v0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/expmath
- https://github.com/ricemath/ricemath-expmath/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
