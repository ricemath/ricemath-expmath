package expmath

import "math"

type latticeMatrix struct {
	a    []int64
	cols int
	err  error
}

func latticeBound(a []int64) bool {
	for _, v := range a {
		if v < -1<<20 || v > 1<<20 {
			return false
		}
	}
	return true
}

func latticeShape(a []int64, cols int, system bool) (int, error) {
	if system {
		if cols <= 0 {
			return 0, &InvalidInputError{"cols", "must be positive"}
		}
		rows := len(a) / cols
		if len(a)%cols != 0 || rows == 0 || cols > 8 || rows > 8-cols {
			return 0, &InvalidInputError{"a", "requires rows >= 1 and rows + cols <= 8"}
		}
	} else {
		if cols < 1 || cols > 8 {
			return 0, &InvalidInputError{"cols", "must be in 1..=8"}
		}
		if len(a)%cols != 0 || len(a)/cols < 1 || len(a)/cols > 8 {
			return 0, &InvalidInputError{"a", "length must be cols times 1..=8"}
		}
	}
	if !latticeBound(a) {
		return 0, &InvalidInputError{"a", "entry above 2^20"}
	}
	return len(a) / cols, nil
}

func (m *latticeMatrix) sub(d, s int, q int64) {
	if m.err != nil {
		return
	}
	if q == math.MinInt64 {
		m.err = &NoValueError{"overflow"}
		return
	}
	v, err := mulAddI64(-q, m.a[s], m.a[d])
	if err != nil {
		m.err = err
		return
	}
	m.a[d] = v
}

func (m *latticeMatrix) rowSub(d, s int, q int64) {
	for c := range m.cols {
		m.sub(d*m.cols+c, s*m.cols+c, q)
	}
}

func (m *latticeMatrix) colSub(d, s int, q int64) {
	for r := range len(m.a) / m.cols {
		m.sub(r*m.cols+d, r*m.cols+s, q)
	}
}

func (m *latticeMatrix) swapRows(i, j int) {
	if m.err != nil {
		return
	}
	for c := range m.cols {
		x, y := i*m.cols+c, j*m.cols+c
		m.a[x], m.a[y] = m.a[y], m.a[x]
	}
}

func (m *latticeMatrix) swapCols(i, j int) {
	if m.err != nil {
		return
	}
	for r := range len(m.a) / m.cols {
		x, y := r*m.cols+i, r*m.cols+j
		m.a[x], m.a[y] = m.a[y], m.a[x]
	}
}

func (m *latticeMatrix) magnitude(v int64) int64 {
	if v == math.MinInt64 {
		m.err = &NoValueError{"overflow"}
		return 0
	}
	if v < 0 {
		return -v
	}
	return v
}

func (m *latticeMatrix) quotient(a, b int64) int64 {
	if b == 0 || (a == math.MinInt64 && b == -1) {
		m.err = &NoValueError{"overflow"}
		return 0
	}
	return a / b
}

func (m *latticeMatrix) minEntry(from, col int, block bool) (int, int) {
	best, br, bc := int64(0), -1, -1
	for r := from; r < len(m.a)/m.cols; r++ {
		end := col + 1
		if block {
			end = m.cols
		}
		for c := col; c < end; c++ {
			v := m.magnitude(m.a[r*m.cols+c])
			if v != 0 && (br < 0 || v < best) {
				best, br, bc = v, r, c
			}
		}
	}
	return br, bc
}

// HermiteNormalForm writes dimensionless H = U A in row echelon form, returning rank.
// Pivots are positive; entries above each pivot lie in [0,pivot). Errors, in order:
// InvalidInput cols outside 1..8, a shape/bounds; NoValue on checked int64 overflow.
func HermiteNormalForm(a []int64, cols int) (int, error) {
	rows, err := latticeShape(a, cols, false)
	if err != nil {
		return 0, err
	}
	m, row := latticeMatrix{a: a, cols: cols}, 0
	for col := 0; col < cols && row < rows; col++ {
		for m.err == nil {
			p, _ := m.minEntry(row, col, false)
			if p < 0 || m.err != nil {
				break
			}
			m.swapRows(row, p)
			pv, clean := a[row*cols+col], true
			for r := row + 1; r < rows; r++ {
				m.rowSub(r, row, m.quotient(a[r*cols+col], pv))
				clean = clean && a[r*cols+col] == 0
			}
			if !clean || m.err != nil {
				continue
			}
			if pv < 0 {
				for c := range cols {
					i := row*cols + c
					v := m.magnitude(a[i])
					if m.err != nil {
						break
					}
					if a[i] > 0 {
						v = -v
					}
					a[i] = v
				}
			}
			pv = m.magnitude(pv)
			for r := 0; r < row && m.err == nil; r++ {
				v := a[r*cols+col]
				q := m.quotient(v, pv)
				if v%pv < 0 {
					q--
				}
				m.rowSub(r, row, q)
			}
			row++
			break
		}
	}
	return row, m.err
}

