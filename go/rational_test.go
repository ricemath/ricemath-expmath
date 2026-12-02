package expmath

import (
	"fmt"
	"math"
	"math/big"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-expmath-rust/go/internal/fixture"
)

func rationalReplay[T Float](t *testing.T) {
	t.Helper()
	table, err := cases[T]()
	require(t, err == nil, err)
	counts := map[string]report{"best_rational": {}, "rational_within": {}}
	for _, row := range table.Rows {
		r, ok := counts[row[0]]
		if !ok {
			continue
		}
		c := replayCase(row)
		a := c.arguments()
		x := T(number(a[0]))
		var p int64
		var q uint32
		if c[0] == "best_rational" {
			bound := parsed(strconv.ParseUint(a[1], 10, 32))
			p, q, err = BestRational(x, rationalTestU32(t, int64(bound)))
		} else {
			p, q, err = RationalWithin(x, T(number(a[1])))
		}
		r.rows++
		if c[4] != "-" {
			r.errorRows++
			require(t, errorMatches(c[4], err), c, err)
		} else {
			require(t, err == nil && checkValue[T](c, []any{p, q}, &r), c, p, q, err)
		}
		counts[c[0]] = r
	}
	require(t, counts["best_rational"].rows == 37 && counts["best_rational"].errorRows == 5, counts)
	require(t, counts["rational_within"].rows == 31 && counts["rational_within"].errorRows == 7, counts)
	t.Logf("float32=%v: %+v", is32[T](), counts)
}

func TestBestRationalRationalWithinReplayF64AndF32(t *testing.T) {
	rationalReplay[float64](t)
	rationalReplay[float32](t)
}

func TestFareyNeighborsSimplestBetweenFixtureRowsPassExactly(t *testing.T) {
	table, err := fixture.Read("../tests/data/farey.tsv")
	require(t, err == nil, err)
	errorsSeen := 0
	for _, row := range table.Rows {
		c := replayCase(row)
		v := c.ints(0)
		var got string
		if c[0] == "farey_neighbors" {
			a, b, d, e, callErr := FareyNeighbors(v[0], rationalTestU32(t, v[1]), rationalTestU32(t, v[2]))
			err = callErr
			got = fmt.Sprintf("%d/%d %d/%d", a, b, d, e)
			if err == nil {
				fareyIdentities(t, v, a, b, d, e)
			}
		} else {
			p, q, callErr := SimplestBetween(v[0], rationalTestU32(t, v[1]), v[2], rationalTestU32(t, v[3]))
			err = callErr
			got = fmt.Sprintf("%d/%d", p, q)
		}
		if strings.HasPrefix(c[3], "error:") {
			errorsSeen++
			require(t, errorMatches("InvalidInput:"+strings.TrimPrefix(c[3], "error:"), err), c, err)
		} else {
			require(t, err == nil && got == c[3], c, got, err)
		}
	}
	require(t, len(table.Rows) == 173, len(table.Rows))
	t.Logf("farey: rows=%d errorRows=%d", len(table.Rows), errorsSeen)
}

func fareyIdentities(t *testing.T, v []int64, a int64, b uint32, c int64, d uint32) {
	t.Helper()
	determinant := func(x int64, y uint32, z int64, w uint32) *big.Int {
		return new(big.Int).Sub(new(big.Int).Mul(big.NewInt(x), big.NewInt(int64(y))), new(big.Int).Mul(big.NewInt(z), big.NewInt(int64(w))))
	}
	require(t, determinant(v[0], b, a, rationalTestU32(t, v[1])).Cmp(big.NewInt(1)) == 0, v, a, b)
	require(t, determinant(c, rationalTestU32(t, v[1]), v[0], d).Cmp(big.NewInt(1)) == 0, v, c, d)
	require(t, int64(b)+v[1] > v[2] && int64(d)+v[1] > v[2], v, b, d)
	p, q, err := SimplestBetween(a, b, c, d)
	require(t, err == nil && p == v[0] && int64(q) == v[1], v, p, q, err)
}

