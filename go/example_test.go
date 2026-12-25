package expmath_test

import (
	"errors"
	"fmt"
	"math"

	expmath "ricemath.com/expmath"
)

func ExampleCfTerms() {
	// docs:start
	terms := make([]int64, 40)
	n, complete, err := expmath.CfTerms(3.141592653589793, terms)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("count=%d complete=%t\nterms=%v\n", n, complete, terms[:n])
	// docs:end

	// Output:
	// count=27 complete=true
	// terms=[3 7 15 1 292 1 1 1 2 1 3 1 14 3 3 2 1 3 3 7 2 1 1 3 2 42 2]
}

func ExampleLllReduce() {
	basis := []int64{1, 1, 1, -1, 0, 2, 3, 5, 7}
	swaps, err := expmath.LllReduce(basis, 3)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("swaps=%d\nbasis=%v\n", swaps, basis)
	// Output:
	// swaps=2
	// basis=[-1 0 0 0 1 1 0 -1 1]
}

func ExamplePade() {
	series := []float64{1, 1, 0.5, 0.16666666666666666, 0.041666666666666664}
	num, den, work := make([]float64, 3), make([]float64, 3), make([]float64, 6)
	if err := expmath.Pade(series, num, den, work); err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("num=%.10g\nden=%.10g\n", num, den)
	// Output:
	// num=[1 0.5 0.08333333333]
	// den=[1 -0.5 0.08333333333]
}

func ExamplePslq() {
	x := []float64{3.141592653589793, 1, 9.283185307179586}
	relation := make([]int64, len(x))
	iterations, err := expmath.Pslq(x, 100, 200, relation)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("iterations=%d\nrelation=%v\n", iterations, relation)
	// Output:
	// iterations=3
	// relation=[2 3 -1]
}

func Example_errors() {
	// docs:start
	_, _, err := expmath.CfTerms(math.NaN(), make([]int64, 5))
	fmt.Printf("invalid input: %t\n", errors.Is(err, expmath.ErrInvalidInput))
	var detail *expmath.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument=%s reason=%s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("%v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument=x reason=must be finite
	// invalid input x: must be finite
}

func ExampleConstantDD() {
	hi, lo, err := expmath.ConstantDD(expmath.Pi)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("hi=%v lo=%v\n", hi, lo)

	// Output:
	// hi=3.141592653589793 lo=1.2246467991473532e-16
}
