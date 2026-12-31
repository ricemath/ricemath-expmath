package expmath

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

// freshArgs holds the argument columns of a fresh row.
type freshArgs []string

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func (a freshArgs) f(j int) float64 {
	v, err := strconv.ParseFloat(a[j], 64)
	must(err)
	return v
}

func (a freshArgs) i(j int) int64 {
	v, err := strconv.ParseInt(a[j], 10, 64)
	must(err)
	return v
}

func (a freshArgs) u(j int) uint64 {
	v, err := strconv.ParseUint(a[j], 10, 64)
	must(err)
	return v
}

func (a freshArgs) u32(j int) uint32 {
	v, err := strconv.ParseUint(a[j], 10, 32)
	must(err)
	return uint32(v)
}

func (a freshArgs) n(j int) int { return int(a.i(j)) }

func (a freshArgs) ints(from int) []int64 { return each(len(a), from, a.i) }

func (a freshArgs) floats(from int) []float64 { return each(len(a), from, a.f) }

func each[T any](end, from int, at func(int) T) []T {
	out := make([]T, 0, end-from)
	for j := from; j < end; j++ {
		out = append(out, at(j))
	}
	return out
}

func list[V any](head []any, values ...V) []any {
	for _, v := range values {
		head = append(head, v)
	}
	return head
}

func two[X, Y any](x X, y Y, err error) []any {
	must(err)
	return []any{x, y}
}

func series(fn func([]float64, []float64) error) func(freshArgs) []any {
	return func(a freshArgs) []any {
		out := make([]float64, len(a))
		must(fn(a.floats(0), out))
		return list(nil, out...)
	}
}

func relation(fn func(a freshArgs, rel []int64) error) func(freshArgs) []any {
	return func(a freshArgs) []any {
		rel := make([]int64, 2)
		must(fn(a, rel))
		return list(nil, rel...)
	}
}

func basis[N int | uint32](fn func([]int64, int) (N, error)) func(freshArgs) []any {
	return func(a freshArgs) []any {
		b := a.ints(1)
		n, err := fn(b, a.n(0))
		return list(two(n, "", err)[:1], b...)
	}
}

// freshEvaluate calls the pure Go function of a fresh row; outputs follow the order of column O.
var freshEvaluate = map[string]func(a freshArgs) []any{
	"cf_terms": func(a freshArgs) []any {
		t := make([]int64, a.n(1))
		n, done, err := CfTerms(a.f(0), t)
		must(err)
		return list([]any{n, map[bool]int{true: 1}[done]}, t[:n]...)
	},
	"convergents": func(a freshArgs) []any {
		t := a.ints(0)
		p, q := make([]int64, len(t)), make([]int64, len(t))
		must(Convergents(t, p, q))
		return list(list(nil, p...), q...)
	},
	"cf_value": func(a freshArgs) []any {
		v, err := CfValue[float64](a.ints(0))
		return two(v, "", err)[:1]
	},
	"best_rational":   func(a freshArgs) []any { return two(BestRational(a.f(0), a.u32(1))) },
	"rational_within": func(a freshArgs) []any { return two(RationalWithin(a.f(0), a.f(1))) },
	"farey_neighbors": func(a freshArgs) []any {
		p1, q1, p2, q2, err := FareyNeighbors(a.i(0), a.u32(1), a.u32(2))
		return append(two(p1, q1, err), p2, q2)
	},
	"simplest_between":  func(a freshArgs) []any { return two(SimplestBetween(a.i(0), a.u32(1), a.i(2), a.u32(3))) },
	"pell":              func(a freshArgs) []any { return two(Pell(a.u(0))) },
	"pell_negative":     func(a freshArgs) []any { return two(PellNegative(a.u(0))) },
	"pell_nth":          func(a freshArgs) []any { return two(PellNth(a.u(0), a.u32(1))) },
	"pell_general_next": func(a freshArgs) []any { return two(PellGeneralNext(a.u(0), a.u(1), a.u(2))) },
	"sqrt_cf": func(a freshArgs) []any {
		t := make([]uint64, a.n(1))
		a0, n := SqrtCf(a.u(0), t)
		return list([]any{a0, n}, t[:min(n, len(t))]...)
	},
	"quadratic_cf": func(a freshArgs) []any {
		t := make([]int64, a.n(3))
		pre, period, err := QuadraticCf(a.i(0), a.i(1), a.u(2), t)
		return list(two(pre, period, err), t[:min(pre+period, len(t))]...)
	},
	"pell_general": func(a freshArgs) []any {
		t := make([][2]uint64, a.n(2))
		n, err := PellGeneral(a.u(0), a.i(1), t)
		must(err)
		out := []any{n}
		for _, v := range t[:min(n, len(t))] {
			out = list(out, v[0], v[1])
		}
		return out
	},
	"pade": func(a freshArgs) []any {
		num, den := make([]float64, a.n(0)), make([]float64, a.n(1))
		must(Pade(a.floats(2), num, den, make([]float64, 64)))
		return list(list(nil, num...), den...)
	},
	"pade_eval": func(a freshArgs) []any {
		v, err := PadeEval([]float64{a.f(0), a.f(1)}, []float64{a.f(2), a.f(3)}, a.f(4))
		return two(v, "", err)[:1]
	},
	"series_reciprocal": series(SeriesReciprocal[float64]),
	"series_exp":        series(SeriesExp[float64]),
	"series_log":        series(SeriesLog[float64]),
	"pslq": relation(func(a freshArgs, rel []int64) error {
		_, err := Pslq(a.floats(0), 1000, 1000, rel)
		return err
	}),
	"find_poly": relation(func(a freshArgs, rel []int64) error { return FindPoly(a.f(0), 1000, 1000, rel) }),
	"identify_linear": relation(func(a freshArgs, rel []int64) error {
		return IdentifyLinear(a.f(0), []float64{a.f(1)}, 1000, 1000, rel)
	}),
	"lll_reduce":          basis(LllReduce),
	"hermite_normal_form": basis(HermiteNormalForm),
	"smith_normal_form": func(a freshArgs) []any {
		d := make([]int64, 2)
		n, err := SmithNormalForm(a.ints(1), a.n(0), d)
		return list(two(n, "", err)[:1], d...)
	},
	"integer_kernel": func(a freshArgs) []any {
		k := make([]int64, a.n(0)*a.n(0)+2)
		n, err := IntegerKernel(a.ints(1), a.n(0), k)
		return list(two(n, "", err)[:1], k...)
	},
	"solve_integer": func(a freshArgs) []any {
		b, x := a.ints(1), make([]int64, a.n(0)+2)
		must(SolveInteger(b[:4], a.n(0), b[4:], x))
		return list(nil, x...)
	},
}