func TestSimplestBetweenIntervalAndSymmetry(t *testing.T) {
	for _, v := range [][6]int64{{1, 3, 1, 2, 2, 5}, {-1, 3, 1, 4, 0, 1}, {3, 2, 2, 1, 5, 3}, {1, 3, 2, 3, 1, 2}, {2, 7, 1, 2, 1, 3}, {-1, 2, -2, 7, -1, 3}} {
		p, q, err := SimplestBetween(v[0], rationalTestU32(t, v[1]), v[2], rationalTestU32(t, v[3]))
		require(t, err == nil && p == v[4] && int64(q) == v[5], v, p, q, err)
	}
}

func TestBestRationalKnownValuesAndSymmetry(t *testing.T) {
	for _, v := range []struct {
		x     float64
		bound uint32
		p     int64
		q     uint32
	}{{math.Pi, 113, 355, 113}, {math.Pi, 7, 22, 7}} {
		p, q, err := BestRational(v.x, v.bound)
		require(t, err == nil && p == v.p && q == v.q, v, p, q, err)
	}
	p, q, err := BestRational(math.E, 1000)
	require(t, err == nil, err)
	n, d, err := BestRational(-math.E, 1000)
	require(t, err == nil && n == -p && d == q, n, d, err)
	p, q, err = BestRational(float32(0.1), 1<<31)
	require(t, err == nil && p == 13421773 && q == 134217728, p, q, err)
	_, _, err = BestRational(1.5, 0)
	require(t, errorMatches("InvalidInput:max_den", err), err)
}

func TestBestRationalBoundedBestAgainstBruteForce(t *testing.T) {
	for _, x := range []float64{7071.0 / 10000, 2.3456, -1.618} {
		for bound := uint32(1); bound <= 60; bound++ {
			p, q, err := BestRational(x, bound)
			require(t, err == nil, err)
			distance := math.Abs(x - float64(p)/float64(q))
			for d := uint32(1); d <= bound; d++ {
				candidate := math.Round(x*float64(d)) / float64(d)
				require(t, distance <= math.Abs(x-candidate)+1e-12, x, bound, p, q)
			}
		}
	}
}

func TestBestRationalRationalWithinExactTiesEndpointsAndSignedZero(t *testing.T) {
	for _, x := range []float64{0, math.Copysign(0, -1)} {
		p, q, err := BestRational(x, 1)
		require(t, err == nil && p == 0 && q == 1, p, q, err)
		p, q, err = RationalWithin(x, 1)
		require(t, err == nil && p == 0 && q == 1, p, q, err)
	}
	for _, v := range []struct {
		x     float64
		bound uint32
		p     int64
		q     uint32
	}{{0.5, 1, 0, 1}, {-1.5, 1, -2, 1}, {0.25, 1, 0, 1}, {0.25, 2, 0, 1}, {-0.25, 2, 0, 1}, {0x1p-30, 1 << 30, 1, 1 << 30}} {
		p, q, err := BestRational(v.x, v.bound)
		require(t, err == nil && p == v.p && q == v.q, v, p, q, err)
	}
	for _, v := range []struct {
		x, tol float64
		p      int64
		q      uint32
	}{{1.5, 0.5, 1, 1}, {-1.5, 0.5, -2, 1}, {0.375, 0.125, 1, 2}, {-0.375, 0.125, -1, 2}, {0x1p-30, 0x1p-30, 0, 1}, {-0x1p-30, 0x1p-30, 0, 1}} {
		p, q, err := RationalWithin(v.x, v.tol)
		require(t, err == nil && p == v.p && q == v.q, v, p, q, err)
	}
}

func TestFareyNeighborsSimplestBetweenInvalidArgumentOrder(t *testing.T) {
	for _, v := range []struct {
		p    int64
		q, n uint32
		name string
	}{{0, 0, 0, "q"}, {2, 4, 4, "p"}, {1, 2, 1, "n"}, {math.MinInt64, 1, 0, "p"}, {1, 1, 1<<31 + 1, "n"}} {
		_, _, _, _, err := FareyNeighbors(v.p, v.q, v.n)
		require(t, errorMatches("InvalidInput:"+v.name, err), v, err)
	}
	for _, v := range []struct {
		p1   int64
		q1   uint32
		p2   int64
		q2   uint32
		name string
	}{{1, 0, 2, 0, "q1"}, {1, 2, 2, 0, "q2"}, {math.MaxInt64, 2, 2, 1, "p1"}, {2, 1, 1, 1, "p2"}, {0, 1, math.MinInt64, 1, "p2"}} {
		_, _, err := SimplestBetween(v.p1, v.q1, v.p2, v.q2)
		require(t, errorMatches("InvalidInput:"+v.name, err), v, err)
	}
}

