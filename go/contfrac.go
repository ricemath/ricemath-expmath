package expmath

import (
	"math"
	"math/big"
	"math/bits"
)

// binaryFraction returns v = p/2^s, reduced, within the Rust i128 range.
func binaryFraction(v float64) (*big.Int, uint, bool) {
	b := math.Float64bits(v)
	biased := int((b >> 52) & 0x7ff)
	m := b & ((1 << 52) - 1)
	e := -1074
	if biased != 0 {
		m |= 1 << 52
		e = biased - 1075
	}
	if m == 0 {
		return new(big.Int), 0, true
	}
	tz := bits.TrailingZeros64(m)
	m >>= uint(tz)
	e += tz
	p := new(big.Int).SetUint64(m)
	if v < 0 {
		p.Neg(p)
	}
	if e < 0 {
		s := uint(-e)
		return p, s, s <= 126
	}
	if e > 126 {
		return nil, 0, false
	}
	p.Lsh(p, uint(e))
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	return p, 0, p.Cmp(limit) < 0 && p.Cmp(new(big.Int).Neg(limit)) >= 0
}

// CfTerms writes the dimensionless expansion x = [a0; a1, ...], exactly.
// Returns the written count and whether it is complete. Checks, in order:
// nonfinite x (InvalidInput x), empty terms (InvalidInput terms), x outside
// zero or 2^-62 <= |x| < 2^62 (NoValue), and terms outside int64 (NoValue).
func CfTerms[T Float](x T, terms []int64) (int, bool, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, false, err
	}
	if len(terms) == 0 {
		return 0, false, &InvalidInputError{"terms", "must hold at least one term"}
	}
	a := math.Abs(float64(x))
	if a > 0 && (a < 0x1p-62 || a >= 0x1p62) {
		return 0, false, &NoValueError{"x is outside the range 2^-62 <= |x| < 2^62"}
	}
	p, s, ok := binaryFraction(float64(x))
	if !ok {
		return 0, false, &NoValueError{"x has no exact i128 fraction"}
	}
	q := new(big.Int).Lsh(big.NewInt(1), s)
	for i := range terms {
		term, r := new(big.Int), new(big.Int)
		term.DivMod(p, q, r)
		if !term.IsInt64() {
			return 0, false, &NoValueError{"a term is outside i64"}
		}
		terms[i] = term.Int64()
		p, q = q, r
		if q.Sign() == 0 {
			return i + 1, true, nil
		}
	}
	return len(terms), false, nil
}

func checkTerms(terms []int64) error {
	if len(terms) == 0 {
		return &InvalidInputError{"terms", "must hold at least one term"}
	}
	for _, a := range terms[1:] {
		if a < 1 {
			return &InvalidInputError{"terms", "each term after the first must be at least 1"}
		}
	}
	return nil
}

func mulAddI64(a, b, c int64) (int64, error) {
	p := new(big.Int).Mul(big.NewInt(a), big.NewInt(b))
	if p.IsInt64() {
		p.Add(p, big.NewInt(c))
		if p.IsInt64() {
			return p.Int64(), nil
		}
	}
	return 0, &NoValueError{"an integer result is outside i64"}
}

// Convergents writes dimensionless p_k/q_k with p_k = a_k*p_(k-1)+p_(k-2)
// and the same recurrence for q. Checks invalid terms first, then mismatched
// p and q lengths (InvalidInput with that name); int64 overflow gives NoValue.
// Earlier convergents remain written when an overflow occurs.
func Convergents(terms, p, q []int64) error {
	if err := checkTerms(terms); err != nil {
		return err
	}
	if len(p) != len(terms) {
		return &InvalidInputError{"p", "must have one entry for each term"}
	}
	if len(q) != len(terms) {
		return &InvalidInputError{"q", "must have one entry for each term"}
	}
	p2, q2, p1, q1 := int64(0), int64(1), int64(1), int64(0)
	for i, a := range terms {
		pn, err := mulAddI64(a, p1, p2)
		if err != nil {
			return err
		}
		qn, err := mulAddI64(a, q1, q2)
		if err != nil {
			return err
		}
		p[i], q[i] = pn, qn
		p2, q2, p1, q1 = p1, q1, pn, qn
	}
	return nil
}

// CfValue returns the dimensionless value [a0; a1, ...] by backward evaluation
// v = a_k + 1/v in T. Empty terms or later terms below one give InvalidInput
// terms; a nonfinite result gives NoValue. Each integer is converted once to T.
func CfValue[T Float](terms []int64) (T, error) {
	if err := checkTerms(terms); err != nil {
		return 0, err
	}
	v := fromI64[T](terms[len(terms)-1])
	for i := len(terms) - 2; i >= 0; i-- {
		v = fromI64[T](terms[i]) + T(1)/v
	}
	if !isFinite(v) {
		return 0, &NoValueError{"the value is not finite"}
	}
	return v, nil
}
