package expmath

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-expmath-rust/go/internal/fixture"
)

type out struct {
	integer string
	value   float64
}

func fl[T Float](v T) out { return out{value: float64(v)} }
func integer(v int64) out { return out{integer: strconv.FormatInt(v, 10)} }

type (
	report struct {
		rows, errorRows, xRows int
		worst                  float64
	}
	replayCase struct {
		function, label  string
		args             []string
		index            int
		expected, oracle string
		scale, k         float64
		x                *float64
	}
)

func number(s string) float64 {
	v, ok, e := fixture.Float(s)
	if e != nil || !ok {
		return math.NaN()
	}
	return v
}

func (c replayCase) arg(i int) float64 {
	if i < 0 || i >= len(c.args) {
		return math.NaN()
	}
	return number(c.args[i])
}

func (c replayCase) int(i int) int64 {
	if i < 0 || i >= len(c.args) {
		return 0
	}
	v, e := strconv.ParseInt(c.args[i], 10, 64)
	if e != nil {
		return 0
	}
	return v
}

// Missing or unparseable arguments use the Rust accessors' fallback values.
func (c replayCase) uint(i int) uint64 {
	if i < 0 || i >= len(c.args) {
		return 0
	}
	v, err := strconv.ParseUint(c.args[i], 10, 64)
	if err != nil {
		return 0
	}
	return v
}

func (c replayCase) size(i int) int {
	if i < 0 || i >= len(c.args) {
		return 0
	}
	v, err := strconv.ParseUint(c.args[i], 10, strconv.IntSize-1)
	if err != nil {
		return 0
	}
	return int(v)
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
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		return nil, err
	}
	if strings.Join(table.Columns, "\t") != "function\tcase\targs\tindex\terror\to\tscale\tk\tx" {
		return nil, fmt.Errorf("%s: columns %v", name, table.Columns)
	}
	all := make([]replayCase, 0, len(table.Rows))
	for _, r := range table.Rows {
		index, err := strconv.Atoi(r[3])
		if err != nil {
			return nil, fmt.Errorf("bad index: %w", err)
		}
		c := replayCase{function: r[0], label: r[1], index: index, expected: r[4], oracle: r[5], scale: number(r[6]), k: number(r[7])}
		if r[2] != "-" {
			c.args = strings.Split(r[2], ",")
		}
		if r[8] != "-" {
			v := number(r[8])
			c.x = &v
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
	if s == "" {
		return false
	}
	for _, r := range s {
		if r < '0' || r > '9' {
			return false
		}
	}
	return true
}

// checkValue preserves O: |y-o| <= k*eps*scale, exact bits at scale +0,
// and X: |y-x| <= k*eps*scale + |x-o|. Integer rows require integer outputs.
func checkValue[T Float](c replayCase, values []out, r *report) string {
	if c.index < 0 || c.index >= len(values) {
		return fmt.Sprintf("no value %d", c.index)
	}
	got := values[c.index]
	if integerText(c.oracle) {
		want, ok := new(big.Int).SetString(c.oracle, 10)
		if !ok || got.integer != want.String() {
			return fmt.Sprintf("integer row: got %+v, oracle %s", got, c.oracle)
		}
		return ""
	}
	if got.integer != "" {
		return fmt.Sprintf("float row: got %+v", got)
	}
	y, o := got.value, number(c.oracle)
	unit := float64(epsilon[T]()) * c.scale
	bound := c.k * unit
	delta := math.Abs(y - o)
	if unit > 0 && delta/unit > r.worst {
		r.worst = delta / unit
	}
	exactRow := math.Float64bits(c.scale) == 0
	exact := exactRow && math.Float64bits(y) == math.Float64bits(o)
	failures := make([]string, 0, 2)
	if !exact && (math.IsNaN(delta) || delta > bound || exactRow) {
		failures = append(failures, fmt.Sprintf("route O: got %g, oracle %g, error %g, bound %g", y, o, delta, bound))
	}
	if c.x != nil {
		r.xRows++
		dx := math.Abs(y - *c.x)
		if math.IsNaN(dx) || dx > bound+math.Abs(*c.x-o) {
			failures = append(failures, fmt.Sprintf("route X: got %g, x %g", y, *c.x))
		}
	}
	return strings.Join(failures, "; ")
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
		if c.function != function {
			continue
		}
		r.rows++
		if r.rows == 1 || c.label != last {
			values, got = f(c)
			last = c.label
		}
		failure := ""
		switch {
		case c.expected != "-":
			r.errorRows++
			if !errorMatches(c.expected, got) {
				failure = fmt.Sprintf("expected %s, got %v", c.expected, got)
			}
		case got != nil:
			failure = fmt.Sprintf("expected %s, got %v", c.oracle, got)
		default:
			failure = checkValue[T](c, values, &r)
		}
		if failure != "" {
			failures = append(failures, fmt.Sprintf("%s %s index=%d: %s", function, c.label, c.index, failure))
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

func replayTerms[T Float](t *testing.T, f func(T, []int64) (int, bool, error)) report {
	t.Helper()
	return replay[T](t, "cf_terms", func(c replayCase) ([]out, error) {
		terms := make([]int64, c.size(1))
		n, done, err := f(arg[T](c, 0), terms)
		if err != nil {
			return nil, err
		}
		complete := int64(0)
		if done {
			complete = 1
		}
		v := []out{integer(int64(n)), integer(complete)}
		for _, a := range terms[:n] {
			v = append(v, integer(a))
		}
		return v, nil
	})
}

func replayConvergents[T Float](t *testing.T, f func([]int64, []int64, []int64) error) report {
	t.Helper()
	return replay[T](t, "convergents", func(c replayCase) ([]out, error) {
		p, q := make([]int64, c.size(0)), make([]int64, c.size(1))
		err := f(c.ints(2, len(c.args)), p, q)
		if err != nil {
			return nil, err
		}
		v := make([]out, 0, len(p)+len(q))
		for _, a := range append(p, q...) {
			v = append(v, integer(a))
		}
		return v, nil
	})
}

func valueCase[T Float](f func([]int64) (T, error)) func(replayCase) ([]out, error) {
	return func(c replayCase) ([]out, error) { v, err := f(c.ints(0, len(c.args))); return []out{fl(v)}, err }
}

func replayValue[T Float](t *testing.T, f func([]int64) (T, error)) report {
	t.Helper()
	return replay[T](t, "cf_value", valueCase(f))
}
