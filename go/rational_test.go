package expmath

import (
	"fmt"
	"math"
	"math/big"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	"ricemath.com/expmath/internal/fixture"
)

func rationalReplay[T Float](t *testing.T) {
	t.Helper()
	for _, file := range []string{choose(is32[T](), "cases_f32.tsv", "cases.tsv"), "farey.tsv"} {
		table, err := rationalTable(t, file)
		require(t, err == nil, err)
		counts := map[string]report{"best_rational": {}, "rational_within": {}, "farey_neighbors": {}, "simplest_between": {}}
		for _, row := range table.Rows {
			c := replayCase(row)
			r, ok := counts[c[0]]
			if !ok {
				continue
			}
			v, args := c.ints(0), c.arguments()
			var p int64
			var q uint32
			var got string
			switch c[0] {
			case "best_rational":
				p, q, err = BestRational(T(number(args[0])), rationalTestU32(t, v[1]))
			case "rational_within":
				p, q, err = RationalWithin(T(number(args[0])), T(number(args[1])))
			case "farey_neighbors":
				var a, d int64
				var b, e uint32
				a, b, d, e, err = FareyNeighbors(v[0], rationalTestU32(t, v[1]), rationalTestU32(t, v[2]))
				got = fmt.Sprintf("%d/%d %d/%d", a, b, d, e)
				if err == nil {
					fareyIdentities(t, v, a, b, d, e)
				}
			case "simplest_between":
				p, q, err = SimplestBetween(v[0], rationalTestU32(t, v[1]), v[2], rationalTestU32(t, v[3]))
				got = fmt.Sprintf("%d/%d", p, q)
			}
			r.rows++
			want := "-"
			pass := err == nil && got == c[3]
			if strings.HasSuffix(file, "farey.tsv") {
				want = choose(strings.HasPrefix(c[3], "error:"), "InvalidInput:"+strings.TrimPrefix(c[3], "error:"), "-")
			} else {
				want = c[4]
				pass = err == nil && checkValue[T](c, []any{p, q}, &r)
			}
			r.errorRows += choose(want != "-", 1, 0)
			require(t, (want != "-" && errorMatches(want, err)) || (want == "-" && pass), c, p, q, got, err)
			counts[c[0]] = r
		}
		if strings.HasSuffix(file, "farey.tsv") {
			require(t, counts["farey_neighbors"].rows+counts["simplest_between"].rows == 173, counts)
		} else {
			require(t, counts["best_rational"].rows == 37 && counts["best_rational"].errorRows == 5 && counts["rational_within"].rows == 31 && counts["rational_within"].errorRows == 7, counts)
		}
		t.Logf("%s: %+v", file, counts)
	}
}

