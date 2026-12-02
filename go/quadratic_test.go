package expmath

import (
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-expmath-rust/go/internal/fixture"
)

func quadraticCall(t *testing.T, c replayCase) (any, error) {
	t.Helper()
	args := c.arguments()
	u := func(i int) uint64 { return parsed(strconv.ParseUint(args[i], 10, 64)) }
	s := func(i int) int64 { return parsed(strconv.ParseInt(args[i], 10, 64)) }
	size := func(i int) int { return parsed(strconv.Atoi(args[i])) }
	switch c[0] {
	case "sqrt_cf":
		return quadraticSqrt(u(0), size(1)), nil
	case "quadratic_cf":
		terms := make([]int64, size(3))
		for i := range terms {
			terms[i] = math.MinInt64
		}
		pre, period, err := QuadraticCf(s(0), s(1), u(2), terms)
		if err == nil {
			for _, v := range terms[min(pre+period, len(terms)):] {
				require(t, v == math.MinInt64, c, terms)
			}
		}
		return append([]int64{int64(pre), int64(period)}, terms[:min(pre+period, len(terms))]...), err
	case "pell_general":
		out := make([][2]uint64, size(2))
		for i := range out {
			out[i] = [2]uint64{math.MaxUint64, math.MaxUint64}
		}
		n, err := PellGeneral(u(0), s(1), out)
		values := []any{n}
		for i, pair := range out {
			if i < n {
				values = append(values, pair[0], pair[1])
			} else if err == nil {
				require(t, pair == [2]uint64{math.MaxUint64, math.MaxUint64}, c, out)
			}
		}
		return values, err
	default:
		return quadraticPairCall(t, c, u)
	}
}

func quadraticSqrt(n uint64, slots int) []any {
	terms := make([]uint64, slots)
	a, period := SqrtCf(n, terms)
	values := make([]any, 2, 2+min(period, len(terms)))
	values[0], values[1] = a, period
	for _, term := range terms[:min(period, len(terms))] {
		values = append(values, term)
	}
	return values
}

func quadraticPairCall(t *testing.T, c replayCase, u func(int) uint64) (any, error) {
	t.Helper()
	x, y, err := uint64(0), uint64(0), error(nil)
	switch c[0] {
	case "pell":
		x, y, err = Pell(u(0))
	case "pell_negative":
		x, y, err = PellNegative(u(0))
	case "pell_nth":
		k := u(1)
		if k <= math.MaxUint32 {
			x, y, err = PellNth(u(0), uint32(k))
		}
	case "pell_general_next":
		x, y, err = PellGeneralNext(u(0), u(1), u(2))
	default:
		t.Fatalf("unknown quadratic function: %s", c[0])
	}
	return []uint64{x, y}, err
}

func quadraticReplay(t *testing.T, file string, want int) {
	t.Helper()
	table, err := fixture.Read("../tests/" + file)
	require(t, err == nil, err)
	counts := map[string]report{"sqrt_cf": {}, "pell": {}, "quadratic_cf": {}, "pell_negative": {}, "pell_nth": {}, "pell_general": {}, "pell_general_next": {}}
	rows := 0
	for _, row := range table.Rows {
		r, ok := counts[row[0]]
		if !ok {
			continue
		}
		c := replayCase(row)
		got, err := quadraticCall(t, c)
		r.rows++
		rows++
		expected := strings.Replace(c[4], "invalid:", "InvalidInput:", 1)
		if expected != "-" {
			require(t, errorMatches(choose(expected == "no_value", "NoValue", expected), err), row, got, err)
			r.errorRows++
		} else {
			require(t, err == nil && checkValue[float64](c, got, &r), row, got, err)
		}
		counts[c[0]] = r
	}
	require(t, rows == want, file, rows, want)
	if strings.HasPrefix(file, "fixtures/") {
		require(t, counts["sqrt_cf"].rows == 190 && counts["pell"].rows == 31 && counts["pell"].errorRows == 7, counts)
	}
	t.Logf("%s: %+v", file, counts)
}

func TestSqrtCfPellQuadraticCfPellGeneralReplay(t *testing.T) {
	for file, count := range map[string]int{"fixtures/cases.tsv": 221, "fixtures/cases_f32.tsv": 221, "data/pell_general.tsv": 155, "data/quadratic_cf.tsv": 292} {
		t.Run(file, func(t *testing.T) { quadraticReplay(t, file, count) })
	}
}
