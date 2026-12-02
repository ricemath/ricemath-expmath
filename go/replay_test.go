package expmath

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-expmath-rust/go/internal/fixture"
)

type out = any

func fl[T Float](v T) out { return float64(v) }
func integer(v int64) out { return v }

type report struct {
	rows, errorRows, xRows int
	worst                  float64
}
type replayCase []string

func number(s string) float64 {
	v, ok, e := fixture.Float(s)
	return choose(e == nil && ok, v, math.NaN())
}

func (c replayCase) arguments() []string { return choose(c[2] == "-", nil, strings.Split(c[2], ",")) }

func parsed[V any](v V, err error) V {
	var zero V
	return choose(err == nil, v, zero)
}

func (c replayCase) ints(from int) []int64 {
	fields := c.arguments()[from:]
	values := make([]int64, len(fields))
	for i, field := range fields {
		values[i] = parsed(strconv.ParseInt(field, 10, 64))
	}
	return values
}

// cases selects the type's fixture. Integers retain their text, never float64.
func cases[T Float]() (*fixture.Table, error) {
	name := choose(is32[T](), "cases_f32.tsv", "cases.tsv")
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err == nil && strings.Join(table.Columns, "\t") != "function\tcase\targs\tindex\terror\to\tscale\tk\tx" {
		err = fmt.Errorf("%s: columns %v", name, table.Columns)
	}
	return table, err
}

func errorMatches(want string, got error) bool {
	var invalid *InvalidInputError
	return (strings.HasPrefix(want, "InvalidInput:") && errors.As(got, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")) || (want == "NoValue" && errors.Is(got, ErrNoValue))
}

func integerText(s string) bool {
	return s != "" && s != "-" && strings.Trim(strings.TrimPrefix(s, "-"), "0123456789") == ""
}

// checkValue preserves O: |y-o| <= k*eps*scale, exact bits at scale +0,
// and X: |y-x| <= k*eps*scale + |x-o|. Integer rows require integer outputs.
func checkValue[T Float](c replayCase, values []out, r *report) bool {
	index, err := strconv.Atoi(c[3])
	if err != nil || index < 0 || index >= len(values) {
		return false
	}
	got := values[index]
	if integerText(c[5]) {
		_, float := got.(float64)
		return !float && fmt.Sprint(got) == c[5]
	}
	y, ok := got.(float64)
	o, scale, k := number(c[5]), number(c[6]), number(c[7])
	unit := float64(epsilon[T]()) * scale
	bound, delta := k*unit, math.Abs(y-o)
	if unit > 0 {
		r.worst = math.Max(r.worst, delta/unit)
	}
	exact := math.Float64bits(scale) == 0
	pass := ok && choose(exact, math.Float64bits(y) == math.Float64bits(o), delta <= bound)
	if c[8] != "-" {
		r.xRows++
		x := number(c[8])
		pass = pass && math.Abs(y-x) <= bound+math.Abs(x-o)
	}
	return pass
}

// runReplay computes each case once, collecting every failure. Error rows match
// kind and input name. A function with no rows fails. Worst is in eps*scale units.
func runReplay[T Float](function string, f any) (report, string) {
	all, err := cases[T]()
	r := report{}
	if err != nil {
		return r, err.Error()
	}
	failures := make([]string, 0)
	last := ""
	var values []out
	var got error
	for _, row := range all.Rows {
		c := replayCase(row)
		if c[0] != function {
			continue
		}
		r.rows++
		if r.rows == 1 || c[1] != last {
			values, got = callCase[T](f, c)
			last = c[1]
		}
		pass := false
		if c[4] != "-" {
			r.errorRows++
			pass = errorMatches(c[4], got)
		} else {
			pass = got == nil && checkValue[T](c, values, &r)
		}
		if !pass {
			failures = append(failures, fmt.Sprintf("%v: got %v, error %v", c, values, got))
		}
	}
	summary := choose(len(failures) > 0, fmt.Sprintf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n")), "")
	return r, choose(r.rows == 0, "no rows of "+function, summary)
}

func replay[T Float](t *testing.T, name string, f any) report {
	t.Helper()
	r, failures := runReplay[T](name, f)
	if failures != "" {
		t.Errorf("%s", failures)
	}
	return r
}

// callCase adapts each buffer shape while preserving integer outputs exactly.
func callCase[T Float](f any, c replayCase) ([]out, error) {
	args := c.arguments()
	switch fn := f.(type) {
	case func([]int64) (T, error):
		v, err := fn(c.ints(0))
		return []out{fl(v)}, err
	case func(T, []int64) (int, bool, error):
		terms := make([]int64, parsed(strconv.Atoi(args[1])))
		n, done, err := fn(fromF64[T](number(args[0])), terms)
		return integerOutputs(append([]int64{int64(n), choose(done, int64(1), int64(0))}, terms[:n]...)), err
	case func([]int64, []int64, []int64) error:
		np, nq := parsed(strconv.Atoi(args[0])), parsed(strconv.Atoi(args[1]))
		p, q := make([]int64, np, np+nq), make([]int64, nq)
		err := fn(c.ints(2), p, q)
		return integerOutputs(append(p, q...)), err
	default:
		return nil, fmt.Errorf("unsupported replay shape %T", f)
	}
}

func integerOutputs(v []int64) []out {
	r := make([]out, len(v))
	for i, n := range v {
		r[i] = integer(n)
	}
	return r
}
