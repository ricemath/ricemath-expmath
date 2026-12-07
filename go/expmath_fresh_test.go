package expmath

import (
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// freshArgs parses the argument columns of a fresh row.
type freshArgs []string

func (a freshArgs) f(i int) float64 {
	v, err := strconv.ParseFloat(a[i], 64)
	if err != nil {
		panic(err)
	}
	return v
}

func (a freshArgs) i(i int) int64 {
	v, err := strconv.ParseInt(a[i], 10, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func (a freshArgs) u(i int) uint64 {
	v, err := strconv.ParseUint(a[i], 10, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func (a freshArgs) u32(i int) uint32 {
	v, err := strconv.ParseUint(a[i], 10, 32)
	if err != nil {
		panic(err)
	}
	return uint32(v)
}

func (a freshArgs) n(i int) int { return int(a.i(i)) }

func (a freshArgs) ints(from int) []int64 {
	out := make([]int64, 0, len(a)-from)
	for j := from; j < len(a); j++ {
		out = append(out, a.i(j))
	}
	return out
}

func (a freshArgs) floats(from int) []float64 {
	out := make([]float64, 0, len(a)-from)
	for j := from; j < len(a); j++ {
		out = append(out, a.f(j))
	}
	return out
}

func freshList[V any](head []any, values []V) []any {
	for _, v := range values {
		head = append(head, v)
	}
	return head
}

func freshCheck(err error) {
	if err != nil {
		panic(err)
	}
}

// freshEvaluate calls the pure Go function of a fresh row and returns its outputs in the order of column O.
func freshEvaluate(name string, a freshArgs) []any {
	switch name {
	case "cf_terms":
		t := make([]int64, a.n(1))
		n, done, err := CfTerms(a.f(0), t)
		freshCheck(err)
		b := 0
		if done {
			b = 1
		}
		return freshList([]any{n, b}, t[:n])
	case "convergents":
		t := a.ints(0)
		p, q := make([]int64, len(t)), make([]int64, len(t))
		freshCheck(Convergents(t, p, q))
		return freshList(freshList(nil, p), q)
	case "cf_value":
		v, err := CfValue[float64](a.ints(0))
		freshCheck(err)
		return []any{v}
	case "best_rational", "rational_within":
		var p int64
		var q uint32
		var err error
		if name == "best_rational" {
			p, q, err = BestRational(a.f(0), a.u32(1))
		} else {
			p, q, err = RationalWithin(a.f(0), a.f(1))
		}
		freshCheck(err)
		return []any{p, q}
	case "farey_neighbors":
		p1, q1, p2, q2, err := FareyNeighbors(a.i(0), a.u32(1), a.u32(2))
		freshCheck(err)
		return []any{p1, q1, p2, q2}
	case "simplest_between":
		p, q, err := SimplestBetween(a.i(0), a.u32(1), a.i(2), a.u32(3))
		freshCheck(err)
		return []any{p, q}
	}
	return freshQuadratic(name, a)
}

func freshPair(x, y uint64, err error) []any {
	freshCheck(err)
	return []any{x, y}
}

func freshQuadratic(name string, a freshArgs) []any {
	switch name {
	case "sqrt_cf":
		t := make([]uint64, a.n(1))
		a0, n := SqrtCf(a.u(0), t)
		return freshList([]any{a0, n}, t[:min(n, len(t))])
	case "pell":
		return freshPair(Pell(a.u(0)))
	case "pell_negative":
		return freshPair(PellNegative(a.u(0)))
	case "pell_nth":
		return freshPair(PellNth(a.u(0), a.u32(1)))
	case "pell_general_next":
		return freshPair(PellGeneralNext(a.u(0), a.u(1), a.u(2)))
	case "quadratic_cf":
		t := make([]int64, a.n(3))
		pre, period, err := QuadraticCf(a.i(0), a.i(1), a.u(2), t)
		freshCheck(err)
		return freshList([]any{pre, period}, t[:min(pre+period, len(t))])
	case "pell_general":
		t := make([][2]uint64, a.n(2))
		n, err := PellGeneral(a.u(0), a.i(1), t)
		freshCheck(err)
		out := []any{n}
		for _, v := range t[:min(n, len(t))] {
			out = append(out, v[0], v[1])
		}
		return out
	}
	return freshMore(name, a)
}

func freshMore(name string, a freshArgs) []any {
	switch name {
	case "pade":
		num, den, work := make([]float64, a.n(0)), make([]float64, a.n(1)), make([]float64, 64)
		freshCheck(Pade(a.floats(2), num, den, work))
		return freshList(freshList(nil, num), den)
	case "pade_eval":
		v, err := PadeEval([]float64{a.f(0), a.f(1)}, []float64{a.f(2), a.f(3)}, a.f(4))
		freshCheck(err)
		return []any{v}
	case "series_reciprocal", "series_exp", "series_log":
		f := a.floats(0)
		out := make([]float64, len(f))
		fn := map[string]func([]float64, []float64) error{
			"series_reciprocal": SeriesReciprocal[float64],
			"series_exp":        SeriesExp[float64],
			"series_log":        SeriesLog[float64],
		}[name]
		freshCheck(fn(f, out))
		return freshList(nil, out)
	case "pslq", "find_poly", "identify_linear":
		rel := make([]int64, 2)
		switch name {
		case "pslq":
			_, err := Pslq(a.floats(0), 1000, 1000, rel)
			freshCheck(err)
		case "find_poly":
			freshCheck(FindPoly(a.f(0), 1000, 1000, rel))
		default:
			freshCheck(IdentifyLinear(a.f(0), []float64{a.f(1)}, 1000, 1000, rel))
		}
		return freshList(nil, rel)
	}
	return freshLattice(name, a)
}

func freshLattice(name string, a freshArgs) []any {
	switch name {
	case "lll_reduce":
		b := a.ints(1)
		n, err := LllReduce(b, a.n(0))
		freshCheck(err)
		return freshList([]any{n}, b)
	case "hermite_normal_form", "smith_normal_form":
		b := a.ints(1)
		d := make([]int64, 2)
		var n int
		var err error
		if name == "hermite_normal_form" {
			n, err = HermiteNormalForm(b, a.n(0))
		} else {
			n, err = SmithNormalForm(b, a.n(0), d)
			b = d
		}
		freshCheck(err)
		return freshList([]any{n}, b)
	case "integer_kernel":
		k := make([]int64, a.n(0)*a.n(0)+2)
		n, err := IntegerKernel(a.ints(1), a.n(0), k)
		freshCheck(err)
		return freshList([]any{n}, k)
	case "solve_integer":
		b := a.ints(1)
		x := make([]int64, a.n(0)+2)
		freshCheck(SolveInteger(b[:4], a.n(0), b[4:], x))
		return freshList(nil, x)
	}
	panic("unknown fresh function " + name)
}

// TestFreshPointsF64 replays the f64 rows of tests/sverif/generated/fresh_points.tsv against column O.
func TestFreshPointsF64(t *testing.T) {
	data, err := os.ReadFile("../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, row := range strings.Split(strings.TrimRight(string(data), "\n"), "\n") {
		if !strings.HasPrefix(row, "f64\t") {
			continue
		}
		fields := strings.Split(row, "\t")
		if len(fields) != 13 {
			t.Fatalf("bad row %q", row)
		}
		name := fields[1]
		var args freshArgs
		for _, v := range fields[2:9] {
			if v != "-" {
				args = append(args, v)
			}
		}
		want := strings.Split(fields[9], ",")
		scale, err1 := strconv.ParseFloat(fields[10], 64)
		k, err2 := strconv.ParseFloat(fields[11], 64)
		if err1 != nil || err2 != nil {
			t.Fatalf("bad bound in %q", row)
		}
		bound := k * 0x1p-52 * scale
		got := freshEvaluate(name, args)
		if len(got) != len(want) {
			t.Fatalf("%s %v: %d outputs, column O has %d", name, args, len(got), len(want))
		}
		for j, g := range got {
			v, isFloat := g.(float64)
			if !isFloat {
				if fmt.Sprint(g) != want[j] {
					t.Errorf("%s %v [%d]: %v oracle %s", name, args, j, g, want[j])
				}
				continue
			}
			o, err := strconv.ParseFloat(want[j], 64)
			if err != nil {
				t.Fatal(err)
			}
			if scale == 0 {
				if math.Float64bits(v) != math.Float64bits(o) {
					t.Errorf("%s %v [%d]: %v oracle %v (bits)", name, args, j, v, o)
				}
			} else if math.Abs(v-o) > bound {
				t.Errorf("%s %v [%d]: %v oracle %v bound %v", name, args, j, v, o, bound)
			}
		}
		count++
	}
	if count < 60 {
		t.Fatalf("fresh f64 coverage: %d rows", count)
	}
}
