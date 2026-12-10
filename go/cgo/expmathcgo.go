//go:build cgo

package expmathcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_expmath_capi.a -ldl -lpthread -lm
#include "ricemath_expmath.h"
*/
import "C"

import (
	"fmt"
	"unsafe"

	expmath "github.com/ricemath/ricemath-expmath-rust/go"
)

// ptr gives a non-nil pointer for a slice, also an empty one: the C library
// rejects a null pointer even at length 0.
func ptr[T any](s []T) *T {
	if len(s) == 0 {
		return new(T)
	}
	return &s[0]
}

// cptr converts a Go element pointer to the C pointer type of the same layout.
// This is the only unsafe use: the C boundary, same size and layout.
func cptr[D, T any](p *T) *D {
	return (*D)(unsafe.Pointer(p))
}

// convert maps a C result code and detail record to an error of package expmath.
func convert(code C.int32_t, d *C.rm_expmath_error_detail) error {
	switch int32(code) & 0xff {
	case C.RM_EXPMATH_OK:
		return nil
	case C.RM_EXPMATH_INVALID_INPUT:
		return &expmath.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: C.GoString(&d.reason[0])}
	case C.RM_EXPMATH_NO_VALUE:
		return &expmath.NoValueError{Reason: C.GoString(&d.reason[0])}
	default:
		return fmt.Errorf("expmathcgo: %s: %s", C.GoString(C.rm_expmath_error_kind_name(code)), C.GoString(&d.reason[0]))
	}
}

// call runs one C call with a fresh detail record and converts its result.
func call(f func(d *C.rm_expmath_error_detail) C.int32_t) error {
	var d C.rm_expmath_error_detail
	return convert(f(&d), &d)
}

// CfTerms writes the continued fraction terms of x; see expmath.CfTerms.
//
// # Errors
//
// It returns the errors of expmath.CfTerms.
func CfTerms(x float64, terms []int64) (count int, complete bool, failure error) {
	var n C.size_t
	var done C.int32_t
	err := call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_cf_terms(C.double(x), cptr[C.int64_t](ptr(terms)), C.size_t(len(terms)), &n, &done, d)
	})
	return int(n), done != 0, err
}

// Convergents writes integer convergents; see expmath.Convergents.
//
// # Errors
//
// It returns the errors of expmath.Convergents.
func Convergents(terms, p, q []int64) error {
	return call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_convergents(cptr[C.int64_t](ptr(terms)), C.size_t(len(terms)),
			cptr[C.int64_t](ptr(p)), C.size_t(len(p)), cptr[C.int64_t](ptr(q)), C.size_t(len(q)), d)
	})
}

// CfValue evaluates continued fraction terms; see expmath.CfValue.
//
// # Errors
//
// It returns the errors of expmath.CfValue.
func CfValue(terms []int64) (float64, error) {
	var out C.double
	err := call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_cf_value(cptr[C.int64_t](ptr(terms)), C.size_t(len(terms)), &out, d)
	})
	return float64(out), err
}

// pair runs a C function with a fraction result.
func pair(f func(p *C.int64_t, q *C.uint32_t, d *C.rm_expmath_error_detail) C.int32_t) (num int64, den uint32, failure error) {
	var p C.int64_t
	var q C.uint32_t
	err := call(func(d *C.rm_expmath_error_detail) C.int32_t { return f(&p, &q, d) })
	return int64(p), uint32(q), err
}

// BestRational returns the nearest fraction; see expmath.BestRational.
//
// # Errors
//
// It returns the errors of expmath.BestRational.
func BestRational(x float64, maxDen uint32) (num int64, den uint32, failure error) {
	return pair(func(p *C.int64_t, q *C.uint32_t, d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_best_rational(C.double(x), C.uint32_t(maxDen), p, q, d)
	})
}

