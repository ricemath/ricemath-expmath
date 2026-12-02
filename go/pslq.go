package expmath

import "math"

type relationState[T Float] struct {
	n int
	y [8]T
	h [8][7]T
	b [8][8]int64
}

func newRelationState[T Float](x []T) (relationState[T], error) {
	state := relationState[T]{n: len(x)}
	var s [8]T
	acc := T(0)
	for k := len(x) - 1; k >= 0; k-- {
		acc = T(x[k]*x[k]) + acc
		s[k] = sqrt(acc)
	}
	top := s[0]
	if !isFinite(top) || top <= 0 {
		return state, &NoValueError{"input norm is not finite and positive"}
	}
	for k, v := range x {
		state.y[k], s[k] = v/top, s[k]/top
	}
	for i := 0; i < state.n; i++ {
		for j := 0; j < state.n-1; j++ {
			if i == j {
				state.h[i][j] = s[j+1] / s[j]
			} else if i > j {
				state.h[i][j] = -(T(state.y[i]*state.y[j]) / T(s[j]*s[j+1]))
			}
		}
		state.b[i][i] = 1
	}
	for i := 1; i < state.n; i++ {
		for j := i - 1; j >= 0; j-- {
			if err := state.reduce(i, j); err != nil {
				return state, err
			}
		}
	}
	return state, nil
}

func (s *relationState[T]) reduce(i, j int) error {
	q, ok := roundToI64(s.h[i][j] / s.h[j][j])
	if !ok {
		return &NoValueError{"reduction quotient is outside i64"}
	}
	if q == 0 {
		return nil
	}
	qf := fromI64[T](q)
	s.y[j] = T(qf*s.y[i]) + s.y[j]
	for k := 0; k <= j; k++ {
		s.h[i][k] -= T(qf * s.h[j][k])
	}
	for r := 0; r < s.n; r++ {
		v, err := mulAddI64(q, s.b[r][i], s.b[r][j])
		if err != nil {
			return err
		}
		s.b[r][j] = v
	}
	return nil
}

func (s *relationState[T]) diagonalMax(weighted bool) (int, T) {
	gamma := T(1.1547005383792515)
	g := choose(weighted, gamma, T(1))
	r, largest := 0, T(-1)
	for j := 0; j < s.n-1; j++ {
		v := g * abs(s.h[j][j])
		if v > largest {
			r, largest = j, v
		}
		if weighted {
			g *= gamma
		}
	}
	return r, largest
}

func (s *relationState[T]) step() error {
	r, _ := s.diagonalMax(true)
	s.y[r], s.y[r+1] = s.y[r+1], s.y[r]
	s.h[r], s.h[r+1] = s.h[r+1], s.h[r]
	for i := 0; i < s.n; i++ {
		s.b[i][r], s.b[i][r+1] = s.b[i][r+1], s.b[i][r]
	}
	if r < s.n-2 {
		s.rotate(r)
	}
	for i := r + 1; i < s.n; i++ {
		for j := min(i, r+2) - 1; j >= 0; j-- {
			if err := s.reduce(i, j); err != nil {
				return err
			}
		}
	}
	return nil
}

func (s *relationState[T]) rotate(r int) {
	a, b := s.h[r][r], s.h[r][r+1]
	t0 := sqrt(T(a*a) + T(b*b))
	t1, t2 := a/t0, b/t0
	for i := r; i < s.n; i++ {
		t3, t4 := s.h[i][r], s.h[i][r+1]
		s.h[i][r] = T(t1*t3) + T(t2*t4)
		s.h[i][r+1] = T(t1*t4) - T(t2*t3)
	}
}

func (s *relationState[T]) relation(maxCoeff int64, rel []int64) (bool, error) {
	m, smallest := 0, fromF64[T](choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	for j := 0; j < s.n; j++ {
		if v := abs(s.y[j]); v < smallest {
			m, smallest = j, v
		}
	}
	tol := choose(is32[T](), T(0x1p-17), T(0x1p-39))
	if smallest > tol {
		return false, nil
	}
	sign := int64(0)
	for i := 0; i < s.n; i++ {
		v := s.b[i][m]
		if v == math.MinInt64 || v > maxCoeff || v < -maxCoeff {
			return false, &NoValueError{"relation exceeds max_coeff"}
		}
		if sign == 0 && v != 0 {
			sign = choose(v < 0, int64(-1), int64(1))
		}
	}
	for i := range rel {
		rel[i] = s.b[i][m] * sign
	}
	return true, nil
}

// Pslq writes dimensionless integers m_i with sum(m_i*x_i) approximately zero,
// first nonzero m_i positive and |m_i| <= maxCoeff; it returns the iteration count.
// The relative tolerance is 2^-39 for float64 and 2^-17 for float32: a candidate, not a proof.
// A zero input gives its unit vector with zero iterations, even with maxIter zero.
// Errors: InvalidInput x (2 to 8 finite values), rel (matching length), then max_coeff
// (at least 1); NoValue for norm or integer overflow, coefficient/norm bound, or iteration limit.
func Pslq[T Float](x []T, maxCoeff int64, maxIter uint32, rel []int64) (uint32, error) {
	if len(x) < 2 || len(x) > 8 {
		return 0, &InvalidInputError{"x", "must have 2 to 8 entries"}
	}
	for _, v := range x {
		if err := checkFinite("x", v); err != nil {
			return 0, err
		}
	}
	if len(rel) != len(x) {
		return 0, &InvalidInputError{"rel", "must have one entry per input"}
	}
	if maxCoeff < 1 {
		return 0, &InvalidInputError{"max_coeff", "must be at least 1"}
	}
	for i, v := range x {
		if v == 0 {
			clear(rel)
			rel[i] = 1
			return 0, nil
		}
	}
	state, err := newRelationState(x)
	if err != nil {
		return 0, err
	}
	bound := fromI64[T](maxCoeff) * sqrt(T(len(x)))
	for it := uint32(0); it < maxIter; it++ {
		if err := state.step(); err != nil {
			return 0, err
		}
		found, err := state.relation(maxCoeff, rel)
		if err != nil {
			return 0, err
		}
		if found {
			return it + 1, nil
		}
		_, hmax := state.diagonalMax(false)
		if hmax <= 0 || isNaN(hmax) || T(1)/hmax > bound {
			return 0, &NoValueError{"no relation within the norm bound"}
		}
	}
	return 0, &NoValueError{"iteration limit reached"}
}
