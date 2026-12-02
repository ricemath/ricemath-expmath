package expmath

// FindPoly writes dimensionless integers c_0,...,c_d with sum(c_i*x^i)
// approximately zero, d = len(coeffs)-1 and the last nonzero coefficient positive.
// Powers use repeated products. The PSLQ result is a candidate, not a proof.
// Errors: InvalidInput x (finite), coeffs (2 to 8 entries), then max_coeff (at least 1).
// Power overflow gives InvalidInput x; PSLQ NoValue errors pass through unchanged.
func FindPoly[T Float](x T, maxCoeff int64, maxIter uint32, coeffs []int64) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	n := len(coeffs)
	if n < 2 || n > 8 {
		return &InvalidInputError{"coeffs", "must have 2 to 8 entries"}
	}
	if maxCoeff < 1 {
		return &InvalidInputError{"max_coeff", "must be at least 1"}
	}
	var v [8]T
	v[0] = 1
	p := T(1)
	for k := 1; k < n; k++ {
		p *= x
		v[k] = p
	}
	if _, err := Pslq(v[:n], maxCoeff, maxIter, coeffs); err != nil {
		return err
	}
	for i := n - 1; i >= 0; i-- {
		if coeffs[i] == 0 {
			continue
		}
		if coeffs[i] < 0 {
			for j := range coeffs {
				coeffs[j] = -coeffs[j]
			}
		}
		break
	}
	return nil
}

// IdentifyLinear writes dimensionless integers with c_0*x + sum(c_i*basis[i-1])
// approximately zero and c_0 > 0, so x = -sum(c_i*basis[i-1])/c_0.
// The PSLQ result is a candidate from the float precision, not a proof.
// Errors: InvalidInput x (finite), basis (1 to 7 finite entries), coeffs (one per term),
// then max_coeff (at least 1). PSLQ errors pass through; a relation without x gives NoValue.
func IdentifyLinear[T Float](x T, basis []T, maxCoeff int64, maxIter uint32, coeffs []int64) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if len(basis) < 1 || len(basis) > 7 {
		return &InvalidInputError{"basis", "must have 1 to 7 entries"}
	}
	for _, v := range basis {
		if err := checkFinite("basis", v); err != nil {
			return err
		}
	}
	if len(coeffs) != len(basis)+1 {
		return &InvalidInputError{"coeffs", "must have one entry per term"}
	}
	if maxCoeff < 1 {
		return &InvalidInputError{"max_coeff", "must be at least 1"}
	}
	var v [8]T
	v[0] = x
	copy(v[1:], basis)
	if _, err := Pslq(v[:len(coeffs)], maxCoeff, maxIter, coeffs); err != nil {
		return err
	}
	if coeffs[0] == 0 {
		return &NoValueError{"the relation does not involve x"}
	}
	return nil
}
