package expmath

import (
	"math"
	"slices"
)

type latticeMatrix struct {
	a    []int64
	cols int
	err  error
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
		m.err = &NoValueError{"overflow"}
		return
	}
	count, stride, step := m.cols, m.cols, 1
	if column {
		count, stride, step = len(m.a)/m.cols, 1, m.cols
	}
	for i := 0; i < count && m.err == nil; i++ {
		x, y := d*stride+i*step, s*stride+i*step
		if swap {
			m.a[x], m.a[y] = m.a[y], m.a[x]
		} else {
			v, err := mulAddI64(-q, m.a[y], m.a[x])
			m.err = err
			if m.err == nil {
				m.a[x] = v
			}
		}
	}
}

func (m *latticeMatrix) magnitude(v int64) int64 {
	m.err = choose[error](v == math.MinInt64, &NoValueError{"overflow"}, m.err)
	return choose(v < 0, -v, v)
}

func (m *latticeMatrix) negateRow(row int) {
	for c := 0; c < m.cols && m.err == nil; c++ {
		i := row*m.cols + c
		m.magnitude(m.a[i])
		if m.err != nil {
			return
		}
		m.a[i] = -m.a[i]
	}
}

func (m *latticeMatrix) quotient(a, b int64) int64 {
	m.err = choose[error](a == math.MinInt64 && b == -1, &NoValueError{"overflow"}, m.err)
	return a / b
}

