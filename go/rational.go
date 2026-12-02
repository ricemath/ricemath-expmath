package expmath

import "math/big"

// FareyNeighbors returns a/b and c/d adjacent to dimensionless reduced p/q
// with denominators at most n: p*b-q*a = q*c-p*d = 1.
// Errors: InvalidInput for q=0, then unreduced p or |p|>2^31, then n outside [q,2^31].
func FareyNeighbors(p int64, q, n uint32) (a int64, b uint32, c int64, d uint32, err error) {
	if q == 0 {
		return 0, 0, 0, 0, &InvalidInputError{"q", "must be positive"}
	}
	if p < -1<<31 || p > 1<<31 || new(big.Int).GCD(nil, nil, big.NewInt(p), big.NewInt(int64(q))).Cmp(big.NewInt(1)) != 0 {
		return 0, 0, 0, 0, &InvalidInputError{"p", "must be reduced and have magnitude at most 2^31"}
	}
	if n < q || n > 1<<31 {
		return 0, 0, 0, 0, &InvalidInputError{"n", "must be in q..=2^31"}
	}
	a, b, err = fareyLeft(p, int64(q), int64(n))
	if err != nil {
		return 0, 0, 0, 0, err
	}
	c, d, err = fareyLeft(-p, int64(q), int64(n))
	return a, b, -c, d, err
}

func fareyLeft(p, q, n int64) (int64, uint32, error) {
	oldR, r, oldS, s := p, q, int64(1), int64(0)
	for r != 0 {
		k := oldR / r
		if oldR%r < 0 {
			k--
		}
		oldR, r = r, oldR-k*r
		oldS, s = s, oldS-k*s
	}
	b := oldS % q
	if b <= 0 {
		b += q
	}
	a := (p*b - 1) / q
	t := (n - b) / q
	return rationalOutput(big.NewInt(a+t*p), big.NewInt(b+t*q))
}

// SimplestBetween returns dimensionless reduced p/q strictly inside (p1/q1,p2/q2),
// minimizing q; when integers occur it chooses the integer nearest zero.
// Errors: InvalidInput for zero q1, zero q2, |p1|>2^31, then |p2|>2^31 or unordered endpoints;
// NoValue if the result numerator or denominator exceeds int64 or uint32.
func SimplestBetween(p1 int64, q1 uint32, p2 int64, q2 uint32) (int64, uint32, error) {
	switch {
	case q1 == 0:
		return 0, 0, &InvalidInputError{"q1", "must be positive"}
	case q2 == 0:
		return 0, 0, &InvalidInputError{"q2", "must be positive"}
	case p1 < -1<<31 || p1 > 1<<31:
		return 0, 0, &InvalidInputError{"p1", "magnitude must be at most 2^31"}
	case p2 < -1<<31 || p2 > 1<<31 || p1*int64(q2) >= p2*int64(q1):
		return 0, 0, &InvalidInputError{"p2", "must define a larger endpoint and magnitude at most 2^31"}
	}
	if p2 <= 0 {
		p, q, err := simplestOpen(big.NewInt(-p2), big.NewInt(int64(q2)), big.NewInt(-p1), big.NewInt(int64(q1)))
		return -p, q, err
	}
	return simplestOpen(big.NewInt(p1), big.NewInt(int64(q1)), big.NewInt(p2), big.NewInt(int64(q2)))
}

func ratAdd(a, b *big.Int) *big.Int { return new(big.Int).Add(a, b) }
func ratSub(a, b *big.Int) *big.Int { return new(big.Int).Sub(a, b) }
func ratMul(a, b *big.Int) *big.Int { return new(big.Int).Mul(a, b) }
func ratDiv(a, b *big.Int) *big.Int { return new(big.Int).Div(a, b) }
func ratMod(a, b *big.Int) *big.Int { return new(big.Int).Mod(a, b) }
func ratNeg(a *big.Int) *big.Int    { return new(big.Int).Neg(a) }

func rationalOutput(p, q *big.Int) (int64, uint32, error) {
	if !p.IsInt64() {
		return 0, 0, &NoValueError{"numerator is outside i64"}
	}
	den := q.Uint64()
	if !q.IsUint64() || den > 1<<32-1 {
		return 0, 0, &NoValueError{"denominator is outside u32"}
	}
	return p.Int64(), uint32(den), nil
}

// simplestOpen descends by reciprocal until a strict interior integer occurs.
func simplestOpen(lo, ld, hi, hd *big.Int) (int64, uint32, error) {
	one := big.NewInt(1)
	p0, q0, p1, q1 := big.NewInt(0), big.NewInt(1), big.NewInt(1), big.NewInt(0)
	for {
		f := ratDiv(lo, ld)
		first := ratAdd(f, one)
		if hd.Sign() == 0 {
			return rationalOutput(ratAdd(ratMul(first, p1), p0), ratAdd(ratMul(first, q1), q0))
		}
		last := ratDiv(hi, hd)
		if ratMod(hi, hd).Sign() == 0 {
			last = ratSub(last, one)
		}
		if first.Cmp(last) <= 0 {
			if first.Sign() <= 0 && last.Sign() >= 0 {
				first = big.NewInt(0)
			}
			return rationalOutput(ratAdd(ratMul(first, p1), p0), ratAdd(ratMul(first, q1), q0))
		}
		p0, q0, p1, q1 = p1, q1, ratAdd(ratMul(f, p1), p0), ratAdd(ratMul(f, q1), q0)
		lo, ld, hi, hd = hd, ratSub(hi, ratMul(f, hd)), ld, ratSub(lo, ratMul(f, ld))
	}
}