func (m *latticeMatrix) clearCross(t int) bool {
	pv, clean := m.a[t*m.cols+t], true
	for r := t + 1; r < len(m.a)/m.cols; r++ {
		m.rowSub(r, t, m.quotient(m.a[r*m.cols+t], pv))
		clean = clean && m.a[r*m.cols+t] == 0
	}
	for c := t + 1; c < m.cols; c++ {
		m.colSub(c, t, m.quotient(m.a[t*m.cols+c], pv))
		clean = clean && m.a[t*m.cols+c] == 0
	}
	return clean
}

func (m *latticeMatrix) badRow(t int) int {
	pv := m.a[t*m.cols+t]
	for r := t + 1; r < len(m.a)/m.cols; r++ {
		for c := t + 1; c < m.cols; c++ {
			v := m.a[r*m.cols+c]
			_ = m.quotient(v, pv)
			if m.err != nil {
				return -1
			}
			if v%pv != 0 {
				return r
			}
		}
	}
	return -1
}

// SmithNormalForm writes dimensionless invariant factors d_i > 0, d_i | d_(i+1),
// followed by zeros, returning rank. a is work space. Errors: InvalidInput cols,
// a, then diag shorter than min(rows,cols); NoValue on checked int64 overflow.
func SmithNormalForm(a []int64, cols int, diag []int64) (int, error) {
	rows, err := latticeShape(a, cols, false)
	if err != nil {
		return 0, err
	}
	size := min(rows, cols)
	if len(diag) < size {
		return 0, &InvalidInputError{"diag", "length must be at least min(rows, cols)"}
	}
	m, rank := latticeMatrix{a: a, cols: cols}, 0
	for t := range size {
		for m.err == nil {
			r, c := m.minEntry(t, t, true)
			if r < 0 || m.err != nil {
				break
			}
			m.swapRows(t, r)
			m.swapCols(t, c)
			if !m.clearCross(t) || m.err != nil {
				continue
			}
			r = m.badRow(t)
			if m.err != nil {
				break
			}
			if r < 0 {
				rank++
				break
			}
			m.rowSub(t, r, -1)
		}
	}
	if m.err != nil {
		return 0, m.err
	}
	for t := range size {
		v := m.magnitude(a[t*cols+t])
		if m.err != nil {
			return 0, m.err
		}
		diag[t] = v
	}
	return rank, nil
}

func latticeSystem(a []int64, cols, rows int) ([64]int64, int, error) {
	var m [64]int64
	width := rows + cols
	for i := range cols {
		for r := range rows {
			m[i*width+r] = a[r*cols+i]
		}
		m[i*width+rows+i] = 1
	}
	_, err := HermiteNormalForm(m[:cols*width], width)
	rank := 0
	for i := range cols {
		for j := range rows {
			if m[i*width+j] != 0 {
				rank++
				break
			}
		}
	}
	return m, rank, err
}

// IntegerKernel writes a dimensionless canonical row basis K with A K^T = 0,
// returning nullity; the rest of kernel is zero. Errors: InvalidInput cols <= 0,
// a shape/bounds (rows+cols <= 8), then kernel shorter than cols²; NoValue overflow.
func IntegerKernel(a []int64, cols int, kernel []int64) (int, error) {
	rows, err := latticeShape(a, cols, true)
	if err != nil {
		return 0, err
	}
	if len(kernel) < cols*cols {
		return 0, &InvalidInputError{"kernel", "length must be at least cols squared"}
	}
	m, rank, err := latticeSystem(a, cols, rows)
	if err != nil {
		return 0, err
	}
	clear(kernel)
	for i := rank; i < cols; i++ {
		copy(kernel[(i-rank)*cols:], m[i*(rows+cols)+rows:(i+1)*(rows+cols)])
	}
	return cols - rank, nil
}

