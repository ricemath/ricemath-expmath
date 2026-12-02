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
type replayCase struct{ fields, args []string }

func number(s string) float64 {
	v, ok, e := fixture.Float(s)
	if e != nil || !ok {
		return math.NaN()
	}
	return v
}

func (c replayCase) field(i int) string {
	if i >= 0 && i < len(c.args) {
		return c.args[i]
	}
	return ""
}

func parsed[V any](v V, err error) V {
	if err != nil {
		var zero V
		return zero
	}
	return v
}
func (c replayCase) arg(i int) float64 { return number(c.field(i)) }
func (c replayCase) int(i int) int64   { return parsed(strconv.ParseInt(c.field(i), 10, 64)) }
func (c replayCase) uint(i int) uint64 { return parsed(strconv.ParseUint(c.field(i), 10, 64)) }
func (c replayCase) size(i int) int {
	return int(parsed(strconv.ParseUint(c.field(i), 10, strconv.IntSize-1)))
}
func arg[T Float](c replayCase, i int) T { return fromF64[T](c.arg(i)) }
func floats[T Float](c replayCase, from, to int) []T {
	v := make([]T, to-from)
	for i := range v {
		v[i] = arg[T](c, from+i)
	}
	return v
}

func (c replayCase) ints(from, to int) []int64 {
	v := make([]int64, to-from)
	for i := range v {
		v[i] = c.int(from + i)
	}
	return v
}

// cases selects the type's fixture. Integers retain their text, never float64.
func cases[T Float]() ([]replayCase, error) {
	name := choose(is32[T](), "cases_f32.tsv", "cases.tsv")
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		return nil, err
	}
	if strings.Join(table.Columns, "\t") != "function\tcase\targs\tindex\terror\to\tscale\tk\tx" {
		return nil, fmt.Errorf("%s: columns %v", name, table.Columns)
	}
	all := make([]replayCase, 0, len(table.Rows))
	for _, r := range table.Rows {
		c := replayCase{fields: r}
		if r[2] != "-" {
			c.args = strings.Split(r[2], ",")
		}
		_ = c.uint(0)
		_ = floats[T](c, 0, len(c.args))
		all = append(all, c)
	}
	return all, nil
}

func errorMatches(want string, got error) bool {
	var invalid *InvalidInputError
	return (strings.HasPrefix(want, "InvalidInput:") && errors.As(got, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")) || (want == "NoValue" && errors.Is(got, ErrNoValue))
}

func integerText(s string) bool {
	s = strings.TrimPrefix(s, "-")
	return s != "" && strings.Trim(s, "0123456789") == ""
}

// checkValue preserves O: |y-o| <= k*eps*scale, exact bits at scale +0,
// and X: |y-x| <= k*eps*scale + |x-o|. Integer rows require integer outputs.
func checkValue[T Float](c replayCase, values []out, r *report) bool {
	index, err := strconv.Atoi(c.fields[3])
	if err != nil || index < 0 || index >= len(values) {
		return false
	}
	got := values[index]
	if integerText(c.fields[5]) {
		_, float := got.(float64)
		return !float && fmt.Sprint(got) == c.fields[5]
	}
	y, ok := got.(float64)
	o, scale, k := number(c.fields[5]), number(c.fields[6]), number(c.fields[7])
	unit := float64(epsilon[T]()) * scale
	bound, delta := k*unit, math.Abs(y-o)
	if unit > 0 {
		r.worst = math.Max(r.worst, delta/unit)
	}
	exact := math.Float64bits(scale) == 0
	pass := ok && choose(exact, math.Float64bits(y) == math.Float64bits(o), delta <= bound)
	if c.fields[8] != "-" {
		r.xRows++
		x := number(c.fields[8])
		pass = pass && math.Abs(y-x) <= bound+math.Abs(x-o)
	}
	return pass
}

// runReplay computes each case once, collecting every failure. Error rows match
// kind and input name. A function with no rows fails. Worst is in eps*scale units.
func runReplay[T Float](function string, f func(replayCase) ([]out, error)) (report, string) {
	all, err := cases[T]()
	r := report{}
	if err != nil {
		return r, err.Error()
	}
	failures := make([]string, 0)
	last := ""
	var values []out
	var got error
	for _, c := range all {
		if c.fields[0] != function {
			continue
		}
		r.rows++
		if r.rows == 1 || c.fields[1] != last {
			values, got = f(c)
			last = c.fields[1]
		}
		pass := false
		if c.fields[4] != "-" {
			r.errorRows++
			pass = errorMatches(c.fields[4], got)
		} else {
			pass = got == nil && checkValue[T](c, values, &r)
		}
		if !pass {
			failures = append(failures, fmt.Sprintf("%v: got %v, error %v", c.fields, values, got))
		}
	}
	if r.rows == 0 {
		return r, "no rows of " + function
	}
	if len(failures) > 0 {
		return r, fmt.Sprintf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return r, ""
}

func replay[T Float](t *testing.T, name string, f func(replayCase) ([]out, error)) report {
	t.Helper()
	r, failures := runReplay[T](name, f)
	if failures != "" {
		t.Errorf("%s", failures)
	}
	return r
}

func integerOutputs(v []int64) []out {
	r := make([]out, len(v))
	for i, n := range v {
		r[i] = integer(n)
	}
	return r
}

func replayTerms[T Float](t *testing.T, f func(T, []int64) (int, bool, error)) report {
	return replay[T](t, "cf_terms", func(c replayCase) ([]out, error) {
		terms := make([]int64, c.size(1))
		n, done, err := f(arg[T](c, 0), terms)
		complete := choose(done, int64(1), int64(0))
		return integerOutputs(append([]int64{int64(n), complete}, terms[:n]...)), err
	})
}

func replayConvergents[T Float](t *testing.T, f func([]int64, []int64, []int64) error) report {
	return replay[T](t, "convergents", func(c replayCase) ([]out, error) {
		p, q := make([]int64, c.size(0)), make([]int64, c.size(1))
		err := f(c.ints(2, len(c.args)), p, q)
		return integerOutputs(append(p, q...)), err
	})
}

func valueCase[T Float](f func([]int64) (T, error)) func(replayCase) ([]out, error) {
	return func(c replayCase) ([]out, error) { v, err := f(c.ints(0, len(c.args))); return []out{fl(v)}, err }
}

func replayValue[T Float](t *testing.T, f func([]int64) (T, error)) report {
	return replay[T](t, "cf_value", valueCase(f))
}
