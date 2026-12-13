package expmath

import (
	"math/big"
	"math/bits"
)

func quadraticRoot(n uint64) uint64 {
	if n == 0 {
		return 0
	}
	x := uint64(1) << ((bits.Len64(n) + 1) / 2)
	for next := (x + n/x) / 2; next < x; next = (x + n/x) / 2 {
		x = next
	}
	return x
}

// SqrtCf expands dimensionless sqrt(n) = [a0; a1, ...], returning a0 and the full period.
// Writes at most one period excluding a0, preserving unused slots. Squares write nothing.
// Errors: none; all uint64 inputs and empty or short slices are accepted.
func SqrtCf(n uint64, terms []uint64) (intPart uint64, period int) {
	root := quadraticRoot(n)
	if root*root == n {
		return root, 0
	}
	m, d, a, period := uint64(0), uint64(1), root, 0
	for {
		m = d*a - m
		d = (n - m*m) / d
		a = (root + m) / d
		if period < len(terms) {
			terms[period] = a
		}
		period++
		if a == 2*root {
			return root, period
		}
	}
}

func quadraticN(n uint64, general bool) error {
	root := quadraticRoot(n)
	if root*root == n || (general && n < 2) {
		return &InvalidInputError{"n", choose(general, "must be nonsquare and at least two", "must not be a perfect square")}
	}
	return nil
}

// Pell returns the fundamental dimensionless positive solution of x² - n*y² = 1.
// Errors: InvalidInput n for squares; NoValue for a solution outside uint64.
func Pell(n uint64) (x, y uint64, err error) {
	if err := quadraticN(n, false); err != nil {
		return 0, 0, err
	}
	_, period := SqrtCf(n, nil)
	return pellConvergent(n, choose(period%2 == 0, period, 2*period))
}

func quadraticProduct(x, y uint64) *big.Int {
	return new(big.Int).Mul(new(big.Int).SetUint64(x), new(big.Int).SetUint64(y))
}

func pellPair(x, y *big.Int, overflow string) (px, py uint64, err error) {
	switch {
	case x.BitLen() > 128 || y.BitLen() > 128:
		return 0, 0, &NoValueError{overflow}
	case !x.IsUint64():
		return 0, 0, &NoValueError{"x is outside u64"}
	case !y.IsUint64():
		return 0, 0, &NoValueError{"y is outside u64"}
	default:
		return x.Uint64(), y.Uint64(), nil
	}
}

type pellSequence struct{ n, root, m, d, a, p2, q2, x, y uint64 }

func newPellSequence(n uint64) pellSequence {
	root := quadraticRoot(n)
	return pellSequence{n: n, root: root, d: 1, a: root, q2: 1, x: 1}
}

func (s *pellSequence) next() error {
	p := quadraticProduct(s.a, s.x)
	p.Add(p, new(big.Int).SetUint64(s.p2))
	q := quadraticProduct(s.a, s.y)
	q.Add(q, new(big.Int).SetUint64(s.q2))
	x, y, err := pellPair(p, q, "a convergent is outside u128")
	if err != nil {
		return err
	}
	s.p2, s.q2, s.x, s.y = s.x, s.y, x, y
	s.m = s.d*s.a - s.m
	s.d = (s.n - s.m*s.m) / s.d
	s.a = (s.root + s.m) / s.d
	return nil
}

func pellConvergent(n uint64, count int) (px, py uint64, err error) {
	s := newPellSequence(n)
	for range count {
		if err := s.next(); err != nil {
			return 0, 0, err
		}
	}
	return s.x, s.y, nil
}

type quadraticState struct{ p, q int64 }

// Bounds on QuadraticCf keep complete quotients within int64. A negative
// denominator needs the irrational remainder to lower the integer floor.
func (v quadraticState) step(d, root int64) (quotient int64, following quadraticState) {
	numerator := v.p + root + choose(v.q < 0, int64(1), 0)
	a := numerator / v.q
	if numerator%v.q != 0 && (numerator < 0) != (v.q < 0) {
		a--
	}
	p := a*v.q - v.p
	return a, quadraticState{p, (d - p*p) / v.q}
}

func (v quadraticState) next(d, root int64) quadraticState { _, next := v.step(d, root); return next }

// QuadraticCf expands dimensionless (p + sqrt(d))/q, including a0, returning preperiod and period.
// Writes the prefix that fits; unused slots stay unchanged, even for empty slices.
// Errors: InvalidInput d (nonsquare, <= 2^40), q (nonzero, magnitude <= 2^20),
// p (magnitude <= 2^20), then q (must divide d-p*p), checked in that order.
func QuadraticCf(p, q int64, d uint64, terms []int64) (pre, per int, failure error) {
	root := quadraticRoot(d)
	switch {
	case root*root == d || d > 1<<40:
		return 0, 0, &InvalidInputError{"d", "must be nonsquare and at most 2^40"}
	case q == 0 || q < -1<<20 || q > 1<<20:
		return 0, 0, &InvalidInputError{"q", "must be nonzero with magnitude at most 2^20"}
	case p < -1<<20 || p > 1<<20:
		return 0, 0, &InvalidInputError{"p", "must have magnitude at most 2^20"}
	}
	// The checked d bound makes both signed conversions exact.
	di, si := new(big.Int).SetUint64(d).Int64(), new(big.Int).SetUint64(root).Int64()
	if (di-p*p)%q != 0 {
		return 0, 0, &InvalidInputError{"q", "must divide d - p*p"}
	}
	start := quadraticState{p, q}
	next := func(v quadraticState) quadraticState { return v.next(di, si) }
	slow, fast := next(start), next(next(start))
	for slow != fast {
		slow, fast = next(slow), next(next(fast))
	}
	preperiod := 0
	for slow = start; slow != fast; preperiod++ {
		slow, fast = next(slow), next(fast)
	}
	period := 1
	for fast = next(slow); slow != fast; period++ {
		fast = next(fast)
	}
	state := start
	for i := range min(len(terms), preperiod+period) {
		terms[i], state = state.step(di, si)
	}
	return preperiod, period, nil
}