func TestBestRationalRationalWithinInputChecksFollowDeclaredOrder(t *testing.T) {
	for _, v := range []struct {
		x     float64
		bound uint32
		want  string
	}{{math.NaN(), 0, "InvalidInput:x"}, {math.SmallestNonzeroFloat64, 0, "InvalidInput:max_den"}, {0, 1<<31 + 1, "InvalidInput:max_den"}, {math.SmallestNonzeroFloat64, 1, "NoValue"}, {1 << 30, 1, "NoValue"}} {
		_, _, err := BestRational(v.x, v.bound)
		require(t, errorMatches(v.want, err), v, err)
	}
	_, _, err := RationalWithin(math.Inf(1), math.NaN())
	require(t, errorMatches("InvalidInput:x", err), err)
	for _, tol := range []float64{0, -1, math.NaN(), math.Inf(1), math.SmallestNonzeroFloat64} {
		_, _, err = RationalWithin(math.SmallestNonzeroFloat64, tol)
		require(t, errorMatches("InvalidInput:tol", err), tol, err)
	}
	for _, x := range []float64{math.SmallestNonzeroFloat64, 1 << 30} {
		_, _, err = RationalWithin(x, 1)
		require(t, errorMatches("NoValue", err), x, err)
	}
}

func TestRationalWithinToleranceAndSmallestDenominator(t *testing.T) {
	for _, x := range []float64{math.Pi, math.Sqrt2, 0.3} {
		for _, tol := range []float64{1e-2, 1e-4, 1e-6} {
			p, q, err := RationalWithin(x, tol)
			require(t, err == nil, err)
			require(t, math.Abs(float64(p)/float64(q)-x) <= tol+1e-15, x, tol, p, q)
			for d := uint32(1); d < q; d++ {
				require(t, math.Ceil((x-tol)*float64(d)) > math.Floor((x+tol)*float64(d)), x, tol, d)
			}
		}
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"cf_terms": CfTerms[float64], "convergents": Convergents, "cf_value": CfValue[float64],
		"find_poly": FindPoly[float64], "identify_linear": IdentifyLinear[float64], "lll_reduce": LllReduce,
		"hermite_normal_form": HermiteNormalForm, "smith_normal_form": SmithNormalForm, "integer_kernel": IntegerKernel, "solve_integer": SolveInteger,
		"pade": Pade[float64], "pade_eval": PadeEval[float64], "series_reciprocal": SeriesReciprocal[float64], "series_exp": SeriesExp[float64], "series_log": SeriesLog[float64], "pslq": Pslq[float64],
		"sqrt_cf": SqrtCf, "pell": Pell, "quadratic_cf": QuadraticCf, "pell_negative": PellNegative, "pell_nth": PellNth, "pell_general": PellGeneral, "pell_general_next": PellGeneralNext,
		"farey_neighbors": FareyNeighbors, "simplest_between": SimplestBetween, "best_rational": BestRational[float64], "rational_within": RationalWithin[float64],
	}
	seen := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"contfrac", "identify", "lll", "pade", "pslq", "quadratic", "rational"} {
		data, err := os.ReadFile(filepath.Clean(filepath.Join("../src", module+".rs")))
		require(t, err == nil, err)
		text := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(text, -1) {
			name := match[1]
			require(t, ports[name] != nil && !seen[name], name)
			seen[name] = true
		}
	}
	require(t, len(ports) == 27 && len(seen) == len(ports), len(seen), len(ports))
	for name := range ports {
		require(t, seen[name], name)
	}
}

func rationalTestU32(t *testing.T, v int64) uint32 {
	t.Helper()
	if v < 0 || v > math.MaxUint32 {
		t.Fatalf("outside uint32: %d", v)
		return 0
	}
	return uint32(v)
}
