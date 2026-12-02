# Pure Go package expmath

## Status

The pure Go package ports all 27 public mathematical functions in the current
Rust API. Nothing is published; use a local clone.

| Go part | Contents | Status |
|---|---|---|
| 1 | Module, float support, errors, continued fractions, fixture reader | Done |
| 2 | Quadratic continued fractions and Pell equations | Done |
| 3 | Padé approximants and power series | Done |
| 4 | PSLQ integer relations | Done |
| 5 | Polynomial and linear recognition | Done |
| 6 | LLL, normal forms, integer kernels and systems | Done |
| 7 | Rational approximations and Farey neighbors | Done |
| 8 | This document, checked examples and README link | Done |
| 9 | cgo package | Planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-expmath-rust/go`; the package name is `expmath`.
It uses only the Go standard library, with no third-party module dependencies.
The pure Go package needs no C library.

The module has not been published. Clone this repository and add a local
`replace` line to your application's `go.mod`, replacing the example path:

```gomod
require github.com/ricemath/ricemath-expmath-rust/go v0.0.0

replace github.com/ricemath/ricemath-expmath-rust/go => /path/to/ricemath-expmath-rust/go
```

Import `github.com/ricemath/ricemath-expmath-rust/go` as `expmath`.
Choose `float32` or `float64` with typed arguments, or an explicit type argument
such as `expmath.CfValue[float32](terms)`. Run `go doc` from `go/` for signatures,
buffer requirements and input limits.

## API

All mathematical inputs and results are dimensionless. Slice lengths, degrees,
period lengths, ranks, iteration counts and swap counts are counts, with no
physical units. Coefficients use increasing powers. Matrices use row-major
storage. Callers supply output and work slices; functions may allocate
internally. Read each function's error contract before using partially written
outputs after an error.

| Rust function | Go function | Result or effect |
|---|---|---|
| `cf_terms` | `CfTerms` | Exact binary-float continued-fraction terms; count and completeness |
| `convergents` | `Convergents` | Integer numerator and denominator arrays |
| `cf_value` | `CfValue` | Continued-fraction value in the selected float type |
| `best_rational` | `BestRational` | Nearest rational with a denominator bound |
| `rational_within` | `RationalWithin` | Smallest denominator within an absolute tolerance |
| `farey_neighbors` | `FareyNeighbors` | Left and right Farey neighbors |
| `simplest_between` | `SimplestBetween` | Smallest denominator strictly between rational endpoints |
| `sqrt_cf` | `SqrtCf` | Integer part and full period length; writes the period prefix |
| `pell` | `Pell` | Fundamental positive solution of x² − n y² = 1 |
| `quadratic_cf` | `QuadraticCf` | Preperiod and period of (p + √d)/q; writes the prefix |
| `pell_negative` | `PellNegative` | Fundamental positive solution of x² − n y² = −1 |
| `pell_nth` | `PellNth` | kth positive Pell solution |
| `pell_general` | `PellGeneral` | Primitive positive solutions of x² − n y² = c; full count |
| `pell_general_next` | `PellGeneralNext` | Successor by multiplication with the fundamental Pell unit |
| `pade` | `Pade` | Padé numerator and denominator coefficients |
| `pade_eval` | `PadeEval` | Rational value by Horner's method |
| `series_reciprocal` | `SeriesReciprocal` | Coefficients of 1/f |
| `series_exp` | `SeriesExp` | Coefficients of exp(f) |
| `series_log` | `SeriesLog` | Coefficients of log(f) |
| `pslq` | `Pslq` | Integer relation; iteration count |
| `find_poly` | `FindPoly` | Integer polynomial coefficients |
| `identify_linear` | `IdentifyLinear` | Integer relation involving caller constants |
| `lll_reduce` | `LllReduce` | Basis reduced in place; swap count |
| `hermite_normal_form` | `HermiteNormalForm` | Row Hermite form; rank |
| `smith_normal_form` | `SmithNormalForm` | Invariant factors; rank; matrix used as workspace |
| `integer_kernel` | `IntegerKernel` | Integer kernel vectors; vector count |
| `solve_integer` | `SolveInteger` | Integer solution of A x = b |

| Rust type or variant | Go name | Representation |
|---|---|---|
| `Float` trait, `f32`, `f64` | `Float`, `float32`, `float64` | Type set `~float32 \| ~float64`, including types with those underlying types |
| `i64`, `u32`, `u64` | `int64`, `uint32`, `uint64` | Fixed-width integers |
| `usize` | `int` | Slice lengths and counts |
| `bool` | `bool` | Completeness flag |
| `Error` / `Result<_, Error>` | `error` / result values followed by `error` | A nil error means success |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError`, `ErrInvalidInput` | Fields `Name`, `Reason`; sentinel identifies the kind |
| `Error::NoValue { reason }` | `*NoValueError`, `ErrNoValue` | Field `Reason`; sentinel identifies the kind |