func (m *latticeMatrix) minEntry(from, col, end int) (row, column int) {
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
func HermiteNormalForm(a []int64, cols int) (int, error) { return latticeNormal(a, cols, nil, false) }

func (m *latticeMatrix) clearCross(row, col int, smith bool) bool {
	pv, clean := m.a[row*m.cols+col], true
	for _, column := range []bool{false, true} {
		if column && !smith {
			break
		}
		t := choose(column, col, row)
		count := choose(column, m.cols, len(m.a)/m.cols)
		for i := t + 1; i < count && m.err == nil; i++ {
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
			if m.err != nil || v%pv != 0 {
				return choose(m.err == nil, r, -1)
			}
		}
	}
	return -1
}

// SmithNormalForm writes dimensionless factors d_i >= 0 with d_i | d_(i+1), returning rank.
// Errors: InvalidInput cols, a, then short diag; NoValue overflow. The matrix is work space.
func SmithNormalForm(a []int64, cols int, diag []int64) (int, error) {
	return latticeNormal(a, cols, diag, true)
}

func latticeNormal(a []int64, cols int, diag []int64, smith bool) (int, error) {
	rows, err := latticeShape(a, cols, false, false)
	if err != nil {
		return 0, err
	}
	if smith && len(diag) < min(rows, cols) {
		return 0, &InvalidInputError{"diag", "length must be at least min(rows, cols)"}
	}
	m, rank := latticeMatrix{a: a, cols: cols}, 0
	for col := 0; col < cols && rank < rows; col++ {
		for m.err == nil {
			r, c := m.minEntry(rank, col, choose(smith, cols, col+1))
			if r < 0 || m.err != nil {
				break
			}
			m.axis(rank, r, 0, false, true)
			if smith {
				m.axis(col, c, 0, true, true)
			}
			if !m.clearCross(rank, col, smith) || m.err != nil {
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
		for t := 0; t < min(rows, cols) && m.err == nil; t++ {
			v := m.magnitude(a[t*cols+t])
			if m.err == nil {
				diag[t] = v
			}
		}
	}
	return rank, m.err
}

func (m *latticeMatrix) finish(row, col int) {
	pv := m.a[row*m.cols+col]
	if pv < 0 {
		m.negateRow(row)
	}
	pv = m.magnitude(pv)
	for r := 0; r < row && m.err == nil; r++ {
		v := m.a[r*m.cols+col]
		q := m.quotient(v, pv) - choose(v%pv < 0, int64(1), 0)
		m.axis(r, row, q, false, false)
	}
}

func latticeSystem(a []int64, cols int, b, out []int64, solve bool) (matrix []int64, matrixRank int, failure error) {
	rows, err := latticeShape(a, cols, true, false)
	if err != nil {
		return nil, 0, err
	}
	if solve && (len(b) != rows || !latticeBound(b)) {
		return nil, 0, &InvalidInputError{"b", "wrong length or entry above 2^20"}
	}
	if len(out) < choose(solve, cols, cols*cols) {
		return nil, 0, &InvalidInputError{choose(solve, "x", "kernel"), choose(solve, "length must be at least cols", "length must be at least cols squared")}
	}
	var work [64]int64
	m := work[:]
	width := rows + cols
	for i := range cols {
		for r := range rows {
			m[i*width+r] = a[r*cols+i]
		}
		m[i*width+rows+i] = 1
	}
	_, err = HermiteNormalForm(m[:cols*width], width)
	rank := 0
	for i := range cols {
		rank += choose(slices.ContainsFunc(m[i*width:i*width+rows], func(v int64) bool { return v != 0 }), 1, 0)
	}
	return m, rank, err
}

// IntegerKernel writes a dimensionless canonical row basis K with A K^T = 0,
// Returns nullity; zeros the rest. Errors: InvalidInput cols, a (rows+cols <= 8), kernel shorter than cols²; NoValue overflow.
func IntegerKernel(a []int64, cols int, kernel []int64) (int, error) {
	m, rank, err := latticeSystem(a, cols, nil, kernel, false)
	if err != nil {
		return 0, err
	}
	clear(kernel)
	rows, width := len(a)/cols, len(a)/cols+cols
	for i := rank; i < cols; i++ {
		copy(kernel[(i-rank)*cols:], m[i*width+rows:(i+1)*width])
	}
	return cols - rank, nil
}

func latticeCoordinates(m []int64, width, rank int, b []int64) ([8]int64, error) {
	var z [8]int64
	for i := range rank {
		j := 0
		for m[i*width+j] == 0 {
			j++
		}
		pivot, residual := m[i*width+j], b[j]
		for l := range i {
			product, err := mulAddI64(z[l], m[l*width+j], 0)
			if err != nil {
				return z, err
			}
			next := residual - product
			if (residual^product)&(residual^next) < 0 {
				return z, &NoValueError{"overflow"}
			}
			residual = next
		}
		if (residual == math.MinInt64 && pivot == -1) || residual%pivot != 0 {
			return z, &NoValueError{"no integer solution"}
		}
		z[i] = residual / pivot
	}
	return z, nil
}

// SolveInteger writes one dimensionless canonical solution of A x = b, with free
// coordinates zero; zeros x[cols:]. Errors: InvalidInput cols, a, b, x in order; NoValue overflow or no integer solution.
func SolveInteger(a []int64, cols int, b, x []int64) error {
	m, rank, err := latticeSystem(a, cols, b, x, true)
	if err != nil {
		return err
	}
	rows := len(b)
	width := rows + cols
	z, err := latticeCoordinates(m, width, rank, b)
	if err != nil {
		return err
	}
	for j := range width {
		value := int64(0)
		for i := range rank {
			value, err = mulAddI64(z[i], m[i*width+j], value)
			if err != nil {
				return err
			}
		}
		if j < rows {
			if value != b[j] {
				return &NoValueError{"no integer solution"}
			}
		} else {
			x[j-rows] = value
		}
	}
	clear(x[cols:])
	return nil
}

type latticeGSWork struct {
	mu, v [8][8]float64
	bb    [8]float64
	err   error
}

func latticeGram(b []int64, dim int) latticeGSWork {
	var g latticeGSWork
	for i := range len(b) / dim {
		var v [8]float64
		own := 0.0
		for t := range dim {
			v[t] = float64(b[i*dim+t])
			own += float64(v[t] * v[t])
		}
		for j := range i {
			dot := 0.0
			for t := range dim {
				dot += float64(float64(b[i*dim+t]) * g.v[j][t])
			}
			m := dot / g.bb[j]
			g.mu[i][j] = m
			for t := range 8 {
				v[t] -= float64(m * g.v[j][t])
			}
		}
		bn := 0.0
		for _, x := range v {
			bn += float64(x * x)
		}
		if math.IsNaN(bn) || bn <= 0x1p-40*own {
			g.err = &NoValueError{"dependent vectors"}
			return g
		}
		g.v[i], g.bb[i] = v, bn
	}
	return g
}

func (g *latticeGSWork) reduce(b []int64, dim, k, j int) {
	q, ok := roundToI64(g.mu[k][j])
	if !ok || q == 0 {
		g.err = choose[error](ok, nil, &NoValueError{"overflow"})
		return
	}
	m := latticeMatrix{a: b, cols: dim}
	m.axis(k, j, q, false, false)
	if g.err = m.err; g.err == nil {
		*g = latticeGram(b, dim)
	}
}

// LllReduce reduces dimensionless row vectors with delta = 3/4; returns swaps.
// Uses q = round(mu) away from zero at ties and swaps when B_k < (3/4-mu²) B_(k-1).
// Errors: InvalidInput dim outside 1..8, then basis shape/bounds; NoValue dependence or overflow.
func LllReduce(basis []int64, dim int) (uint32, error) {
	if _, err := latticeShape(basis, dim, false, true); err != nil {
		return 0, err
	}
	g := latticeGram(basis, dim)
	swaps := uint32(0)
	for k := 1; k < len(basis)/dim && g.err == nil; {
		g.reduce(basis, dim, k, k-1)
		if g.err != nil {
			break
		}
		mu := g.mu[k][k-1]
		if g.bb[k] < float64(0.75-float64(mu*mu))*g.bb[k-1] {
			m := latticeMatrix{a: basis, cols: dim}
			m.axis(k, k-1, 0, false, true)
			if swaps == math.MaxUint32 {
				return 0, &NoValueError{"overflow"}
			}
			swaps++
			g = latticeGram(basis, dim)
			k = max(k-1, 1)
		} else {
			for j := k - 2; j >= 0 && g.err == nil; j-- {
				g.reduce(basis, dim, k, j)
			}
			k++
		}
	}
	return swaps, g.err
}
