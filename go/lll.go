package expmath

import (
	"math"
	"slices"
)

type latticeMatrix struct {
	a    []int64
	cols int
}

// latticeFailure stays inside the public boundary; unrelated panics propagate.
type latticeFailure struct{ err error }

func latticeCheck(ok bool, err error) {
	if !ok {
		panic(latticeFailure{err})
	}
}
func latticeChecked(v int64, err error) int64 { latticeCheck(err == nil, err); return v }
func latticeRun(f func() int) (n int, err error) {
	defer func() {
		if v := recover(); v != nil {
			failure, ok := v.(latticeFailure)
			if !ok {
				panic(v)
			}
			err = failure.err
		}
	}()
	return f(), nil
}

func latticeBound(a []int64) bool {
	return !slices.ContainsFunc(a, func(v int64) bool { return v < -1<<20 || v > 1<<20 })
}

func latticeShape(a []int64, cols int, system, lll bool) (int, error) {
	if cols < 1 || (!system && cols > 8) {
		return 0, &InvalidInputError{choose(lll, "dim", "cols"), choose(system, "must be positive", "must be in 1..=8")}
	}
	rows, limit := len(a)/cols, choose(system, 8-cols, 8)
	if len(a)%cols != 0 || rows < 1 || rows > limit {
		return 0, &InvalidInputError{choose(lll, "basis", "a"), choose(system, "requires rows >= 1 and rows + cols <= 8", choose(lll, "length must be dim times 1..=8", "length must be cols times 1..=8"))}
	}
	return rows, choose[error](latticeBound(a), nil, &InvalidInputError{choose(lll, "basis", "a"), "entry above 2^20"})
}

// axis selects contiguous rows or strided columns.
func (m *latticeMatrix) axis(d, s int, q int64, column, swap bool) {
	if !swap && q == math.MinInt64 {
		panic(latticeFailure{&NoValueError{"overflow"}})
	}
	count, stride, step := m.cols, m.cols, 1
	if column {
		count, stride, step = len(m.a)/m.cols, 1, m.cols
	}
	for i := 0; i < count; i++ {
		x, y := d*stride+i*step, s*stride+i*step
		if swap {
			m.a[x], m.a[y] = m.a[y], m.a[x]
		} else {
			m.a[x] = latticeChecked(mulAddI64(-q, m.a[y], m.a[x]))
		}
	}
}

func (m *latticeMatrix) magnitude(v int64) int64 {
	latticeCheck(v != math.MinInt64, &NoValueError{"overflow"})
	return choose(v < 0, -v, v)
}

func (m *latticeMatrix) negateRow(row int) {
	for c := 0; c < m.cols; c++ {
		i := row*m.cols + c
		m.magnitude(m.a[i])
		m.a[i] = -m.a[i]
	}
}

func (m *latticeMatrix) quotient(a, b int64) int64 {
	latticeCheck(a != math.MinInt64 || b != -1, &NoValueError{"overflow"})
	return a / b
}

func (m *latticeMatrix) minEntry(from, col, end int) (int, int) {
	best, br, bc := int64(0), -1, -1
	for r := from; r < len(m.a)/m.cols; r++ {
		for c := col; c < end; c++ {
			v := m.magnitude(m.a[r*m.cols+c])
			if v != 0 && (br < 0 || v < best) {
				best, br, bc = v, r, c
			}
		}
	}
	return br, bc
}

// HermiteNormalForm writes dimensionless H = U A, returning rank with positive pivots.
// Errors: InvalidInput cols, then a shape/bounds; NoValue overflow.
func HermiteNormalForm(a []int64, cols int) (int, error) {
	return latticeRun(func() int { return latticeNormal(a, cols, nil, false) })
}

func (m *latticeMatrix) clearCross(row, col int, smith bool) bool {
	pv, clean := m.a[row*m.cols+col], true
	for _, column := range []bool{false, true} {
		if column && !smith {
			break
		}
		t := choose(column, col, row)
		count := choose(column, m.cols, len(m.a)/m.cols)
		for i := t + 1; i < count; i++ {
			at := choose(column, row*m.cols+i, i*m.cols+col)
			m.axis(i, t, m.quotient(m.a[at], pv), column, false)
			clean = clean && m.a[at] == 0
		}
	}
	return clean
}