func TestBestRationalRationalWithinFareyNeighborsSimplestBetweenReplayF64AndF32(t *testing.T) {
	rationalReplay[float64](t)
	rationalReplay[float32](t)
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

// One table checks both APIs' values, tie rules, signed zero and validation order.
func TestBestRationalRationalWithinKnownValuesTiesEndpointsAndInputOrder(t *testing.T) {
	for _, group := range [][]struct {
		x, arg float64
		within bool
		p      int64
		q      uint32
		want   string
	}{
		{{math.Pi, 113, false, 355, 113, ""}, {math.Pi, 7, false, 22, 7, ""}},
		{{0, 1, false, 0, 1, ""}, {math.Copysign(0, -1), 1, false, 0, 1, ""}, {0, 1, true, 0, 1, ""}, {math.Copysign(0, -1), 1, true, 0, 1, ""}},
		{{0.5, 1, false, 0, 1, ""}, {-1.5, 1, false, -2, 1, ""}, {0.25, 1, false, 0, 1, ""}, {0.25, 2, false, 0, 1, ""}, {-0.25, 2, false, 0, 1, ""}, {0x1p-30, 1 << 30, false, 1, 1 << 30, ""}},
		{{1.5, 0.5, true, 1, 1, ""}, {-1.5, 0.5, true, -2, 1, ""}, {0.375, 0.125, true, 1, 2, ""}, {-0.375, 0.125, true, -1, 2, ""}, {0x1p-30, 0x1p-30, true, 0, 1, ""}, {-0x1p-30, 0x1p-30, true, 0, 1, ""}},
		{{1.5, 0, false, 0, 0, "InvalidInput:max_den"}, {math.NaN(), 0, false, 0, 0, "InvalidInput:x"}, {math.SmallestNonzeroFloat64, 0, false, 0, 0, "InvalidInput:max_den"}, {0, 1<<31 + 1, false, 0, 0, "InvalidInput:max_den"}},
		{{math.SmallestNonzeroFloat64, 1, false, 0, 0, "NoValue"}, {1 << 30, 1, false, 0, 0, "NoValue"}, {math.Inf(1), math.NaN(), true, 0, 0, "InvalidInput:x"}},
		{{math.SmallestNonzeroFloat64, 0, true, 0, 0, "InvalidInput:tol"}, {math.SmallestNonzeroFloat64, -1, true, 0, 0, "InvalidInput:tol"}, {math.SmallestNonzeroFloat64, math.NaN(), true, 0, 0, "InvalidInput:tol"}, {math.SmallestNonzeroFloat64, math.Inf(1), true, 0, 0, "InvalidInput:tol"}, {math.SmallestNonzeroFloat64, math.SmallestNonzeroFloat64, true, 0, 0, "InvalidInput:tol"}},
		{{math.SmallestNonzeroFloat64, 1, true, 0, 0, "NoValue"}, {1 << 30, 1, true, 0, 0, "NoValue"}},
	} {
		for _, v := range group {
			var p int64
			var q uint32
			var err error
			if v.within {
				p, q, err = RationalWithin(v.x, v.arg)
			} else {
				p, q, err = BestRational(v.x, uint32(v.arg))
			}
			require(t, (v.want != "" && errorMatches(v.want, err)) || (v.want == "" && err == nil && p == v.p && q == v.q), v, p, q, err)
		}
	}
	p, q, err := BestRational(math.E, 1000)
	require(t, err == nil, err)
	n, d, err := BestRational(-math.E, 1000)
	require(t, err == nil && n == -p && d == q, n, d, err)
	p, q, err = BestRational(float32(0.1), 1<<31)
	require(t, err == nil && p == 13421773 && q == 134217728, p, q, err)
}

func TestFareyNeighborsSimplestBetweenInvalidArgumentOrder(t *testing.T) {
	for name, inputs := range map[string][][]int64{
		"q": {{0, 0, 0}}, "p": {{2, 4, 4}, {math.MinInt64, 1, 0}}, "n": {{1, 2, 1}, {1, 1, 1<<31 + 1}},
		"q1": {{1, 0, 2, 0}}, "q2": {{1, 2, 2, 0}}, "p1": {{math.MaxInt64, 2, 2, 1}},
		"p2": {{2, 1, 1, 1}, {0, 1, math.MinInt64, 1}},
	} {
		for _, a := range inputs {
			var err error
			if len(a) == 3 {
				_, _, _, _, err = FareyNeighbors(a[0], rationalTestU32(t, a[1]), rationalTestU32(t, a[2]))
			} else {
				_, _, err = SimplestBetween(a[0], rationalTestU32(t, a[1]), a[2], rationalTestU32(t, a[3]))
			}
			require(t, errorMatches("InvalidInput:"+name, err), a, err)
		}
	}
}

func TestBestRationalBoundedBestAgainstBruteForceAndRationalWithinSmallestDenominator(t *testing.T) {
	for _, x := range []float64{7071.0 / 10000, 2.3456, -1.618, math.Pi, math.Sqrt2, 0.3} {
		for bound := uint32(1); bound <= 60; bound++ {
			p, q, err := BestRational(x, bound)
			require(t, err == nil, err)
			distance := math.Abs(x - float64(p)/float64(q))
			for d := uint32(1); d <= bound; d++ {
				require(t, distance <= math.Abs(x-math.Round(x*float64(d))/float64(d))+1e-12, x, bound, p, q)
			}
		}
		for _, tol := range []float64{1e-2, 1e-4, 1e-6} {
			p, q, err := RationalWithin(x, tol)
			require(t, err == nil && math.Abs(float64(p)/float64(q)-x) <= tol+1e-15, x, tol, p, q, err)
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
		data, err := os.ReadFile(filepath.Clean(filepath.Join("..", "src", module+".rs")))
		require(t, err == nil, err)
		text := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(text, -1) {
			name := match[1]
			require(t, ports[name] != nil && !seen[name], name)
			seen[name] = true
		}
	}
	require(t, len(ports) == 27 && len(seen) == len(ports), len(seen), len(ports))
}

func rationalTestU32(t *testing.T, v int64) uint32 {
	t.Helper()
	if v < 0 || v > math.MaxUint32 {
		t.Fatalf("outside uint32: %d", v)
		return 0
	}
	return uint32(v)
}

// rationalTable reads a fixture copy in go/testdata or the Farey table of the repository.
func rationalTable(t *testing.T, file string) (*fixture.Table, error) {
	t.Helper()
	if file == "farey.tsv" {
		return fixture.Parse(repoFile(t, "tests/data/farey.tsv"))
	}
	return fixture.Read("testdata/fixtures/" + file)
}
