package expmath

import (
	"math"
	"slices"
	"testing"
)

func TestFindPolyIdentifyLinearReplay(t *testing.T) {
	relationReplay[float64](t, "find_poly", 30, 6)
	relationReplay[float32](t, "find_poly", 21, 6)
	relationReplay[float64](t, "identify_linear", 21, 6)
	relationReplay[float32](t, "identify_linear", 17, 6)
}

func identifyProperties[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		x    T
		want []int64
	}{
		{T(0.75), []int64{-3, 4}}, {T(math.Sqrt2), []int64{-2, 0, 1}},
	} {
		poly := make([]int64, len(tc.want))
		err := FindPoly(tc.x, 100, 1000, poly)
		require(t, err == nil && slices.Equal(poly, tc.want), poly, err)
		residual, power := T(0), T(1)
		for _, c := range poly {
			residual = T(T(c)*power) + residual
			power *= tc.x
		}
		require(t, abs(residual) < choose(is32[T](), T(1e-6), T(1e-12)), residual)
	}
	pi := T(math.Pi)
	x := (T(3) + T(T(2)*pi)) / T(7)
	for _, scale := range []int64{1, 2} {
		coeffs := make([]int64, 3)
		err := IdentifyLinear(x, []T{T(scale) * pi, T(scale)}, 100, 1000, coeffs)
		require(t, err == nil && slices.Equal(coeffs, []int64{7 * scale, -2, -3}), coeffs, err)
	}
	err := IdentifyLinear(T(1), []T{1, 1, 1, 1, 1, 1, 1, 1}, 100, 1000, make([]int64, 9))
	require(t, errorMatches("InvalidInput:basis", err), err)
	ln2 := ln(T(2))
	err = IdentifyLinear(T(1.234), []T{ln2, 2 * ln2}, 100, 1000, make([]int64, 3))
	require(t, errorMatches("NoValue", err), err)
}

func TestFindPolyRationalAndSqrt2IdentifyLinearUnitPiInvalidBasisAndNoX(t *testing.T) {
	unit := make([]int64, 2)
	err := IdentifyLinear(math.Pi, []float64{math.Pi}, 100, 1000, unit)
	require(t, err == nil && slices.Equal(unit, []int64{1, -1}), unit, err)
	identifyProperties[float64](t)
	identifyProperties[float32](t)
}

func TestFindPolyIdentifyLinearValidationOrder(t *testing.T) {
	for _, tc := range []struct {
		x     float64
		n     int
		bound int64
		want  string
	}{
		{math.NaN(), 0, 0, "x"},
		{1, 1, 0, "coeffs"},
		{1, 9, 0, "coeffs"},
		{1, 2, 0, "max_coeff"},
		{math.MaxFloat64, 3, 1, "x"},
	} {
		out := make([]int64, tc.n)
		require(t, errorMatches("InvalidInput:"+tc.want, FindPoly(tc.x, tc.bound, 10, out)), tc)
	}
	for _, tc := range []struct {
		x     float64
		basis []float64
		n     int
		bound int64
		want  string
	}{
		{math.Inf(1), nil, 0, 0, "x"},
		{1, nil, 0, 0, "basis"},
		{1, []float64{math.NaN()}, 0, 0, "basis"},
		{1, []float64{1}, 1, 0, "coeffs"},
		{1, []float64{1}, 2, 0, "max_coeff"},
	} {
		out := []int64{9, 9}
		err := IdentifyLinear(tc.x, tc.basis, tc.bound, 10, out[:tc.n])
		require(t, errorMatches("InvalidInput:"+tc.want, err) && slices.Equal(out, []int64{9, 9}), tc, err)
	}
}