func (m *latticeMatrix) badRow(t int) int {
	pv := m.a[t*m.cols+t]
	for r := t + 1; r < len(m.a)/m.cols; r++ {
		for c := t + 1; c < m.cols; c++ {
			v := m.a[r*m.cols+c]
			_ = m.quotient(v, pv)
			if v%pv != 0 {
				return r
			}
		}
	}
	return -1
}

// SmithNormalForm writes dimensionless factors d_i >= 0 with d_i | d_(i+1), returning rank.
// Errors: InvalidInput cols, a, then short diag; NoValue overflow. The matrix is work space.
func SmithNormalForm(a []int64, cols int, diag []int64) (int, error) {
	return latticeRun(func() int { return latticeNormal(a, cols, diag, true) })
}

func latticeNormal(a []int64, cols int, diag []int64, smith bool) int {
	rows, err := latticeShape(a, cols, false, false)
	latticeCheck(err == nil, err)
	latticeCheck(!smith || len(diag) >= min(rows, cols), &InvalidInputError{"diag", "length must be at least min(rows, cols)"})
	m, rank := latticeMatrix{a: a, cols: cols}, 0
	for col := 0; col < cols && rank < rows; col++ {
		for {
			r, c := m.minEntry(rank, col, choose(smith, cols, col+1))
			if r < 0 {
				break
			}
			m.axis(rank, r, 0, false, true)
			if smith {
				m.axis(col, c, 0, true, true)
			}
			if !m.clearCross(rank, col, smith) {
				continue
			}
			if smith {
				r = m.badRow(rank)
				if r >= 0 {
					m.axis(rank, r, -1, false, false)
					continue
				}
			} else {
				m.finish(rank, col)
			}
			rank++
			break
		}
	}
	if smith {
		for t := 0; t < min(rows, cols); t++ {
			diag[t] = m.magnitude(a[t*cols+t])
		}
	}
	return rank
}

func (m *latticeMatrix) finish(row, col int) {
	pv := m.a[row*m.cols+col]
	if pv < 0 {
		m.negateRow(row)
	}
	pv = m.magnitude(pv)
	for r := 0; r < row; r++ {
		v := m.a[r*m.cols+col]
		q := m.quotient(v, pv) - choose(v%pv < 0, int64(1), 0)
		m.axis(r, row, q, false, false)
	}
}

func latticeSystem(a []int64, cols int, b, out []int64, solve bool) (latticeMatrix, int) {
	rows, err := latticeShape(a, cols, true, false)
	latticeCheck(err == nil, err)
	latticeCheck(!solve || (len(b) == rows && latticeBound(b)), &InvalidInputError{"b", "wrong length or entry above 2^20"})
	latticeCheck(len(out) >= choose(solve, cols, cols*cols), &InvalidInputError{choose(solve, "x", "kernel"), "short output"})
	m, rank := latticeMatrix{a: make([]int64, cols*(rows+cols)), cols: rows + cols}, 0
	for i := range cols {
		for r := range rows {
			m.a[i*m.cols+r] = a[r*cols+i]
		}
		m.a[i*m.cols+rows+i] = 1
	}
	latticeNormal(m.a, m.cols, nil, false)
	for i := range cols {
		rank += choose(slices.ContainsFunc(m.a[i*m.cols:i*m.cols+rows], func(v int64) bool { return v != 0 }), 1, 0)
	}
	return m, rank
}

// IntegerKernel writes dimensionless rows K satisfying A K^T = 0, returning nullity.
// Errors: InvalidInput cols, a (rows+cols <= 8), short kernel; NoValue overflow.
func IntegerKernel(a []int64, cols int, kernel []int64) (int, error) {
	return latticeRun(func() int {
		m, rank := latticeSystem(a, cols, nil, kernel, false)
		clear(kernel)
		for i := rank; i < cols; i++ {
			copy(kernel[(i-rank)*cols:], m.a[i*m.cols+len(a)/cols:(i+1)*m.cols])
		}
		return cols - rank
	})
}

