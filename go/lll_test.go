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

func latticeInts(t *testing.T, s string) []int64 {
	t.Helper()
	if s == "-" {
		return nil
	}
	fields := strings.Split(s, ",")
	v := make([]int64, len(fields))
	for i, f := range fields {
		n, err := strconv.ParseInt(f, 10, 64)
		require(t, err == nil, err)
		v[i] = n
	}
	return v
}

func latticeCall(name, label string, args []int64) ([]int64, error) {
	cols, a := int(args[0]), slices.Clone(args[1:])
	switch name {
	case "lll_reduce":
		n, err := LllReduce(a, cols)
		return append([]int64{int64(n)}, a...), err
	case "hermite_normal_form":
		n, err := HermiteNormalForm(a, cols)
		return append([]int64{int64(n)}, a...), err
	case "smith_normal_form":
		rows := 0
		if cols > 0 {
			rows = len(a) / cols
		}
		d := make([]int64, max(0, min(rows, cols)-choose(label == "diag_short", 1, 0)))
		n, err := SmithNormalForm(a, cols, d)
		return append([]int64{int64(n)}, d...), err
	default:
		rows, size := int(args[1]), int(args[2])
		end := min(3+rows*cols, len(args))
		a = args[3:end]
		out := make([]int64, size)
		for i := range out {
			out[i] = 99
		}
		if name == "integer_kernel" {
			n, err := IntegerKernel(a, cols, out)
			return append([]int64{int64(n)}, out...), err
		}
		err := SolveInteger(a, cols, args[end:], out)
		return out, err
	}
}

func TestLllReduceReplayF64AndF32(t *testing.T) {
	latticeReplay[float64](t)
	latticeReplay[float32](t)
}

func latticeReplay[T Float](t *testing.T) {
	t.Helper()
	table, err := cases[T]()
	require(t, err == nil, err)
	counts := map[string]report{}
	for _, row := range table.Rows {
		c := replayCase(row)
		if !slices.Contains([]string{"lll_reduce", "hermite_normal_form", "smith_normal_form", "integer_kernel", "solve_integer"}, c[0]) {
			continue
		}
		values, got := latticeCall(c[0], c[1], c.ints(0))
		r := counts[c[0]]
		r.rows++
		if c[4] != "-" {
			r.errorRows++
			require(t, errorMatches(c[4], got), c, got)
		} else {
			require(t, got == nil && checkValue[T](c, values, &r), c, values, got)
		}
		counts[c[0]] = r
	}
	require(t, counts["lll_reduce"].rows == 212 && counts["lll_reduce"].errorRows == 8, counts)
	t.Logf("%T cases replay: %+v", T(0), counts)
}

func TestIntegerKernelSolveIntegerReplayEveryRow(t *testing.T) { latticeData(t, "kernel", 98) }
func TestHermiteNormalFormSmithNormalFormReplayEveryRow(t *testing.T) {
	latticeData(t, "normal_forms", 91)
}

func latticeData(t *testing.T, name string, want int) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + name + ".tsv")
	require(t, err == nil, err)
	errs, properties := 0, 0
	for _, row := range table.Rows {
		args := latticeInts(t, row[2])
		got, e := latticeCall(row[0], row[1], args)
		if row[3] != "-" {
			expected := strings.Replace(row[3], "invalid:", "InvalidInput:", 1)
			if expected == "no_value" {
				expected = "NoValue"
			}
			require(t, errorMatches(expected, e), row, e)
			errs++
			continue
		}
		require(t, e == nil && slices.Equal(got, latticeInts(t, row[4])), row, got, e)
		if row[0] == "integer_kernel" {
			kernelProperties(t, args, got)
			properties++
		}
	}
	require(t, len(table.Rows) == want, len(table.Rows))
	if name == "kernel" {
		require(t, properties >= 15, properties)
	} else {
		require(t, errs >= 16, errs)
	}
	t.Logf("%s replay: rows=%d errors=%d kernel properties=%d", name, len(table.Rows), errs, properties)
}

