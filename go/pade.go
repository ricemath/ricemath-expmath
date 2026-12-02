package expmath

import "slices"

// Pade builds P_L/Q_M with Q_M(0)=1 and Q_M*c-P_L=O(x^(L+M+1)).
// Coefficients use increasing powers; inputs and outputs have no units.
// L=len(num)-1, M=len(den)-1; work needs M*(M+1) entries.
// InvalidInputError checks num, den, the used c prefix, then work, before writes.
// Extra c and work entries are ignored. NoValueError reports a singular system
// or nonfinite output coefficients; output may be partial on that error.
func Pade[T Float](c []T, num []T, den []T, work []T) error {
	if len(num) == 0 {
		return &InvalidInputError{"num", "must not be empty"}
	}
	if len(den) == 0 {
		return &InvalidInputError{"den", "must not be empty"}
	}
	l, m := len(num)-1, len(den)-1
	maxInt := int(^uint(0) >> 1)
	if len(num) > maxInt-m {
		return &InvalidInputError{"c", "required length overflows"}
	}
	count := len(num) + m
	if len(c) < count {
		return &InvalidInputError{"c", "too few coefficients"}
	}
	c = c[:count]
	if slices.ContainsFunc(c, func(v T) bool { return !isFinite(v) }) {
		return &InvalidInputError{"c", "must be finite"}
	}
	width := len(den)
	if m > maxInt/width {
		return &InvalidInputError{"work", "required length overflows"}
	}
	size := m * width
	if len(work) < size {
		return &InvalidInputError{"work", "too short"}
	}
	matrix := work[:size]
	padeMatrix(c, matrix, l, m, width)
	if err := padeEliminate(matrix, m, width); err != nil {
		return err
	}
	return padeCoefficients(c, num, den, matrix, m, width)
}

func padeCoefficients[T Float](c, num, den, matrix []T, m, width int) error {
	for i := m - 1; i >= 0; i-- {
		s := matrix[i*width+m]
		for j := i + 2; j < len(den); j++ {
			s -= T(matrix[i*width+j-1] * den[j])
		}
		den[i+1] = s / matrix[i*width+i]
	}
	den[0] = 1
	for i := range num {
		s := c[i]
		for j := 1; j <= min(i, m); j++ {
			s += T(c[i-j] * den[j])
		}
		num[i] = s
	}
	if slices.ContainsFunc(num, func(v T) bool { return !isFinite(v) }) || slices.ContainsFunc(den, func(v T) bool { return !isFinite(v) }) {
		return &NoValueError{"nonfinite output coefficient"}
	}
	return nil
}

func padeMatrix[T Float](c, matrix []T, l, m, width int) {
	for i := range m {
		for j := range width {
			value := T(0)
			if j == m {
				value = -c[l+i+1]
			} else if j <= l+i {
				value = c[l+i-j]
			}
			matrix[i*width+j] = value
		}
	}
}

func padeEliminate[T Float](matrix []T, m, width int) error {
	for col := range m {
		pivot, largest := col, T(0)
		for r := col; r < m; r++ {
			value := abs(matrix[r*width+col])
			if value > largest {
				largest, pivot = value, r
			}
		}
		if largest <= 0 {
			return &NoValueError{"singular system"}
		}
		if pivot != col {
			for j := range width {
				matrix[col*width+j], matrix[pivot*width+j] = matrix[pivot*width+j], matrix[col*width+j]
			}
		}
		for r := col + 1; r < m; r++ {
			f := matrix[r*width+col] / matrix[col*width+col]
			for j := col; j < width; j++ {
				matrix[r*width+j] -= T(f * matrix[col*width+j])
			}
		}
	}
	return nil
}