// TestFreshPointsF64 replays the f64 rows of tests/sverif/generated/fresh_points.tsv against column O.
func TestFreshPointsF64(t *testing.T) {
	data, err := repoFile(t, "tests/sverif/generated/fresh_points.tsv"), error(nil)
	must(err)
	count := 0
	for _, row := range strings.Split(strings.TrimRight(string(data), "\n"), "\n") {
		fields := strings.Split(row, "\t")
		if fields[0] != "f64" || len(fields) != 13 {
			continue
		}
		var args freshArgs
		for _, v := range fields[2:9] {
			if v != "-" {
				args = append(args, v)
			}
		}
		meta := freshArgs(fields[10:12])
		scale, bound := meta.f(0), meta.f(1)*0x1p-52*meta.f(0)
		want, got := strings.Split(fields[9], ","), freshEvaluate[fields[1]](args)
		if len(got) != len(want) {
			t.Fatalf("%s %v: %d outputs, column O has %d", fields[1], args, len(got), len(want))
		}
		for j, g := range got {
			v, isFloat := g.(float64)
			o, parseErr := strconv.ParseFloat(want[j], 64)
			if parseErr != nil && isFloat {
				t.Fatalf("column O %q: %v", want[j], parseErr)
			}
			ok := !isFloat && fmt.Sprint(g) == want[j] ||
				isFloat && scale == 0 && math.Float64bits(v) == math.Float64bits(o) ||
				isFloat && scale != 0 && math.Abs(v-o) <= bound
			if !ok {
				t.Errorf("%s %v [%d]: %v oracle %s bound %v", fields[1], args, j, g, want[j], bound)
			}
		}
		count++
	}
	if count < 60 {
		t.Fatalf("fresh f64 coverage: %d rows", count)
	}
}

// TestFreshErrorContract checks public errors and success after each failure.
func TestFreshErrorContract(t *testing.T) {
 for _, x := range []float64{math.NaN(), 0x1p-63} {
  _, _, err := CfTerms(x, make([]int64, 4))
  if math.IsNaN(x) {
   var invalid *InvalidInputError
   if !errors.As(err, &invalid) || !errors.Is(err, ErrInvalidInput) || errors.Is(err, ErrNoValue) {
    t.Fatalf("invalid classification: %v", err)
   }
   if invalid.Name != "x" || invalid.Reason != "must be finite" || err.Error() != "invalid input x: must be finite" {
    t.Fatalf("invalid detail: %#v", invalid)
   }
  } else {
   var none *NoValueError
   if !errors.As(err, &none) || !errors.Is(err, ErrNoValue) || errors.Is(err, ErrInvalidInput) {
    t.Fatalf("no-value classification: %v", err)
   }
   if none.Reason != "x is outside the range 2^-62 <= |x| < 2^62" || err.Error() != "no value: " + none.Reason {
    t.Fatalf("no-value detail: %#v", none)
   }
  }
  terms := make([]int64, 4)
  n, done, err := CfTerms(1.5, terms)
  if err != nil || !done || n != 2 || terms[0] != 1 || terms[1] != 2 {
   t.Fatalf("success after error: %v %v %v %v", n, done, terms, err)
  }
 }
}
