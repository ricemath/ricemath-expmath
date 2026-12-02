// Package expmath provides experimental mathematics for float32 and float64.
// It ports this repository's Rust crate ricemath-expmath: continued fractions,
// rational approximations, quadratic periods and Pell equations, Pade approximants,
// PSLQ relations, LLL lattices, constants, and constant recognition.
// Quantities have no physical units; integer results and counts are dimensionless.
package expmath

// Version is the library version, matching the Rust crate.
const Version = "0.1.0"

// Float is the set of supported floating-point types.
type Float interface{ ~float32 | ~float64 }