`Version` is the Go package version string. Integer intermediates preserve the
Rust range checks, even where Go uses `math/big` internally. PSLQ and recognition
return candidates at the chosen precision, not proofs.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use
`errors.Is(err, expmath.ErrInvalidInput)` or `errors.Is(err, expmath.ErrNoValue)`
to check the kind, including wrapped errors. Invalid arguments return
`*InvalidInputError`; valid inputs without a representable result return
`*NoValueError`. Use `errors.As` with a pointer to either pointer type to read
the details, as in the checked example below.

The texts match Rust's `Display`:

- `InvalidInputError`: `invalid input {name}: {reason}`.
- `NoValueError`: `no value: {reason}`.

`Name` uses the Rust argument name, such as `max_coeff`, even when the Go
parameter is spelled `maxCoeff`. Input checks follow the documented order.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`, and Go computes the
`float32` transcendental operations in `float64` before rounding to `float32`.
Results can differ in the last bits: Go results are not bit-identical to Rust.
The Go tests hold every replayed result within the tolerance of its fixture row,
using the same bounds as the Rust tests. This is a fixture guarantee, not a bound
for every possible input. Integer results are checked exactly.

For float rows the bound is `|y − o| <= k * eps * scale`; zero scale requires
exact agreement. Route X uses `|y − x| <= k * eps * scale + |x − o|`.
Products that feed a sum are written `T(x*y) + z`, explicitly rounding the
product so no architecture fuses the operations into an FMA. The same rule
applies to products feeding subtraction or accumulated sums.

## Tests

The Go tests replay `tests/fixtures/cases.tsv` and
`tests/fixtures/cases_f32.tsv`, plus `tests/data/series.tsv`,
`tests/data/series_f32.tsv`, `tests/data/pell_general.tsv`,
`tests/data/quadratic_cf.tsv`, `tests/data/kernel.tsv`,
`tests/data/normal_forms.tsv` and `tests/data/farey.tsv`. Paths here are relative
to the repository root. Property tests also check identities, residuals, bounds
and input errors.

Run the complete repository gate from the root:

```sh
nice -n 10 tools/gate.sh
```

The gate's Go steps use the following commands, from `go/` unless noted. The
formatting commands run from the repository root and must print nothing.
The gate sets `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`.

```sh
go build ./...
go vet ./...
# From the repository root:
gofumpt -l go
goimports -l go
# From go/:
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

`golangci-lint` reads `go/.golangci.yml`. Cross builds include big-endian
linux/s390x. The gate checks that `go.sum` and third-party requirements are
absent. It reports missing tools as skipped; without a C compiler it runs the
Go tests without the race detector. A successful gate ends with `GATE GREEN`.

For just the five executable examples and two document tests:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

## Example

These snippets belong inside a function, with imports `fmt`, `errors`, `math`
and `github.com/ricemath/ricemath-expmath-rust/go` as needed. The first expands
the exact stored float value of π, not an infinite symbolic expansion.
`TestDocsGoHoldsTheExample` keeps both snippets and their combined output equal
to the marked examples in `go/example_test.go`.

```go
terms := make([]int64, 40)
n, complete, err := expmath.CfTerms(3.141592653589793, terms)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("count=%d complete=%t\nterms=%v\n", n, complete, terms[:n])
```

<!-- expected output of go/example_test.go -->
```text
count=27 complete=true
terms=[3 7 15 1 292 1 1 1 2 1 3 1 14 3 3 2 1 3 3 7 2 1 1 3 2 42 2]
}

func ExampleLllReduce() {
	basis := []int64{1, 1, 1, -1, 0, 2, 3, 5, 7}
	swaps, err := expmath.LllReduce(basis, 3)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("swaps=%d\nbasis=%v\n", swaps, basis)
Output:
swaps=2
basis=[-1 0 0 0 1 1 0 -1 1]
}

func ExamplePade() {
	series := []float64{1, 1, 0.5, 0.16666666666666666, 0.041666666666666664}
	num, den, work := make([]float64, 3), make([]float64, 3), make([]float64, 6)
	if err := expmath.Pade(series, num, den, work); err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("num=%.10g\nden=%.10g\n", num, den)
Output:
num=[1 0.5 0.08333333333]
den=[1 -0.5 0.08333333333]
}

func ExamplePslq() {
	x := []float64{3.141592653589793, 1, 9.283185307179586}
	relation := make([]int64, len(x))
	iterations, err := expmath.Pslq(x, 100, 200, relation)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("iterations=%d\nrelation=%v\n", iterations, relation)
Output:
iterations=3
relation=[2 3 -1]
}

func Example_errors() {
docs:start
	_, _, err := expmath.CfTerms(math.NaN(), make([]int64, 5))
	fmt.Printf("invalid input: %t\n", errors.Is(err, expmath.ErrInvalidInput))
	var detail *expmath.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument=%s reason=%s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("%v\n", err)
docs:end

Output:
invalid input: true
argument=x reason=must be finite
invalid input x: must be finite
}
```