// Accumulate exact residuals so integer overflow cannot hide a failed identity.
func latticeProduct(a []int64, cols int, x []int64) []int64 {
	out := make([]int64, len(a)/cols)
	for i := range out {
		sum := new(big.Int)
		for j := range cols {
			sum.Add(sum, new(big.Int).Mul(big.NewInt(a[i*cols+j]), big.NewInt(x[j])))
		}
		if !sum.IsInt64() {
			panic("lattice property residual is outside int64")
		}
		out[i] = sum.Int64()
	}
	return out
}

func reverseLatticeRows(a []int64, cols int) []int64 {
	out := slices.Clone(a)
	for i := 0; i < len(a)/cols; i++ {
		copy(out[i*cols:], a[len(a)-(i+1)*cols:len(a)-i*cols])
	}
	return out
}

func kernelProperties(t *testing.T, args, got []int64) {
	t.Helper()
	cols, rows, d := int(args[0]), int(args[1]), int(got[0])
	a, k := args[3:3+rows*cols], got[1:]
	for i := range d {
		require(t, slices.Equal(latticeProduct(a, cols, k[i*cols:]), make([]int64, rows)), args, k)
	}
	require(t, !slices.ContainsFunc(k[d*cols:], func(v int64) bool { return v != 0 }), k)
	other := make([]int64, len(k))
	n, err := IntegerKernel(reverseLatticeRows(a, cols), cols, other)
	require(t, err == nil && n == d && slices.Equal(k, other), args, k, other, err)
	chosen := make([]int64, cols)
	for j := range chosen {
		chosen[j] = int64(j) - 2
	}
	b := latticeProduct(a, cols, chosen)
	if slices.ContainsFunc(b, func(v int64) bool { return v < -1<<20 || v > 1<<20 }) {
		return
	}
	x := make([]int64, cols+2)
	err = SolveInteger(a, cols, b, x)
	require(t, err == nil && slices.Equal(latticeProduct(a, cols, x), b) && x[cols] == 0 && x[cols+1] == 0, args, x, err)
	for i := range d {
		translated := slices.Clone(x[:cols])
		for j := range translated {
			translated[j] += k[i*cols+j]
		}
		require(t, slices.Equal(latticeProduct(a, cols, translated), b), translated)
	}
}

// Independent Gram-Schmidt uses vectors sized to the input rather than fixed work arrays.
func latticeGS(b []int64, dim int) ([][]float64, []float64) {
	n := len(b) / dim
	vs, norms := make([][]float64, n), make([]float64, n)
	mu := make([][]float64, n)
	for i := range n {
		v := make([]float64, dim)
		mu[i] = make([]float64, i)
		for c := range dim {
			v[c] = float64(b[i*dim+c])
		}
		for j := range i {
			m := 0.0
			for c := range dim {
				m += float64(b[i*dim+c]) * vs[j][c]
			}
			m /= norms[j]
			mu[i][j] = m
			for c := range dim {
				v[c] -= m * vs[j][c]
			}
		}
		for _, x := range v {
			norms[i] += x * x
		}
		vs[i] = v
	}
	return mu, norms
}

// Cofactor expansion in arbitrary precision checks determinants independently.
func latticeDet(a []int64, n int) *big.Int {
	if n == 1 {
		return big.NewInt(a[0])
	}
	sum := new(big.Int)
	for c := range n {
		minor := make([]int64, 0, (n-1)*(n-1))
		for r := 1; r < n; r++ {
			for j := range n {
				if j != c {
					minor = append(minor, a[r*n+j])
				}
			}
		}
		term := new(big.Int).Mul(big.NewInt(a[c]), latticeDet(minor, n-1))
		if c%2 == 0 {
			sum.Add(sum, term)
		} else {
			sum.Sub(sum, term)
		}
	}
	return sum
}

func TestLllReduceRoutePReducedAndDet(t *testing.T) {
	for _, a := range [][]int64{{1, 1, 1, -1, 0, 2, 3, 5, 7}, {201, 37, 1648, 297}} {
		dim := choose(len(a) == 9, 3, 2)
		before := latticeDet(a, dim)
		before.Abs(before)
		_, err := LllReduce(a, dim)
		require(t, err == nil, err)
		mu, norms := latticeGS(a, dim)
		for k := 1; k < len(norms); k++ {
			for _, m := range mu[k] {
				require(t, math.Abs(m) <= 0.5+1e-9, a, m)
			}
			m := mu[k][k-1]
			require(t, norms[k] >= (0.75-m*m)*norms[k-1], a, norms)
		}
		require(t, new(big.Int).Abs(latticeDet(a, dim)).Cmp(before) == 0, a)
	}
}

