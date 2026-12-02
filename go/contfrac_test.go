package expmath

import (
	"errors"
	"math"
	"math/big"
	"reflect"
	"strings"
	"testing"
)

func TestReplayF64AndF32(t *testing.T) {
	replayContfrac[float64](t, 273)
	replayContfrac[float32](t, 166)
}

func replayContfrac[T Float](t *testing.T, terms int) {
	t.Helper()
	reports := []report{replayTerms(t, CfTerms[T]), replayConvergents[T](t, Convergents), replayValue(t, CfValue[T])}
	for i, r := range reports {
		t.Logf("replay %d: %+v", i, r)
	}
	require(t, !(reports[0].rows != terms || reports[0].errorRows != 6 || reports[1].rows != 221 || reports[1].errorRows != 7 || reports[2].rows != 11 || reports[2].errorRows != 3 || reports[2].xRows != 8), reports)
}

func TestCfTermsRoundTripAndDeterminant(t *testing.T) {
	for _, x := range []float64{math.Pi, math.E, math.Sqrt2, 0.1, -0.3, 123456.789, -2.75} {
		terms := make([]int64, 80)
		n, done, err := CfTerms(x, terms)
		require(t, err == nil && done, x, err)
		terms = terms[:n]
		p, q := make([]int64, n), make([]int64, n)
		require(t, !(err := Convergents(terms, p, q); err != nil), err)
		require(t, !(math.Float64bits(float64(p[n-1])/float64(q[n-1])) != math.Float64bits(x) || q[n-1]&(q[n-1]-1) != 0), x, p, q)
		for k := 1; k < n; k++ {
			d := new(big.Int).Mul(big.NewInt(p[k]), big.NewInt(q[k-1]))
			d.Sub(d, new(big.Int).Mul(big.NewInt(p[k-1]), big.NewInt(q[k])))
			want := int64(-1)
			if k%2 == 1 {
				want = 1
			}
			require(t, !(d.Cmp(big.NewInt(want)) != 0), x, k, d)
		}
		v, err := CfValue[float64](terms)
		require(t, !(err != nil || math.Abs(v-x) > 4*epsilon[float64]()*math.Abs(x)), x, v, err)
	}
}

func TestCfTermsPrefixesTypesAndLastTerm(t *testing.T) {
	full, short := make([]int64, 40), make([]int64, 5)
	n, _, err := CfTerms(math.Pi, full)
	require(t, !(err != nil), err)
	m, done, err := CfTerms(math.Pi, short)
	require(t, !(err != nil || m != 5 || done || !reflect.DeepEqual(short, full[:5]) || full[n-1] < 2), short, err)
	a, b := make([]int64, 40), make([]int64, 40)
	x := float32(0.1)
	na, da, ea := CfTerms(x, a)
	nb, db, eb := CfTerms(float64(x), b)
	require(t, !(ea != nil || eb != nil || na != nb || da != db || !reflect.DeepEqual(a, b)), a, b, ea, eb)
	v, err := CfValue[float32]([]int64{1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2})
	require(t, !(err != nil || math.Abs(float64(v)-math.Sqrt2) >= 1e-6), v, err)
}

func TestCfTermsBinaryFractionsAndEdges(t *testing.T) {
	for _, c := range []struct {
		x  float64
		p  string
		s  uint
		ok bool
	}{{0, "0", 0, true}, {math.Copysign(0, -1), "0", 0, true}, {0.375, "3", 3, true}, {-6, "-6", 0, true}, {0x1p62, "4611686018427387904", 0, true}, {0x1p-62, "1", 62, true}, {0x1p-1022, "", 0, false}, {math.MaxFloat64, "", 0, false}} {
		p, s, ok := binaryFraction(c.x)
		require(t, !(ok != c.ok || (ok && (p.String() != c.p || s != c.s))), c, p, s, ok)
	}
	terms := make([]int64, 3)
	n, done, err := CfTerms(0x1p-62, terms)
	require(t, !(err != nil || n != 2 || !done || terms[1] != 1<<62), terms, err)
	require(t, !(_, _, err := CfTerms(0x1p62, terms); !errors.Is(err, ErrNoValue)), err)
	n, done, err = CfTerms(float32(math.Copysign(0, -1)), terms)
	require(t, !(err != nil || n != 1 || !done), n, done, err)
}

