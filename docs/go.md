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
`replace` line to your applications