func TestLllReduceRoutePIdentityAndIdempotent(t *testing.T) {
	id := make([]int64, 16)
	for i := range 4 {
		id[i*5] = 1
	}
	before := slices.Clone(id)
	swaps, err := LllReduce(id, 4)
	require(t, err == nil && swaps == 0 && slices.Equal(id, before), id, err)
	b := []int64{201, 37, 1648, 297}
	_, err = LllReduce(b, 2)
	require(t, err == nil, err)
	before = slices.Clone(b)
	swaps, err = LllReduce(b, 2)
	require(t, err == nil && swaps == 0 && slices.Equal(b, before), b, err)
}

func TestLllReduceRoutePErrors(t *testing.T) {
	for _, c := range []struct {
		b    []int64
		dim  int
		name string
	}{
		{[]int64{1, 2, 2, 4}, 2, ""},
		{[]int64{1, 2}, 0, "dim"},
		{[]int64{1<<20 + 1, 0}, 2, "basis"},
		{nil, 9, "dim"},
		{nil, 1, "basis"},
		{[]int64{1, 2, 3}, 2, "basis"},
		{[]int64{math.MinInt64}, 1, "basis"},
	} {
		_, err := LllReduce(c.b, c.dim)
		if c.name == "" {
			var no *NoValueError
			require(t, errors.As(err, &no), err)
		} else {
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == c.name, c, err)
		}
	}
}

func latticeRandom(s *uint64) int64 {
	*s = *s*6364136223846793005 + 1442695040888963407
	return int64((*s>>33)%13) - 6
}

func TestHermiteNormalFormSmithNormalFormSquareNonsingularPivotsAndDiagonalGiveDet(t *testing.T) {
	s, seen := uint64(7), 0
	for n := 2; n <= 5; n++ {
		for range 12 {
			a := make([]int64, n*n)
			for i := range a {
				a[i] = latticeRandom(&s)
			}
			det := latticeDet(a, n)
			det.Abs(det)
			if det.Sign() == 0 {
				continue
			}
			seen++
			h := slices.Clone(a)
			rank, err := HermiteNormalForm(h, n)
			require(t, err == nil && rank == n, h, err)
			p := big.NewInt(1)
			for i := range n {
				p.Mul(p, big.NewInt(h[i*n+i]))
			}
			require(t, p.Cmp(det) == 0, a, h, det)
			d := make([]int64, n)
			rank, err = SmithNormalForm(a, n, d)
			require(t, err == nil && rank == n, d, err)
			p.SetInt64(1)
			for i, v := range d {
				p.Mul(p, big.NewInt(v))
				if i > 0 {
					require(t, v%d[i-1] == 0, d)
				}
			}
			require(t, p.Cmp(det) == 0, d, det)
		}
	}
	require(t, seen >= 20, seen)
}

func TestHermiteNormalFormIsIdempotentAndRowPermutationInvariant(t *testing.T) {
	s := uint64(99)
	for _, shape := range [][2]int{{3, 3}, {4, 3}, {2, 5}, {5, 4}} {
		for range 10 {
			rows, cols := shape[0], shape[1]
			a := make([]int64, rows*cols)
			for i := range a {
				a[i] = latticeRandom(&s)
			}
			h := slices.Clone(a)
			rank, err := HermiteNormalForm(h, cols)
			require(t, err == nil, err)
			h2 := slices.Clone(h)
			r, err := HermiteNormalForm(h2, cols)
			require(t, err == nil && r == rank && slices.Equal(h, h2), h, h2, err)
			p := reverseLatticeRows(a, cols)
			r, err = HermiteNormalForm(p, cols)
			require(t, err == nil && r == rank && slices.Equal(h, p), a, h, p, err)
		}
	}
}
