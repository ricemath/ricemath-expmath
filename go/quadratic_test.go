package expmath

import (
	"errors"
	"math"
	"math/big"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-expmath-rust/go/internal/fixture"
)

func quadraticCall(t *testing.T, c replayCase) (any, error) {
	t.Helper()
	args := c.arguments()
	u := func(i int) uint64 {
		v, err := strconv.ParseUint(args[i], 10, 64)
		require(t, err == nil, args, err)
		return v
	}
	s := func(i int) int64 {
		v, err := strconv.ParseInt(args[i], 10, 64)
		require(t, err == nil, args, err)
		return v
	}
	size := func(i int) int { v, err := strconv.Atoi(args[i]); require(t, err == nil, args, err); return v }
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
		k, parseErr := strconv.ParseUint(c.arguments()[1], 10, 32)
		require(t, parseErr == nil, c, parseErr)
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

func quadraticResidual(t *testing.T, n, x, y uint64, c int64) {
	t.Helper()
	xx, yy := new(big.Int).SetUint64(x), new(big.Int).SetUint64(y)
	xx.Mul(xx, xx)
	yy.Mul(yy, yy)
	yy.Mul(yy, new(big.Int).SetUint64(n))
	require(t, xx.Sub(xx, yy).Cmp(big.NewInt(c)) == 0, n, x, y, c)
}

func TestSqrtCfPellResidualsPeriodsAndSquareRootExpansionsMatch(t *testing.T) {
	for n := uint64(2); n <= 300; n++ {
		a := uint64(math.Sqrt(float64(n)))
		if a*a == n {
			continue
		}
		old, general := make([]uint64, 300), make([]int64, 301)
		root, period := SqrtCf(n, old)
		require(t, period > 0 && period <= len(old), n, period)
		for i, term := range old {
			if i == period-1 {
				require(t, term == 2*root, n, old)
			}
		}
		for i := 0; i < period-1; i++ {
			require(t, old[i] == old[period-2-i], n, old)
		}
		pre, per, err := QuadraticCf(0, 1, n, general)
		require(t, err == nil && pre == 1 && per == period && general[0] == new(big.Int).SetUint64(root).Int64(), n, pre, per, err)
		for i := range period {
			require(t, general[i+1] == new(big.Int).SetUint64(old[i]).Int64(), n, i)
		}
		pre, per, err = QuadraticCf(0, 1, n, nil)
		require(t, err == nil && pre == 1 && per == period, n, err)
		x, y, err := Pell(n)
		if err == nil {
			quadraticResidual(t, n, x, y, 1)
		}
	}
}

func TestSqrtCfOneTermPeriodFamilyAndShortSlices(t *testing.T) {
	for _, a := range []uint64{1, 10, 1000, 1 << 31} {
		terms := []uint64{0, 0}
		root, period := SqrtCf(a*a+1, terms)
		x, y, err := Pell(a*a + 1)
		require(t, root == a && period == 1 && slices.Equal(terms, []uint64{2 * a, 0}) && err == nil && x == 2*a*a+1 && y == 2*a, a, terms, x, y, err)
	}
	long := make([]uint64, 40)
	root, period := SqrtCf(151, long)
	for size := 0; size <= 3; size++ {
		short := make([]uint64, size)
		a, p := SqrtCf(151, short)
		require(t, period > size && a == root && p == period && slices.Equal(short, long[:size]), size, short)
	}
}

func TestSqrtCfPellSquaresOverflowAndLargestInput(t *testing.T) {
	for _, a := range []uint64{0, 1, 4, 1<<32 - 1} {
		terms := []uint64{17, 17, 17}
		root, period := SqrtCf(a*a, terms)
		require(t, root == a && period == 0 && slices.Equal(terms, []uint64{17, 17, 17}), a, terms)
		for _, f := range []func(uint64) (uint64, uint64, error){Pell, PellNegative} {
			_, _, err := f(a * a)
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == "n", a, err)
		}
	}
	_, _, err := Pell(661)
	require(t, errors.Is(err, ErrNoValue), err)
	terms := make([]uint64, 3)
	root, period := SqrtCf(math.MaxUint64, terms)
	x, y, err := Pell(math.MaxUint64)
	require(t, root == 1<<32-1 && period == 2 && slices.Equal(terms, []uint64{1, 2 * root, 0}) && err == nil && x == 1<<32 && y == 1, terms, x, y, err)
}

func TestQuadraticCfSignedPrefixesAndUnusedSlots(t *testing.T) {
	for _, input := range []struct {
		p, q int64
		d    uint64
	}{{1, -2, 5}, {-5, -3, 7}, {7, -1, 2}, {0, 1, 151}} {
		long := make([]int64, 100)
		for i := range long {
			long[i] = math.MinInt64
		}
		pre, per, err := QuadraticCf(input.p, input.q, input.d, long)
		require(t, err == nil, input, err)
		for size := 0; size <= len(long); size++ {
			short := make([]int64, size)
			for i := range short {
				short[i] = math.MinInt64
			}
			p, q, err := QuadraticCf(input.p, input.q, input.d, short)
			require(t, err == nil && p == pre && q == per && slices.Equal(short, long[:size]), input, size, short, err)
		}
	}
}

