package expmath

import (
	"errors"
	"math"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-expmath-rust/go/internal/fixture"
)

func padeFloats[T Float](args []string) []T {
	out := make([]T, len(args))
	for i, s := range args {
		out[i] = T(number(s))
	}
	return out
}

func padeCall[T Float](c replayCase) ([]any, error) {
	args := c.arguments()
	var values []T
	var err error
	switch c[0] {
	case "pade":
		l, m, w := int(number(args[0])), int(number(args[1])), int(number(args[2]))
		num, den := make([]T, l+1, l+m+2), make([]T, m+1)
		err = Pade(padeFloats[T](args[3:]), num, den, make([]T, w))
		num = append(num, den...)
		values = num
	case "pade_eval":
		l, m := int(number(args[0])), int(number(args[1]))
		var value T
		value, err = PadeEval(padeFloats[T](args[2:3+l]), padeFloats[T](args[3+l:4+l+m]), T(number(args[4+l+m])))
		values = []T{value}
	default:
		values = make([]T, int(number(args[0])))
		err = seriesFunction[T](c[0])(padeFloats[T](args[1:]), values)
	}
	out := make([]any, len(values))
	for i, value := range values {
		out[i] = fl(value)
	}
	return out, err
}

func seriesFunction[T Float](name string) func([]T, []T) error {
	switch name {
	case "series_reciprocal":
		return SeriesReciprocal[T]
	case "series_exp":
		return SeriesExp[T]
	case "series_log":
		return SeriesLog[T]
	default:
		panic("unknown series function: " + name)
	}
}

func padeReplay[T Float](t *testing.T, file string, want int) {
	t.Helper()
	table, err := fixture.Read("../tests/" + file)
	require(t, err == nil, err)
	counts := map[string]report{}
	var values []any
	var got error
	last := ""
	total := 0
	for _, row := range table.Rows {
		if row[0] != "pade" && row[0] != "pade_eval" && !strings.HasPrefix(row[0], "series_") {
			continue
		}
		c := replayCase(row)
		key := c[0] + ":" + c[1]
		if key != last {
			values, got = padeCall[T](c)
			last = key
		}
		r := counts[c[0]]
		r.rows++
		total++
		expected := strings.Replace(c[4], "invalid:", "InvalidInput:", 1)
		if expected != "-" {
			require(t, errorMatches(choose(expected == "no_value", "NoValue", expected), got), row, got)
			r.errorRows++
		} else {
			require(t, got == nil, row, got)
			require(t, checkValue[T](c, values, &r), row, values)
		}
		counts[c[0]] = r
	}
	require(t, total == want, file, total)
	for name, r := range counts {
		t.Logf("%s %s: %+v", file, name, r)
	}
	if want == 101 {
		require(t, counts["pade"].rows == 89 && counts["pade"].errorRows == 4 && counts["pade"].xRows == 85, counts)
		require(t, counts["pade_eval"].rows == 12 && counts["pade_eval"].errorRows == 4, counts)
	}
}

func TestPadePadeEvalSeriesReciprocalSeriesExpSeriesLogReplay(t *testing.T) {
	padeReplay[float64](t, "fixtures/cases.tsv", 101)
	padeReplay[float32](t, "fixtures/cases_f32.tsv", 101)
	padeReplay[float64](t, "data/series.tsv", 423)
	padeReplay[float32](t, "data/series_f32.tsv", 423)
}

func padeExpSeries() []float64 {
	c := make([]float64, 7)
	c[0] = 1
	for k := 1; k < len(c); k++ {
		c[k] = c[k-1] / float64(k)
	}
	return c
}

func padeResidual(t *testing.T, c, num, den []float64) {
	t.Helper()
	for i := range c {
		sum := 0.0
		for j := 0; j <= min(i, len(den)-1); j++ {
			sum += den[j] * c[i-j]
		}
		if i < len(num) {
			sum -= num[i]
		}
		require(t, math.Abs(sum) < 1e-14, i, sum)
	}
}

func TestPadePolynomialGeometricResidualAndValue(t *testing.T) {
	c := padeExpSeries()
	num, den := make([]float64, 5), make([]float64, 1)
	require(t, Pade(c, num, den, nil) == nil, num, den)
	require(t, slices.Equal(num, c[:5]) && den[0] == 1, num, den)
	num, den = make([]float64, 1), make([]float64, 2)
	require(t, Pade([]float64{1, 1}, num, den, make([]float64, 2)) == nil, num, den)
	require(t, num[0] == 1 && slices.Equal(den, []float64{1, -1}), num, den)
	num, den = make([]float64, 4), make([]float64, 4)
	require(t, Pade(c, num, den, make([]float64, 12)) == nil, num, den)
	padeResidual(t, c, num, den)
	y, err := PadeEval(num, den, 0.1)
	require(t, err == nil && math.Abs(y-math.Exp(0.1)) < 1e-9, y, err)
}

