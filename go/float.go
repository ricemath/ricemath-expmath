// Package expmath provides experimental mathematics.
//
// Exact floor, abs, copysign and round operations match libm, including float32.
// Sqrt is correctly rounded (float32 is rounded after the float64 calculation).
// Other transcendental wrappers use Go math algorithms rather than Rust libm;
// float32 inputs are computed in float64, then rounded, for fixture tolerance checks.
package expmath

import "math"

func is32[T Float]() bool { return T(1+0x1p-24) == 1 }
func choose[V any](condition bool, yes, no V) V {
	if condition {
		return yes
	}
	return no
}
func epsilon[T Float]() T          { return choose(is32[T](), T(0x1p-23), T(0x1p-52)) }
func fromF64[T Float](v float64) T { return T(v) }
func fromI64[T Float](v int64) T   { return T(v) }
func fmin[T Float](x, y T) T       { return choose(x < y, x, y) }
func fmax[T Float](x, y T) T       { return choose(x > y, x, y) }
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool   { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func checkFinite[T Float](name string, x T) error {
	return choose[error](isFinite(x), nil, &InvalidInputError{name, "must be finite"})
}

func roundToI64[T Float](x T) (int64, bool) {
	r := float64(round(x))
	if !isFinite(r) || r < -0x1p63 || r >= 0x1p63 {
		return 0, false
	}
	return int64(r), true
}
func floor[T Float](x T) T       { return T(math.Floor(float64(x))) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func round[T Float](x T) T       { return T(math.Round(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T        { return T(math.Cbrt(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T       { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T          { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T        { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T         { return T(math.Tan(float64(x))) }
func asin[T Float](x T) T        { return T(math.Asin(float64(x))) }
func acos[T Float](x T) T        { return T(math.Acos(float64(x))) }
func atan[T Float](x T) T        { return T(math.Atan(float64(x))) }
func sinh[T Float](x T) T        { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T        { return T(math.Cosh(float64(x))) }
func tanh[T Float](x T) T        { return T(math.Tanh(float64(x))) }
func asinh[T Float](x T) T       { return T(math.Asinh(float64(x))) }
func atanh[T Float](x T) T       { return T(math.Atanh(float64(x))) }
func copysign[T Float](x, y T) T { return T(math.Copysign(float64(x), float64(y))) }
func hypot[T Float](x, y T) T    { return T(math.Hypot(float64(x), float64(y))) }
func atan2[T Float](x, y T) T    { return T(math.Atan2(float64(x), float64(y))) }