// SolveInteger writes dimensionless x satisfying A x = b, with free coordinates zero.
// Errors: InvalidInput cols, a, b, x in order; NoValue overflow or no integer solution.
func SolveInteger(a []int64, cols int, b []int64, x []int64) error {
	_, err := latticeRun(func() int {
		m, rank := latticeSystem(a, cols, b, x, true)
		var z [8]int64
		for i := range rank {
			j := 0
			for m.a[i*m.cols+j] == 0 {
				j++
			}
			pivot, residual := m.a[i*m.cols+j], b[j]
			for l := range i {
				product := latticeChecked(mulAddI64(z[l], m.a[l*m.cols+j], 0))
				next := residual - product
				latticeCheck((residual^product)&(residual^next) >= 0, &NoValueError{"overflow"})
				residual = next
			}
			latticeCheck(!(residual == math.MinInt64 && pivot == -1) && residual%pivot == 0, &NoValueError{"no integer solution"})
			z[i] = residual / pivot
		}
		for j := range m.cols {
			value := int64(0)
			for i := range rank {
				value = latticeChecked(mulAddI64(z[i], m.a[i*m.cols+j], value))
			}
			if j < len(b) {
				latticeCheck(value == b[j], &NoValueError{"no integer solution"})
			} else {
				x[j-len(b)] = value
			}
		}
		clear(x[cols:])
		return 0
	})
	return err
}

type latticeGSWork struct {
	mu, v [8][8]float64
	bb    [8]float64
}

func latticeDot[A, B Float | int64](a []A, b []B) float64 {
	sum := 0.0
	for i, x := range a {
		sum += float64(float64(x) * float64(b[i]))
	}
	return sum
}

func latticeGram(b []int64, dim int) latticeGSWork {
	var g latticeGSWork
	for i := range len(b) / dim {
		bi, v := b[i*dim:(i+1)*dim], &g.v[i]
		for t, x := range bi {
			v[t] = float64(x)
		}
		for j := range i {
			m := latticeDot(bi, g.v[j][:dim]) / g.bb[j]
			g.mu[i][j] = m
			for t := range 8 {
				v[t] -= float64(m * g.v[j][t])
			}
		}
		g.bb[i] = latticeDot(v[:], v[:])
		if math.IsNaN(g.bb[i]) || g.bb[i] <= 0x1p-40*latticeDot(bi, bi) {
			panic(latticeFailure{&NoValueError{"dependent vectors"}})
		}
	}
	return g
}

func (g *latticeGSWork) reduce(b []int64, dim, k, j int) {
	q, ok := roundToI64(g.mu[k][j])
	latticeCheck(ok, &NoValueError{"overflow"})
	if q == 0 {
		return
	}
	m := latticeMatrix{a: b, cols: dim}
	m.axis(k, j, q, false, false)
	*g = latticeGram(b, dim)
}

// LllReduce reduces dimensionless row vectors with delta = 3/4; returns swaps.
// Uses q = round(mu) away from zero at ties and swaps when B_k < (3/4-mu²) B_(k-1).
// Errors: InvalidInput dim outside 1..8, then basis shape/bounds; NoValue dependence or overflow.
func LllReduce(basis []int64, dim int) (uint32, error) {
	n, err := latticeRun(func() int {
		_, err := latticeShape(basis, dim, false, true)
		latticeCheck(err == nil, err)
		g, swaps := latticeGram(basis, dim), 0
		for k := 1; k < len(basis)/dim; {
			g.reduce(basis, dim, k, k-1)
			mu := g.mu[k][k-1]
			if g.bb[k] < float64(0.75-float64(mu*mu))*g.bb[k-1] {
				m := latticeMatrix{a: basis, cols: dim}
				m.axis(k, k-1, 0, false, true)
				latticeCheck(swaps < math.MaxUint32, &NoValueError{"overflow"})
				swaps++
				g, k = latticeGram(basis, dim), max(k-1, 1)
			} else {
				for j := k - 2; j >= 0; j-- {
					g.reduce(basis, dim, k, j)
				}
				k++
			}
		}
		return swaps
	})
	return uint32(n), err
}
