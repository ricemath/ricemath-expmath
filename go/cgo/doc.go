// Package expmathcgo calls the Rust code of this repository through its C
// library. It needs cgo and the static library
// target/release/libricemath_expmath_capi.a, which
// "cargo build --release -p ricemath-expmath-capi" builds. With CGO_ENABLED=0
// only this comment is built.
//
// The package covers the float64 functions CfTerms, Convergents, CfValue,
// BestRational and RationalWithin. They have the names and signatures of
// package expmath (CfValue is not generic) and return the error types of
// package expmath. The C library has no function for the other Rust
// functions (for example FareyNeighbors, SimplestBetween, the series,
// normal-form and kernel functions) and no float32 wrapper is given here:
// they stay in the pure Go package. The pure Go package expmath is the
// default choice.
package expmathcgo