func TestReplayRejectsWrongValues(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		_, failures := runReplay[float64]("cf_value", valueCase(func(a []int64) (float64, error) { v, e := CfValue[float64](a); return v * factor, e }))
		require(t, !(!strings.HasPrefix(failures, "failed rows")), "perturbation accepted", failures)
	}
	_, failures := runReplay[float64]("missing", valueCase(CfValue[float64]))
	require(t, !(!strings.Contains(failures, "no rows")), failures)
}

func TestCfValueFloatHelpers(t *testing.T) {
	checkFloatHelpers[float32](t)
	checkFloatHelpers[float64](t)
}

func checkFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		f       func(T) T
		x, want T
	}{ {floor[T], -1.5, -2}, {abs[T], -2, 2}, {round[T], -1.5, -2}, {sqrt[T], 4, 2}, {cbrt[T], 8, 2}, {exp[T], 0, 1}, {expM1[T], 0, 0}, {ln[T], 1, 0}, {ln1p[T], 0, 0}, {sin[T], 0, 0}, {cos[T], 0, 1}, {tan[T], 0, 0}, {asin[T], 0, 0}, {acos[T], 1, 0}, {atan[T], 0, 0}, {sinh[T], 0, 0}, {cosh[T], 0, 1}, {tanh[T], 0, 0}, {asinh[T], 0, 0}, {atanh[T], 0, 0},
	} {
		require(t, !(got := c.f(c.x); math.Float64bits(float64(got)) != math.Float64bits(float64(c.want))), c.x, got, c.want)
	}
	nan := fromF64[T](math.NaN())
	require(t, !(!isNaN(fmin(T(1), nan)) || fmin(nan, T(1)) != 1 || !isNaN(fmax(T(1), nan)) || fmax(nan, T(1)) != 1 || fmin(T(1), T(2)) != 1 || fmax(T(2), T(1)) != 2), "min/max NaN rule")
	require(t, !(copysign(T(1), T(-1)) != -1 || hypot(T(3), T(4)) != 5 || atan2(T(0), T(1)) != 0), "binary wrappers")
	for _, c := range []struct {
		x    float64
		want int64
		ok   bool
	}{{-1.5, -2, true}, {1.5, 2, true}, {-0x1p63, math.MinInt64, true}, {0x1p63, 0, false}, {math.Inf(1), 0, false}, {math.NaN(), 0, false}} {
		v, ok := roundToI64(fromF64[T](c.x))
		require(t, !(ok != c.ok || v != c.want), c, v, ok)
	}
}

func TestConvergentsChecksAndPartialOutput(t *testing.T) {
	for _, c := range []struct {
		terms, p, q []int64
		name        string
	}{
		{nil, nil, nil, "terms"},
		{[]int64{1, 0}, nil, nil, "terms"},
		{[]int64{1}, nil, nil, "p"},
		{[]int64{1}, make([]int64, 1), nil, "q"},
	} {
		err := Convergents(c.terms, c.p, c.q)
		var invalid *InvalidInputError
		require(t, !(!errors.As(err, &invalid) || invalid.Name != c.name), c, err)
	}
	p, q := []int64{7, 7}, []int64{7, 7}
	err := Convergents([]int64{math.MaxInt64, 2}, p, q)
	require(t, !(!errors.Is(err, ErrNoValue) || p[0] != math.MaxInt64 || q[0] != 1 || p[1] != 7 || q[1] != 7), p, q, err)
	for _, c := range []struct {
		x    float64
		name string
	}{{math.NaN(), "x"}, {0x1p62, "terms"}} {
		_, _, err := CfTerms(c.x, nil)
		var invalid *InvalidInputError
		require(t, !(!errors.As(err, &invalid) || invalid.Name != c.name), c, err)
	}
}

func require(t *testing.T, ok bool, detail ...any) {
 t.Helper()
 if !ok { t.Fatal(detail...) }
}
