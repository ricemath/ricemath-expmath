// Package expmathcgo calls the Rust code through this repository's C library.
// It needs cgo and target/release/libricemath_expmath_capi.a, built with
// "cargo build --release -p ricemath-expmath-capi". With CGO_ENABLED=0 only
// this package comment is built. The pure Go package expmath is the default.
//
// This package is for tests in a clone of this repository. Build the C library
// first ("cargo build --release" of the capi crate, as tools/gate.sh does).
// Then run "go test -tags ricemath_capi ./cgo/..." in go/. It does not work
// from the module cache, and without the ricemath_capi tag only this package
// comment is built.
//
// The package covers float64 inputs and outputs and fixed-width integers:
// CfTerms, Convergents, CfValue, BestRational, RationalWithin, SqrtCf, Pell,
// Pade, PadeEval, Pslq, LllReduce, FindPoly and IdentifyLinear. Signatures
// match expmath with float64 replacing generic floats. Errors use expmath's
// InvalidInputError and NoValueError types. Buffers must not overlap.
//
// FareyNeighbors, SimplestBetween, QuadraticCf, PellNegative, PellNth,
// PellGeneral, PellGeneralNext, SeriesReciprocal, SeriesExp, SeriesLog,
// HermiteNormalForm, SmithNormalForm, IntegerKernel and SolveInteger have no
// C entry points and remain in the pure Go package. Mathematical constants
// have C entry points but no pure Go API to mirror. There are no float32
// wrappers in this package.
package expmathcgo
