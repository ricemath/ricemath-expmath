# Pure Go package expmath

## Status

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
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer with package `expmath`, standard library only.
Install it from the module proxy:

```sh
go get ricemath.com/expmath@latest
```

See [go/README.md](../go/README.md) and https://pkg.go.dev/ricemath.com/expmath.

Import `ricemath.com/expmath` as `expmath`.
Choose `float32` or `float64` with typed arguments or `expmath.CfValue[float32](terms)`.
Run `go doc` from `go/` for signatures, buffer requirements and input limits.

## API

Mathematical inputs and results are dimensionless; lengths, degrees, ranks and iterations are counts.
Coefficients use increasing powers; matrices use row-major storage.
Callers supply output and work slices; functions may allocate internally.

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
| `constant` | `Constant` | Constant (`ConstantKind`: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin`, `Glaisher`) rounded once to the chosen float type; an unknown kind gives `InvalidInput c` |
| `constant_dd` | `ConstantDD` | Double-double pair `hi, lo` of a constant; for `ConstantDD(Pi)` the result is `hi=3.141592653589793 lo=1.2246467991473532e-16` |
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

`Version` is the package version string. PSLQ and recognition return candidates, not proofs.

## Errors

Use `errors.Is(err, expmath.ErrInvalidInput)` or `errors.Is(err, expmath.ErrNoValue)` to check the kind.
Invalid arguments return `*InvalidInputError`; unrepresentable results return `*NoValueError`.
Use `errors.As` with a pointer to either pointer type to read details, including wrapped errors.

The texts match Rust's `Display`:

- `InvalidInputError`: `invalid input {name}: {reason}`.
- `NoValueError`: `no value: {reason}`.

`Name` uses Rust argument names, such as `max_coeff`. Input checks follow the documented order.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`, and Go computes the
`float32` transcendental operations in `float64` before rounding to `float32`.
Results can differ in the last bits: Go results are not bit-identical to Rust.
The Go tests hold every replayed result within the tolerance of its fixture row,
using the same bounds as the Rust tests. This is a fixture guarantee, not a bound
for every possible input. Integer results are checked exactly.

Products that feed a sum are written `T(x*y) + z`, explicitly rounding the
product so no architecture fuses the operations into an FMA.

## Tests

The Go tests replay `tests/fixtures/cases.tsv` and
`tests/fixtures/cases_f32.tsv`, plus `tests/data/series.tsv`,
`tests/data/series_f32.tsv`, `tests/data/pell_general.tsv`,
`tests/data/quadratic_cf.tsv`, `tests/data/kernel.tsv`,
`tests/data/normal_forms.tsv` and `tests/data/farey.tsv` (paths relative to the repository root).

Run `nice -n 10 tools/gate.sh` from the repository root. Its Go steps follow, from `go/` unless noted.
Formatting commands must print nothing. The gate sets `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`.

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

`golangci-lint` reads `go/.golangci.yml`; linux/s390x checks big-endian builds.
Missing tools are reported as skipped. A successful gate ends with `GATE GREEN`.

Run the five examples and two document tests with `cd go && go test -race -run 'Example|Docs' -v ./...`.

## Example

Use these snippets inside functions, importing `fmt`, `errors`, `math` and `expmath` as needed.
`TestDocsGoHoldsTheExample` checks their code and output against `go/example_test.go`.

```go
terms := make([]int64, 40)
n, complete, err := expmath.CfTerms(3.141592653589793, terms)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("count=%d complete=%t\nterms=%v\n", n, complete, terms[:n])
```

```go
_, _, err := expmath.CfTerms(math.NaN(), make([]int64, 5))
fmt.Printf("invalid input: %t\n", errors.Is(err, expmath.ErrInvalidInput))
var detail *expmath.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument=%s reason=%s\n", detail.Name, detail.Reason)
}
fmt.Printf("%v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
count=27 complete=true
terms=[3 7 15 1 292 1 1 1 2 1 3 1 14 3 3 2 1 3 3 7 2 1 1 3 2 42 2]
invalid input: true
argument=x reason=must be finite
invalid input x: must be finite
```

## cgo package

Import `ricemath.com/expmath/cgo` as `expmathcgo`.
Build the Rust static library from the repository root before building Go:

```sh
cargo build --release -p ricemath-expmath-capi
cd go
go test -race ./cgo/
```

This optional package gives the Rust results through the C library, with
`float64` and fixed-width integer arguments and the pure Go error types.
It requires cgo and a C compiler. Caller buffers must not overlap.
It covers continued fractions, rational approximations, square-root periods,
Pell, Padé, PSLQ, LLL and recognition where the C header has an entry point.
Functions without a C entry point remain in the pure Go package; the package
comment lists them. With `CGO_ENABLED=0`, only the package documentation builds.
The gate builds the static library before its Go steps when `cc` is available.

One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/`, on an
11th Gen Intel Core i7-11850H, gave the following results. These single-iteration
measurements include fixture argument adaptation and allocation and are not
stable estimates of steady-state throughput.

| Benchmark | ns/op |
|---|---:|
| `BenchmarkCfTermsGo` | 15063 |
| `BenchmarkCfTermsCgo` | 23535 |
| `BenchmarkFareyNeighborsGo` | 17866 |
| `BenchmarkFareyNeighborsCgo` | 9935 |

The retained `FareyNeighbors` benchmark names measure `BestRational`, using its
first successful row in `cases.tsv`: the C header has no Farey-neighbor entry
point. They do not measure `FareyNeighbors`. The `CfTerms` benchmarks also use
the first successful row for their function.

Choose pure Go by default for its full API, `float32` support and builds without
a native library. Choose cgo when the covered functions must return the Rust
results, accepting the native build and call overhead. Both implementations
are checked against the generated oracle bounds; agreement within a fixture's
bound does not imply identical bits on every input.