func TestPadeLog1pTypesAgree(t *testing.T) {
	c := []float64{0, 1, -0.5, 1.0 / 3, -0.25}
	c32 := make([]float32, len(c))
	for i, v := range c {
		c32[i] = float32(v)
	}
	n64, d64 := make([]float64, 3), make([]float64, 3)
	n32, d32 := make([]float32, 3), make([]float32, 3)
	require(t, Pade(c, n64, d64, make([]float64, 6)) == nil, n64, d64)
	require(t, Pade(c32, n32, d32, make([]float32, 6)) == nil, n32, d32)
	for _, pair := range []struct {
		a []float64
		b []float32
	}{{n64, n32}, {d64, d32}} {
		for i, a := range pair.a {
			b := pair.b[i]
			require(t, math.Abs(a-float64(b)) <= 1e-5*math.Abs(a), a, b)
		}
	}
	for _, x := range []float32{-0.25, 0.125, 0.5} {
		a, e := PadeEval(n64, d64, float64(x))
		b, f := PadeEval(n32, d32, x)
		require(t, e == nil && f == nil && math.Abs(a-float64(b)) <= 1e-5*math.Abs(a), a, b, e, f)
	}
}

func TestPadeInputChecksPrecedeWrites(t *testing.T) {
	for _, tc := range []struct {
		c       []float64
		n, d, w int
		name    string
	}{
		{nil, 0, 0, 0, "num"},
		{nil, 2, 0, 0, "den"},
		{[]float64{math.NaN()}, 2, 2, 0, "c"},
		{[]float64{1, math.Inf(1), 1}, 2, 2, 0, "c"},
		{[]float64{1, 1, 0.5}, 2, 2, 1, "work"},
	} {
		num, den, work := []float64{7, 7}, []float64{8, 8}, []float64{9, 9}
		err := Pade(tc.c, num[:tc.n], den[:tc.d], work[:tc.w])
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == tc.name, tc.name, err)
		require(t, slices.Equal(num, []float64{7, 7}) && slices.Equal(den, []float64{8, 8}) && slices.Equal(work, []float64{9, 9}), num, den, work)
	}
	num, den := make([]float64, 2), make([]float64, 2)
	require(t, errors.Is(Pade([]float64{1, 0, -0.5}, num, den, make([]float64, 2)), ErrNoValue), num, den)
}

func TestPadePivotSwapAndUnusedTails(t *testing.T) {
	c := []float64{1, 0, 1, 2, 3, math.NaN()}
	num, den := make([]float64, 3), make([]float64, 3)
	work := make([]float64, 8)
	for i := range work {
		work[i] = math.NaN()
	}
	require(t, Pade(c, num, den, work) == nil, num, den)
	padeResidual(t, c[:5], num, den)
	for _, v := range work[6:] {
		require(t, math.Float64bits(v) == math.Float64bits(math.NaN()), v)
	}
}

func TestPadeEvalChecksPolesAndOverflow(t *testing.T) {
	for _, tc := range []struct {
		num, den []float64
		x        float64
		name     string
	}{
		{nil, nil, math.NaN(), "num"},
		{[]float64{math.NaN()}, nil, math.NaN(), "num"},
		{[]float64{1}, nil, math.NaN(), "den"},
		{[]float64{1}, []float64{math.Inf(1)}, math.NaN(), "den"},
		{[]float64{1}, []float64{1}, math.NaN(), "x"},
	} {
		_, err := PadeEval(tc.num, tc.den, tc.x)
		require(t, errorMatches("InvalidInput:"+tc.name, err), tc, err)
	}
	for _, tc := range []struct {
		num, den []float64
		x        float64
	}{
		{[]float64{1}, []float64{1, -1}, 1},
		{[]float64{1}, []float64{math.Copysign(0, -1)}, 0},
		{[]float64{math.MaxFloat64, math.MaxFloat64}, []float64{1}, 2},
	} {
		_, err := PadeEval(tc.num, tc.den, tc.x)
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), tc, err)
	}
	err := Pade([]float64{0x1p-1022, math.MaxFloat64}, make([]float64, 1), make([]float64, 2), make([]float64, 2))
	require(t, errors.Is(err, ErrNoValue), err)
}

func seriesExact[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []int{1, 8, 16, 32} {
		f, out := make([]T, n), make([]T, n)
		f[0] = 1
		if n > 1 {
			f[1] = -1
		}
		require(t, SeriesReciprocal(f, out) == nil, out)
		for _, v := range out {
			require(t, math.Float64bits(float64(v)) == math.Float64bits(1), v)
		}
		clear(f)
		require(t, SeriesExp(f, out) == nil && out[0] == 1, out)
		f[0] = 1
		require(t, SeriesLog(f, out) == nil, out)
		for _, v := range out {
			require(t, math.Float64bits(float64(v)) == 0, v)
		}
	}
}

func TestSeriesReciprocalSeriesExpSeriesLogRoutePExact(t *testing.T) {
	seriesExact[float64](t)
	seriesExact[float32](t)
}

func TestSeriesReciprocalSeriesExpSeriesLogUnusedTailAndValidation(t *testing.T) {
	for _, name := range []string{"series_reciprocal", "series_exp", "series_log"} {
		f := seriesFunction[float64](name)
		out := []float64{7, 7}
		require(t, errorMatches("InvalidInput:f", f([]float64{1, math.NaN()}, out)), name)
		require(t, slices.Equal(out, []float64{7, 7}), out)
		require(t, f([]float64{1, 0, math.NaN()}, out) == nil, name)
		single := make([]float64, 1)
		require(t, f([]float64{1}, single) == nil, name)
		require(t, math.Float64bits(out[0]) == math.Float64bits(single[0]), name)
	}
}