// PellNegative returns the fundamental dimensionless solution of x² - n*y² = -1.
// Errors: InvalidInput n for squares; NoValue for even periods or uint64 overflow.
func PellNegative(n uint64) (x, y uint64, err error) {
	if err := quadraticN(n, false); err != nil {
		return 0, 0, err
	}
	_, period := SqrtCf(n, nil)
	if period%2 == 0 {
		return 0, 0, &NoValueError{"an even period has no negative Pell solution"}
	}
	return pellConvergent(n, period)
}

func pellMultiply(n, x, y, x1, y1 uint64, overflow string) (outX, outY uint64, failure error) {
	nx := quadraticProduct(n, y1)
	nx.Mul(nx, new(big.Int).SetUint64(y)).Add(nx, quadraticProduct(x1, x))
	ny := quadraticProduct(x1, y)
	ny.Add(ny, quadraticProduct(y1, x))
	return pellPair(nx, ny, overflow)
}

// PellNth returns dimensionless (x1 + y1*sqrt(n))^k, the kth positive Pell solution.
// Errors: InvalidInput n for squares, then k for zero; NoValue for uint64 overflow.
func PellNth(n uint64, k uint32) (uint64, uint64, error) {
	if err := quadraticN(n, false); err != nil {
		return 0, 0, err
	}
	if k == 0 {
		return 0, 0, &InvalidInputError{"k", "must be positive"}
	}
	x1, y1, err := Pell(n)
	if err != nil {
		return 0, 0, err
	}
	x, y := uint64(1), uint64(0)
	for range k {
		x, y, err = pellMultiply(n, x, y, x1, y1, "a Pell power is outside u128")
		if err != nil {
			return 0, 0, err
		}
	}
	return x, y, nil
}

// PellGeneral lists dimensionless primitive positive solutions of x² - n*y² = c,
// by increasing y up to the fundamental Pell denominator. Returns the full count,
// writing only the prefix that fits in out; unused pairs stay unchanged.
// Errors: InvalidInput n (nonsquare >= 2), then c (0 < c*c < n);
// NoValue for a fundamental solution or intermediate residual outside its integer range.
func PellGeneral(n uint64, c int64, out [][2]uint64) (int, error) {
	if err := quadraticN(n, true); err != nil {
		return 0, err
	}
	magnitude := big.NewInt(c)
	magnitude.Abs(magnitude)
	square := new(big.Int).Mul(magnitude, magnitude)
	if c == 0 || square.Cmp(new(big.Int).SetUint64(n)) >= 0 {
		return 0, &InvalidInputError{"c", "requires 0 < c*c < n"}
	}
	fx, fy, err := Pell(n)
	if err != nil {
		return 0, err
	}
	s, count := newPellSequence(n), 0
	for {
		if err := s.next(); err != nil {
			return 0, err
		}
		pp, nqq := quadraticProduct(s.x, s.x), quadraticProduct(s.y, s.y)
		nqq.Mul(nqq, new(big.Int).SetUint64(n))
		if nqq.BitLen() > 128 {
			return 0, &NoValueError{"a residual is outside u128"}
		}
		sign := pp.Cmp(nqq)
		delta := new(big.Int).Sub(pp, nqq)
		if delta.Abs(delta).Cmp(magnitude) == 0 && (sign > 0) == (c > 0) {
			if count < len(out) {
				out[count] = [2]uint64{s.x, s.y}
			}
			count++
		}
		if s.x == fx && s.y == fy {
			return count, nil
		}
	}
}

// PellGeneralNext returns dimensionless (x*x1 + n*y*y1, x*y1 + y*x1),
// multiplying by the fundamental Pell unit without checking the input residual or primitivity.
// Errors: InvalidInput n (nonsquare >= 2), then y (positive); NoValue for uint64 overflow.
func PellGeneralNext(n, x, y uint64) (uint64, uint64, error) {
	if err := quadraticN(n, true); err != nil {
		return 0, 0, err
	}
	if y == 0 {
		return 0, 0, &InvalidInputError{"y", "must be positive"}
	}
	x1, y1, err := Pell(n)
	if err != nil {
		return 0, 0, err
	}
	return pellMultiply(n, x, y, x1, y1, "a generalized Pell successor is outside u128")
}