// PadeEval evaluates P(x)/Q(x) by Horner with increasing-power coefficients.
// Inputs and result have no units. InvalidInputError checks nonempty finite num,
// nonempty finite den, then finite x. NoValueError reports a zero or undefined
// denominator or a nonfinite quotient.
func PadeEval[T Float](num []T, den []T, x T) (T, error) {
	for _, input := range []struct {
		name         string
		coefficients []T
	}{{"num", num}, {"den", den}} {
		if len(input.coefficients) == 0 {
			return 0, &InvalidInputError{input.name, "must not be empty"}
		}
		if slices.ContainsFunc(input.coefficients, func(v T) bool { return !isFinite(v) }) {
			return 0, &InvalidInputError{input.name, "must be finite"}
		}
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	p, q := padeHorner(num, x), padeHorner(den, x)
	if abs(q) <= 0 || isNaN(q) {
		return 0, &NoValueError{"zero or undefined denominator"}
	}
	value := p / q
	if !isFinite(value) {
		return 0, &NoValueError{"nonfinite quotient"}
	}
	return value, nil
}

func padeHorner[T Float](c []T, x T) T {
	s := c[len(c)-1]
	for i := len(c) - 2; i >= 0; i-- {
		s = T(s*x) + c[i]
	}
	return s
}

// SeriesReciprocal computes g=1/f: g_0=1/f_0 and
// g_i=-sum(f_k*g_(i-k))/f_0, summing in increasing k from 1 through i.
// Coefficients use increasing powers and have no units; extra f entries are ignored.
// InvalidInputError checks out length 1..32, then sufficient finite used f,
// then nonzero f_0. NoValueError reports nonfinite output; output may be partial.
func SeriesReciprocal[T Float](f []T, out []T) error {
	return seriesCoefficients(f, out, seriesReciprocal)
}

// SeriesExp computes g=exp(f): g_0=exp(f_0) and
// g_i=sum((k*f_k)*g_(i-k))/i, summing in increasing k from 1 through i.
// Coefficients use increasing powers and have no units; extra f entries are ignored.
// InvalidInputError checks out length 1..32, then sufficient finite used f.
// NoValueError reports nonfinite output; output may be partial.
func SeriesExp[T Float](f []T, out []T) error {
	return seriesCoefficients(f, out, seriesExponential)
}

// SeriesLog computes g=log(f): g_0=log(f_0) and
// g_i=(f_i-sum(k*g_k*f_(i-k))/i)/f_0, summing k=1..i-1 in order.
// Coefficients use increasing powers and have no units; extra f entries are ignored.
// InvalidInputError checks out length 1..32, then sufficient finite used f,
// then positive f_0. NoValueError reports nonfinite output; output may be partial.
func SeriesLog[T Float](f []T, out []T) error {
	return seriesCoefficients(f, out, seriesLogarithm)
}

type seriesMethod uint8

const (
	seriesReciprocal seriesMethod = iota
	seriesExponential
	seriesLogarithm
)

func seriesCoefficients[T Float](f, out []T, method seriesMethod) error {
	if len(out) < 1 || len(out) > 32 {
		return &InvalidInputError{"out", "length must be in 1..=32"}
	}
	if len(f) < len(out) {
		return &InvalidInputError{"f", "too few coefficients"}
	}
	f = f[:len(out)]
	if slices.ContainsFunc(f, func(v T) bool { return !isFinite(v) }) {
		return &InvalidInputError{"f", "must be finite"}
	}
	f0 := f[0]
	if (method == seriesReciprocal && abs(f0) <= 0) || (method == seriesLogarithm && f0 <= 0) {
		return &InvalidInputError{"f", "constant outside the series domain"}
	}
	for i := range out {
		value := seriesCoefficient(f, out, i, method)
		if !isFinite(value) {
			return &NoValueError{"nonfinite series coefficient"}
		}
		out[i] = value
	}
	return nil
}

func seriesCoefficient[T Float](f, out []T, i int, method seriesMethod) T {
	if i == 0 {
		switch method {
		case seriesExponential:
			return exp(f[0])
		case seriesLogarithm:
			return ln(f[0])
		default:
			return 1 / f[0]
		}
	}
	sum := T(0)
	end := i
	if method == seriesLogarithm {
		end--
	}
	for k := 1; k <= end; k++ {
		var term T
		switch method {
		case seriesExponential:
			term = T(T(T(k)*f[k]) * out[i-k])
		case seriesLogarithm:
			term = T(T(T(k)*out[k]) * f[i-k])
		default:
			term = T(f[k] * out[i-k])
		}
		sum += term
	}
	switch method {
	case seriesExponential:
		return sum / T(i)
	case seriesLogarithm:
		return (f[i] - T(sum/T(i))) / f[0]
	default:
		return -sum / f[0]
	}
}
