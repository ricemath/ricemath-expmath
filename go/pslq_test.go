package expmath

import (
	"math"
	"slices"
	"strconv"
	"testing"
)

func relationCall[T Float](c replayCase) ([]int64, error) {
	a := c.arguments()
	bound := parsed(strconv.ParseInt(a[0], 10, 64))
	steps, err := strconv.ParseUint(a[1], 10, 32)
	if err != nil {
		return nil, err
	}
	if steps > math.MaxUint32 {
		return nil, &NoValueError{"fixture iteration count outside uint32"}
	}
	iterations := uint32(steps)
	values := make([]T, len(a))
	for i, s := range a {
		values[i] = T(number(s))
	}
	if c[0] == "pslq" {
		width := len(a) - 2
		if c[1] == "short_rel" {
			width--
		}
		out := make([]int64, width)
		_, err := Pslq(values[2:], bound, iterations, out)
		return out, err
	}
	width := parsed(strconv.Atoi(a[2]))
	if c[0] == "find_poly" {
		width++
	}
	out := make([]int64, width)
	var err error
	if c[0] == "find_poly" {
		err = FindPoly(values[3], bound, iterations, out)
	} else {
		err = IdentifyLinear(values[3], values[4:], bound, iterations, out)
	}
	return out, err
}

func relationReplay[T Float](t *testing.T, name string, rows, errors int) {
	t.Helper()
	table, err := cases[T]()
	require(t, err == nil, err)
	r := report{}
	for _, row := range table.Rows {
		c := replayCase(row)
		if c[0] != name {
			continue
		}
		out, got := relationCall[T](c)
		r.rows++
		if c[4] != "-" {
			r.errorRows++
			require(t, errorMatches(c[4], got), row, got)
		} else {
			require(t, got == nil && checkValue[T](c, out, &r), row, out, got)
		}
	}
	t.Logf("%s float32=%v: %+v", name, is32[T](), r)
	require(t, r.rows == rows && r.errorRows == errors, r)
}

func TestPslqReplay(t *testing.T) {
	relationReplay[float64](t, "pslq", 41, 8)
	relationReplay[float32](t, "pslq", 29, 8)
}

func TestPslqLogsPermutationAndScale(t *testing.T) {
	a, b, c := math.Log(2), math.Log(3), math.Log(6)
	for _, tc := range []struct {
		x    []float64
		want []int64
	}{
		{[]float64{a, b, c}, []int64{1, 1, -1}},
		{[]float64{c, a, b}, []int64{1, -1, -1}},
		{[]float64{a * 4, b * 4, c * 4}, []int64{1, 1, -1}},
	} {
		rel := make([]int64, 3)
		_, err := Pslq(tc.x, 100, 200, rel)
		require(t, err == nil && slices.Equal(rel, tc.want), rel, err)
		residual := 0.0
		for i, v := range rel {
			residual += float64(v) * tc.x[i]
		}
		require(t, math.Abs(residual) < 0x1p-30, residual)
	}
}

func pslqProperties[T Float](t *testing.T) {
	t.Helper()
	rel := make([]int64, 2)
	_, err := Pslq([]T{3, 4}, 100, 100, rel)
	require(t, err == nil && slices.Equal(rel, []int64{4, -3}), rel, err)
	for _, iterations := range []uint32{0, 20} {
		rel := []int64{9, 9, 9}
		n, err := Pslq([]T{1.5, 0, 2}, 10, iterations, rel)
		require(t, n == 0 && err == nil && slices.Equal(rel, []int64{0, 1, 0}), n, rel, err)
	}
	_, err = Pslq([]T{1, 2}, 0, 10, rel)
	require(t, errorMatches("InvalidInput:max_coeff", err), err)
	_, err = Pslq([]T{1, sqrt(T(2))}, 100, 1000, rel)
	require(t, errorMatches("NoValue", err), err)
}

func TestPslqSmallIntegersZeroEntryInvalidCoeffAndNoRelation(t *testing.T) {
	pslqProperties[float64](t)
	pslqProperties[float32](t)
}

func TestPslqValidationOrderAndNorm(t *testing.T) {
	for _, tc := range []struct {
		x     []float64
		width int
		bound int64
		want  string
	}{
		{nil, 0, 0, "InvalidInput:x"},
		{make([]float64, 9), 0, 0, "InvalidInput:x"},
		{[]float64{0, math.NaN()}, 0, 0, "InvalidInput:x"},
		{[]float64{0, math.Inf(-1)}, 0, 0, "InvalidInput:x"},
		{[]float64{0, 1}, 1, 0, "InvalidInput:rel"},
		{[]float64{0, 1}, 2, 0, "InvalidInput:max_coeff"},
		{[]float64{math.MaxFloat64, 1}, 2, 1, "NoValue"},
		{[]float64{math.SmallestNonzeroFloat64, math.SmallestNonzeroFloat64}, 2, 1, "NoValue"},
		{[]float64{1, 2}, 2, 1, "NoValue"},
	} {
		rel := []int64{9, 9}
		_, err := Pslq(tc.x, tc.bound, 0, rel[:tc.width])
		require(t, errorMatches(tc.want, err) && slices.Equal(rel, []int64{9, 9}), tc, rel, err)
	}
	rel := []int64{9, 9, 9}
	n, err := Pslq([]float64{0, 0, 1}, 1, 0, rel)
	require(t, n == 0 && err == nil && slices.Equal(rel, []int64{1, 0, 0}), rel, err)
}
