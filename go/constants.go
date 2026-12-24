package expmath

import "math"

// ConstantKind names a mathematical constant. The values are the twelve constants of the
// Rust crate, in the same order.
type ConstantKind int

// The constants of release 0.1.
const (
	Pi ConstantKind = iota
	E
	Ln2
	Ln10
	Sqrt2
	Sqrt3
	GoldenRatio
	EulerGamma
	Catalan
	Zeta3
	Khinchin
	Glaisher
)

// constantRows holds hi, lo and the f32 value of each constant, from the table in the Rust crate.
var constantRows = [...][3]float64{
	{math.Pi, 1.2246467991473532e-16, 3.1415927410125732},            // Pi
	{math.E, 1.4456468917292502e-16, 2.7182817459106445},             // E
	{math.Ln2, 2.3190468138462996e-17, 0.6931471824645996},           // Ln2
	{math.Ln10, -2.1707562233822494e-16, 2.3025851249694824},         // Ln10
	{math.Sqrt2, -9.667293313452913e-17, 1.4142135381698608},         // Sqrt2
	{1.7320508075688772, 1.0035084221806903e-16, 1.7320507764816284}, // Sqrt3
	{1.618033988749895, -5.432115203682506e-17, 1.6180340051651},     // GoldenRatio
	{0.5772156649015329, -4.942915152430645e-18, 0.5772156715393066}, // EulerGamma
	{0.915965594177219, 3.747558421514984e-18, 0.9159656167030334},   // Catalan
	{1.2020569031595942, 4.875891010379532e-17, 1.202056884765625},   // Zeta3
	{2.6854520010653062, 2.0746165217062932e-16, 2.6854519844055176}, // Khinchin
	{1.2824271291006226, 1.6547388686645398e-17, 1.2824270725250244}, // Glaisher
}

func constantRow(c ConstantKind) ([3]float64, error) {
	if c < 0 || int(c) >= len(constantRows) {
		return [3]float64{}, &InvalidInputError{"c", "unknown constant"}
	}
	return constantRows[c], nil
}

// Constant returns the value nearest to c in the type T, rounded once; the result is
// dimensionless. For float32 it is the float32 nearest to the constant, not the rounding
// of the float64 value.
// Errors: InvalidInput c for a value outside the twelve constants.
func Constant[T Float](c ConstantKind) (T, error) {
	row, err := constantRow(c)
	if err != nil {
		return 0, err
	}
	return T(choose(is32[T](), row[2], row[0])), nil
}

// ConstantDD returns the double-double pair (hi, lo) of c, about 106 bits: hi is the
// float64 nearest to the constant and lo is the float64 nearest to c - hi. The result is
// dimensionless. There is no float32 pair.
// Errors: InvalidInput c for a value outside the twelve constants.
func ConstantDD(c ConstantKind) (hi, lo float64, err error) {
	row, err := constantRow(c)
	if err != nil {
		return 0, 0, err
	}
	return row[0], row[1], nil
}