func rationalExact[T Float](x T) (*big.Int, uint, error) {
	a := float64(abs(x))
	if a > 0 && (a < 0x1p-30 || a >= 0x1p30) {
		return nil, 0, &NoValueError{"x is outside the range 2^-30 <= |x| < 2^30"}
	}
	m, s, ok := binaryFraction(float64(x))
	if !ok {
		return nil, 0, &NoValueError{"x has no exact i128 fraction"}
	}
	return m, s, nil
}

// BestRational returns dimensionless reduced p/q nearest to exact binary x,
// 1<=q<=maxDen; ties choose smaller q, then smaller p.
// Errors: InvalidInput for nonfinite x, then max_den outside [1,2^31];
// NoValue for nonzero |x| outside [2^-30,2^30) or an unrepresentable result.
func BestRational[T Float](x T, maxDen uint32) (int64, uint32, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, 0, err
	}
	if maxDen == 0 || maxDen > 1<<31 {
		return 0, 0, &InvalidInputError{"max_den", "must be in 1..=2^31"}
	}
	m, s, err := rationalExact(x)
	if err != nil {
		return 0, 0, err
	}
	d := new(big.Int).Lsh(big.NewInt(1), s)
	bound := big.NewInt(int64(maxDen))
	if d.Cmp(bound) <= 0 {
		return rationalOutput(m, d)
	}
	n, r := m, d
	p0, q0, p1, q1 := big.NewInt(0), big.NewInt(1), big.NewInt(1), big.NewInt(0)
	for {
		a := ratDiv(n, r)
		p2, q2 := ratAdd(ratMul(a, p1), p0), ratAdd(ratMul(a, q1), q0)
		if q2.Cmp(bound) > 0 {
			break
		}
		p0, q0, p1, q1 = p1, q1, p2, q2
		n, r = r, ratMod(n, r)
	}
	t := ratDiv(ratSub(bound, q0), q1)
	p, q := ratAdd(p0, ratMul(t, p1)), ratAdd(q0, ratMul(t, q1))
	left := ratSub(ratMul(m, q), ratMul(p, d))
	left.Abs(left).Mul(left, q1)
	right := ratSub(ratMul(m, q1), ratMul(p1, d))
	right.Abs(right).Mul(right, q)
	cmp := left.Cmp(right)
	if cmp < 0 || (cmp == 0 && (q.Cmp(q1) < 0 || (q.Cmp(q1) == 0 && p.Cmp(p1) < 0))) {
		return rationalOutput(p, q)
	}
	return rationalOutput(p1, q1)
}

// RationalWithin returns dimensionless reduced p/q with smallest q in the exact
// closed interval [x-tol,x+tol]; integer ties choose nearest x, then smaller p.
// Errors: InvalidInput for nonfinite x, then nonfinite tol or tol outside [2^-30,2^30];
// NoValue for nonzero |x| outside [2^-30,2^30) or an unrepresentable result.
func RationalWithin[T Float](x, tol T) (int64, uint32, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, 0, err
	}
	if err := checkFinite("tol", tol); err != nil {
		return 0, 0, err
	}
	if tol < 0x1p-30 || tol > 0x1p30 {
		return 0, 0, &InvalidInputError{"tol", "must be in [2^-30, 2^30]"}
	}
	m, s, err := rationalExact(x)
	if err != nil {
		return 0, 0, err
	}
	t, ts, ok := binaryFraction(float64(tol))
	if !ok {
		return 0, 0, &NoValueError{"tol has no exact i128 fraction"}
	}
	common := max(s, ts)
	d := new(big.Int).Lsh(big.NewInt(1), common)
	center := new(big.Int).Lsh(m, common-s)
	radius := new(big.Int).Lsh(t, common-ts)
	lo, hi := ratSub(center, radius), ratAdd(center, radius)
	ceilLo, floorHi := ratNeg(ratDiv(ratNeg(lo), d)), ratDiv(hi, d)
	if ceilLo.Cmp(floorHi) <= 0 {
		nearest := ratDiv(center, d)
		if new(big.Int).Lsh(ratMod(center, d), 1).Cmp(d) > 0 {
			nearest = ratAdd(nearest, big.NewInt(1))
		}
		if nearest.Cmp(ceilLo) < 0 {
			nearest = ceilLo
		}
		if nearest.Cmp(floorHi) > 0 {
			nearest = floorHi
		}
		return rationalOutput(nearest, big.NewInt(1))
	}
	return simplestClosed(lo, d, hi, d)
}

func simplestClosed(lo, ld, hi, hd *big.Int) (int64, uint32, error) {
	p0, q0, p1, q1 := big.NewInt(0), big.NewInt(1), big.NewInt(1), big.NewInt(0)
	for {
		f := ratDiv(lo, ld)
		remainder := ratMod(lo, ld)
		terminal := remainder.Sign() == 0
		if !terminal && f.Cmp(ratDiv(hi, hd)) < 0 {
			f = ratAdd(f, big.NewInt(1))
			terminal = true
		}
		if terminal {
			return rationalOutput(ratAdd(ratMul(f, p1), p0), ratAdd(ratMul(f, q1), q0))
		}
		p0, q0, p1, q1 = p1, q1, ratAdd(ratMul(f, p1), p0), ratAdd(ratMul(f, q1), q0)
		lo, ld, hi, hd = hd, ratSub(hi, ratMul(f, hd)), ld, remainder
	}
}