// RationalWithin returns the simplest fraction within tol; see expmath.RationalWithin.
//
// # Errors
//
// It returns the errors of expmath.RationalWithin.
func RationalWithin(x, tol float64) (num int64, den uint32, failure error) {
	return pair(func(p *C.int64_t, q *C.uint32_t, d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_rational_within(C.double(x), C.double(tol), p, q, d)
	})
}

// SqrtCf returns the integer part and period of sqrt(n); see expmath.SqrtCf.
func SqrtCf(n uint64, terms []uint64) (root uint64, length int) {
	var a C.uint64_t
	var periodC C.size_t
	err := call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_sqrt_cf(C.uint64_t(n), cptr[C.uint64_t](ptr(terms)), C.size_t(len(terms)), &a, &periodC, d)
	})
	if err != nil {
		panic(err) // The core is infallible; all boundary pointers are non-null.
	}
	return uint64(a), int(periodC)
}

// Pell returns the fundamental positive Pell solution; see expmath.Pell.
func Pell(n uint64) (xs, ys uint64, failure error) {
	var x, y C.uint64_t
	err := call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_pell(C.uint64_t(n), &x, &y, d)
	})
	return uint64(x), uint64(y), err
}

// Pade writes numerator and denominator coefficients; see expmath.Pade.
func Pade(c, num, den, work []float64) error {
	return call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_pade(cptr[C.double](ptr(c)), C.size_t(len(c)),
			cptr[C.double](ptr(num)), C.size_t(len(num)), cptr[C.double](ptr(den)), C.size_t(len(den)),
			cptr[C.double](ptr(work)), C.size_t(len(work)), d)
	})
}

// PadeEval evaluates a rational function; see expmath.PadeEval.
func PadeEval(num, den []float64, x float64) (float64, error) {
	var out C.double
	err := call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_pade_eval(cptr[C.double](ptr(num)), C.size_t(len(num)),
			cptr[C.double](ptr(den)), C.size_t(len(den)), C.double(x), &out, d)
	})
	return float64(out), err
}

// Pslq finds an integer relation; see expmath.Pslq.
func Pslq(x []float64, maxCoeff int64, maxIter uint32, rel []int64) (uint32, error) {
	var out C.uint32_t
	err := call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_pslq(cptr[C.double](ptr(x)), C.size_t(len(x)), C.int64_t(maxCoeff), C.uint32_t(maxIter),
			cptr[C.int64_t](ptr(rel)), C.size_t(len(rel)), &out, d)
	})
	return uint32(out), err
}

// LllReduce reduces an integer basis in place; see expmath.LllReduce.
func LllReduce(basis []int64, dim int) (uint32, error) {
	if dim < 0 {
		return 0, &expmath.InvalidInputError{Name: "dim", Reason: "must be in 1..=8"}
	}
	var out C.uint32_t
	err := call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_lll_reduce(cptr[C.int64_t](ptr(basis)), C.size_t(len(basis)), C.size_t(dim), &out, d)
	})
	return uint32(out), err
}

// FindPoly finds integer polynomial coefficients; see expmath.FindPoly.
func FindPoly(x float64, maxCoeff int64, maxIter uint32, coeffs []int64) error {
	return call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_find_poly(C.double(x), C.int64_t(maxCoeff), C.uint32_t(maxIter),
			cptr[C.int64_t](ptr(coeffs)), C.size_t(len(coeffs)), d)
	})
}

// IdentifyLinear finds a relation with caller constants; see expmath.IdentifyLinear.
func IdentifyLinear(x float64, basis []float64, maxCoeff int64, maxIter uint32, coeffs []int64) error {
	return call(func(d *C.rm_expmath_error_detail) C.int32_t {
		return C.rm_expmath_identify_linear(C.double(x), cptr[C.double](ptr(basis)), C.size_t(len(basis)),
			C.int64_t(maxCoeff), C.uint32_t(maxIter), cptr[C.int64_t](ptr(coeffs)), C.size_t(len(coeffs)), d)
	})
}
