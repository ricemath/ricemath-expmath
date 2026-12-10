// Package expmath provides experimental mathematics for float32 and float64.
//
// It is a port of the Rust crate ricemath-expmath. It calculates continued
// fractions, rational approximations, quadratic periods and Pell equations,
// Padé approximants, PSLQ integer relations, LLL lattice reduction, normal
// forms, and constant recognition.
// Quantities have no physical units. Integer results and counts are
// dimensionless.
//
// The package is pure Go. It uses the standard library only.
//
// # Types
//
// Functions take float32 or float64 values, or types with those underlying
// types. The type set is [Float]. Integer arguments and results use int64,
// uint32, uint64 and int. Callers supply output and work slices.
//
// # Errors
//
// A function returns an error as its last result. A nil error means success.
// Invalid arguments return [*InvalidInputError]. Results that cannot be
// represented return [*NoValueError]. Use errors.Is with [ErrInvalidInput] or
// [ErrNoValue] to find the kind. Use errors.As to read the details.
//
// # Examples
//
// See the examples in the file example_test.go, for example ExampleCfTerms,
// and the README.md file of this module.
package expmath