func TestPellNegativePellNthProperties(t *testing.T) {
	for n := uint64(2); n <= 300; n++ {
		a := uint64(math.Sqrt(float64(n)))
		if a*a == n {
			continue
		}
		px, py, pe := Pell(n)
		x, y, err := PellNth(n, 1)
		require(t, x == px && y == py && errors.Is(err, ErrNoValue) == errors.Is(pe, ErrNoValue), n, err, pe)
		x, y, err = PellNegative(n)
		if err != nil {
			continue
		}
		quadraticResidual(t, n, x, y, -1)
		xx, yy := new(big.Int).SetUint64(x), new(big.Int).SetUint64(y)
		nx := new(big.Int).Mul(xx, xx)
		ny := new(big.Int).Mul(yy, yy)
		nx.Add(nx, ny.Mul(ny, new(big.Int).SetUint64(n)))
		ny.Mul(xx, yy).Lsh(ny, 1)
		if nx.IsUint64() && ny.IsUint64() {
			require(t, pe == nil && px == nx.Uint64() && py == ny.Uint64(), n, px, py)
		} else {
			require(t, errors.Is(pe, ErrNoValue), n, pe)
		}
	}
}

func TestPellNthPowerRecurrence(t *testing.T) {
	for _, n := range []uint64{2, 3, 5, 7, 13, 61} {
		x1, y1, err := Pell(n)
		require(t, err == nil, err)
		for k := uint32(1); k <= 30; k++ {
			x, y, err := PellNth(n, k)
			if err != nil {
				break
			}
			quadraticResidual(t, n, x, y, 1)
			nx := new(big.Int).Mul(new(big.Int).SetUint64(n), new(big.Int).SetUint64(y1))
			nx.Mul(nx, new(big.Int).SetUint64(y)).Add(nx, new(big.Int).Mul(new(big.Int).SetUint64(x1), new(big.Int).SetUint64(x)))
			ny := new(big.Int).Mul(new(big.Int).SetUint64(x1), new(big.Int).SetUint64(y))
			ny.Add(ny, new(big.Int).Mul(new(big.Int).SetUint64(y1), new(big.Int).SetUint64(x)))
			ax, ay, err := PellNth(n, k+1)
			if nx.IsUint64() && ny.IsUint64() {
				require(t, err == nil && ax == nx.Uint64() && ay == ny.Uint64(), n, k, err)
			} else {
				require(t, errors.Is(err, ErrNoValue), n, k, err)
			}
		}
	}
}

func TestPellGeneralPrimitiveSolutionsAndClassSuccessors(t *testing.T) {
	for n := uint64(2); n <= 80; n++ {
		a := uint64(math.Sqrt(float64(n)))
		if a*a == n {
			continue
		}
		fx, fy, err := Pell(n)
		require(t, err == nil, err)
		for c := int64(-8); c <= 8; c++ {
			if c == 0 || new(big.Int).Mul(big.NewInt(c), big.NewInt(c)).Cmp(new(big.Int).SetUint64(n)) >= 0 {
				continue
			}
			quadraticGeneralCase(t, n, c, fx, fy)
		}
	}
}

func quadraticGeneralCase(t *testing.T, n uint64, c int64, fx, fy uint64) {
	t.Helper()

	out := make([][2]uint64, 32)
	count, err := PellGeneral(n, c, out)
	require(t, err == nil, n, c, err)
	for i, pair := range out[:count] {
		x, y := pair[0], pair[1]
		require(t, x > 0 && y > 0 && y <= fy && quadraticGCD(x, y) == 1 && (i == 0 || out[max(0, i-1)][1] < y), n, c, pair)
		quadraticResidual(t, n, x, y, c)
		nx, ny, err := PellGeneralNext(n, x, y)
		if err == nil {
			require(t, ny > y, n, c, ny)
			quadraticResidual(t, n, nx, ny, c)
		}
	}
	if c == 1 {
		require(t, count > 0 && out[count-1] == [2]uint64{fx, fy}, n, out)
	}
	if c == -1 {
		x, y, err := PellNegative(n)
		require(t, (err != nil && count == 0) || (err == nil && count > 0 && out[0] == [2]uint64{x, y}), n, out, err)
	}
	for size := 0; size <= count+1; size++ {
		short := make([][2]uint64, size)
		for i := range short {
			short[i] = [2]uint64{math.MaxUint64, math.MaxUint64}
		}
		got, err := PellGeneral(n, c, short)
		require(t, err == nil && got == count && slices.Equal(short[:min(count, size)], out[:min(count, size)]), n, c, size, err)
		if size > count {
			require(t, short[count] == [2]uint64{math.MaxUint64, math.MaxUint64}, short)
		}
	}
}

func quadraticGCD(x, y uint64) uint64 {
	for y != 0 {
		x, y = y, x%y
	}
	return x
}

func TestPellGeneralCompleteSmallSolutionSets(t *testing.T) {
	for n := uint64(2); n <= 30; n++ {
		a := uint64(math.Sqrt(float64(n)))
		if a*a == n {
			continue
		}
		_, bound, err := Pell(n)
		require(t, err == nil, err)
		for c := int64(-5); c <= 5; c++ {
			if c == 0 || new(big.Int).Mul(big.NewInt(c), big.NewInt(c)).Cmp(new(big.Int).SetUint64(n)) >= 0 {
				continue
			}
			expected := make([][2]uint64, 0, 16)
			for y := uint64(1); y <= bound; y++ {
				value := new(big.Int).Add(new(big.Int).SetUint64(n*y*y), big.NewInt(c)).Uint64()
				x := uint64(math.Sqrt(float64(value)))
				if x*x == value && quadraticGCD(x, y) == 1 {
					expected = append(expected, [2]uint64{x, y})
				}
			}
			actual := make([][2]uint64, 16)
			count, err := PellGeneral(n, c, actual)
			require(t, err == nil && slices.Equal(actual[:count], expected), n, c, actual[:count], expected, err)
		}
	}
}