func latticeSub(a, b int64) (int64, error) {
	v := a - b
	if (b > 0 && v > a) || (b < 0 && v < a) {
		return 0, &NoValueError{"overflow"}
	}
	return v, nil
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
			residual, err = latticeSub(residual, product)
			if err != nil {
				return z, err
			}
		}
		if (residual == math.MinInt64 && pivot == -1) || residual%pivot != 0 {
			return z, &NoValueError{"no integer solution"}
		}
		z[i] = residual / pivot
	}
	return z, nil
}

// SolveInteger writes one dimensionless canonical solution of A x = b, with free
// coordinates zero, and zeros x[cols:]. Errors: InvalidInput cols, a (rows+cols <= 8),
// b length/bounds, then x length; NoValue on overflow or no integer solution.
func SolveInteger(a []int64, cols int, b []int64, x []int64) error {
	rows, err := latticeShape(a, cols, true)
	if err != nil {
		return err
	}
	if len(b) != rows || !latticeBound(b) {
		return &InvalidInputError{"b", "wrong length or entry above 2^20"}
	}
	if len(x) < cols {
		return &InvalidInputError{"x", "length must be at least cols"}
	}
	m, rank, err := latticeSystem(a, cols, rows)
	if err != nil {
		return err
	}
	width := rows + cols
	z, err := latticeCoordinates(m[:], width, rank, b)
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
}

func latticeGram(b []int64, dim int) (latticeGSWork, error) {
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
			return g, &NoValueError{"dependent vectors"}
		}
		g.v[i], g.bb[i] = v, bn
	}
	return g, nil
}

func latticeReduceRow(b []int64, dim, k, j int, mu float64) error {
	q, ok := roundToI64(mu)
	if !ok {
		return &NoValueError{"overflow"}
	}
	if q == 0 {
		return nil
	}
	m := latticeMatrix{a: b, cols: dim}
	m.rowSub(k, j, q)
	return m.err
}

// LllReduce reduces dimensionless row vectors in place with delta = 3/4, returning
// swaps. Size reduction uses q = round(mu), halfway away from zero; swaps satisfy
// B_k < (3/4-mu²) B_(k-1). Errors: InvalidInput dim outside 1..8, basis shape or
// entries above 2^20; NoValue for dependent vectors or checked int64 overflow.
func LllReduce(basis []int64, dim int) (uint32, error) {
	if dim < 1 || dim > 8 {
		return 0, &InvalidInputError{"dim", "must be in 1..=8"}
	}
	if len(basis)%dim != 0 || len(basis)/dim < 1 || len(basis)/dim > 8 {
		return 0, &InvalidInputError{"basis", "length must be dim times 1..=8"}
	}
	if !latticeBound(basis) {
		return 0, &InvalidInputError{"basis", "entry above 2^20"}
	}
	g, err := latticeGram(basis, dim)
	if err != nil {
		return 0, err
	}
	swaps := uint32(0)
	for k := 1; k < len(basis)/dim; {
		err = latticeReduceRow(basis, dim, k, k-1, g.mu[k][k-1])
		if err != nil {
			return 0, err
		}
		g, err = latticeGram(basis, dim)
		if err != nil {
			return 0, err
		}
		mu := g.mu[k][k-1]
		if g.bb[k] < float64(0.75-float64(mu*mu))*g.bb[k-1] {
			m := latticeMatrix{a: basis, cols: dim}
			m.swapRows(k, k-1)
			if swaps == math.MaxUint32 {
				return 0, &NoValueError{"overflow"}
			}
			swaps++
			g, err = latticeGram(basis, dim)
			if err != nil {
				return 0, err
			}
			k = max(k-1, 1)
		} else {
			for j := k - 2; j >= 0; j-- {
				err = latticeReduceRow(basis, dim, k, j, g.mu[k][j])
				if err != nil {
					return 0, err
				}
				g, err = latticeGram(basis, dim)
				if err != nil {
					return 0, err
				}
			}
			k++
		}
	}
	return swaps, nil
}
