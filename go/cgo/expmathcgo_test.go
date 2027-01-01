//go:build cgo && ricemath_capi

package expmathcgo

import (
	"errors"
	"fmt"
	"math"
	"os"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"

	expmath "ricemath.com/expmath"
	"ricemath.com/expmath/internal/fixture"
)

// result preserves integer widths when checking fixture outputs.
type result struct {
	values []any
	err    error
}

type pairOf struct{ goImpl, cgoImpl any }

// parsedFixture rejects malformed fixture input instead of silently using a zero value.
func parsedFixture[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

func num(s string) float64     { return parsedFixture(strconv.ParseFloat(s, 64)) }
func integer(s string) int64   { return parsedFixture(strconv.ParseInt(s, 10, 64)) }
func unsigned(s string) uint64 { return parsedFixture(strconv.ParseUint(s, 10, 64)) }

func TestFixtureParsersRejectMalformedAndOutOfRangeInput(t *testing.T) {
	for _, tc := range []struct {
		name    string
		parse   func(string)
		invalid []string
	}{
		{"float", func(s string) { num(s) }, []string{"bad", "1e999"}},
		{"integer", func(s string) { integer(s) }, []string{"bad", "9223372036854775808"}},
		{"unsigned", func(s string) { unsigned(s) }, []string{"bad", "-1", "18446744073709551616"}},
	} {
		for _, input := range tc.invalid {
			t.Run(tc.name+"/"+input, func(t *testing.T) {
				defer func() {
					if recover() == nil {
						t.Error("malformed fixture input was accepted")
					}
				}()
				tc.parse(input)
			})
		}
	}
}

func u32(s string) uint32 {
	v := unsigned(s)
	if v > math.MaxUint32 {
		panic("fixture integer exceeds uint32")
	}
	return uint32(v)
}

func ints(fields []string) []int64 {
	out := make([]int64, len(fields))
	for i, f := range fields {
		out[i] = integer(f)
	}
	return out
}

func floats(fields []string) []float64 {
	out := make([]float64, len(fields))
	for i, f := range fields {
		out[i] = num(f)
	}
	return out
}

func values[T any](out []T, err error) result {
	r := result{values: make([]any, len(out)), err: err}
	for i, v := range out {
		r.values[i] = v
	}
	return r
}

var functions = map[string]pairOf{
	"cf_terms":        {expmath.CfTerms[float64], CfTerms},
	"convergents":     {expmath.Convergents, Convergents},
	"cf_value":        {expmath.CfValue[float64], CfValue},
	"best_rational":   {expmath.BestRational[float64], BestRational},
	"rational_within": {expmath.RationalWithin[float64], RationalWithin},
	"sqrt_cf":         {expmath.SqrtCf, SqrtCf},
	"pell":            {expmath.Pell, Pell},
	"pade":            {expmath.Pade[float64], Pade},
	"pade_eval":       {expmath.PadeEval[float64], PadeEval},
	"pslq":            {expmath.Pslq[float64], Pslq},
	"lll_reduce":      {expmath.LllReduce, LllReduce},
	"find_poly":       {expmath.FindPoly[float64], FindPoly},
	"identify_linear": {expmath.IdentifyLinear[float64], IdentifyLinear},
}

func invoke(f any, row []string) result {
	a := splitArgs(row[2])
	switch fn := f.(type) {
	case func(float64, []int64) (int, bool, error):
		out := make([]int64, int(integer(a[1])))
		n, done, err := fn(num(a[0]), out)
		flag := int64(0)
		if done {
			flag = 1
		}
		return values(append([]int64{int64(n), flag}, out[:n]...), err)
	case func([]int64, []int64, []int64) error:
		p, q := make([]int64, int(integer(a[0]))), make([]int64, int(integer(a[1])))
		err := fn(ints(a[2:]), p, q)
		return values(slices.Concat(p, q), err)
	case func([]int64) (float64, error):
		v, err := fn(ints(a))
		return values([]float64{v}, err)
	case func(float64, uint32) (int64, uint32, error):
		p, q, err := fn(num(a[0]), u32(a[1]))
		return result{[]any{p, q}, err}
	case func(float64, float64) (int64, uint32, error):
		p, q, err := fn(num(a[0]), num(a[1]))
		return result{[]any{p, q}, err}
	case func(uint64, []uint64) (uint64, int):
		out := make([]uint64, int(integer(a[1])))
		v, period := fn(unsigned(a[0]), out)
		return result{append([]any{v, period}, values(out[:min(period, len(out))], nil).values...), nil}
	case func(uint64) (uint64, uint64, error):
		x, y, err := fn(unsigned(a[0]))
		return values([]uint64{x, y}, err)
	case func([]float64, []float64, []float64, []float64) error:
		p, q := make([]float64, int(integer(a[0]))+1), make([]float64, int(integer(a[1]))+1)
		err := fn(floats(a[3:]), p, q, make([]float64, int(integer(a[2]))))
		return values(slices.Concat(p, q), err)
	case func([]float64, []float64, float64) (float64, error):
		n, m := int(integer(a[0])), int(integer(a[1]))
		v, err := fn(floats(a[2:3+n]), floats(a[3+n:4+n+m]), num(a[4+n+m]))
		return values([]float64{v}, err)
	default:
		return invokeRelation(f, row)
	}
}

func invokeRelation(f any, row []string) result {
	a := splitArgs(row[2])
	switch fn := f.(type) {
	case func([]float64, int64, uint32, []int64) (uint32, error):
		n := len(a) - 2
		if row[1] == "short_rel" {
			n--
		}
		out := make([]int64, n)
		_, err := fn(floats(a[2:]), integer(a[0]), u32(a[1]), out)
		return values(out, err)
	case func([]int64, int) (uint32, error):
		out := ints(a[1:])
		n, err := fn(out, int(integer(a[0])))
		return values(append([]int64{int64(n)}, out...), err)
	case func(float64, int64, uint32, []int64) error:
		out := make([]int64, int(integer(a[2]))+1)
		err := fn(num(a[3]), integer(a[0]), u32(a[1]), out)
		return values(out, err)
	case func(float64, []float64, int64, uint32, []int64) error:
		out := make([]int64, int(integer(a[2])))
		err := fn(num(a[3]), floats(a[4:]), integer(a[0]), u32(a[1]), out)
		return values(out, err)
	default:
		return result{err: fmt.Errorf("unsupported fixture shape %T", f)}
	}
}

func loadCases(tb testing.TB) *fixture.Table {
	tb.Helper()
	table, err := fixture.Read("../testdata/fixtures/cases.tsv")
	if err != nil {
		tb.Fatal(err)
	}
	return table
}

func splitArgs(field string) []string {
	if field == "-" {
		return nil
	}
	return strings.Split(field, ",")
}

// kindName gives "InvalidInput:<name>", "NoValue" or "" for an error.
func kindName(err error) string {
	var invalid *expmath.InvalidInputError
	switch {
	case err == nil:
		return ""
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.Is(err, expmath.ErrNoValue):
		return "NoValue"
	default:
		return "other:" + err.Error()
	}
}

// checkRow checks both implementations independently against the oracle, then
// compares their outputs with twice the fixture bound. Integers remain exact.
func checkRow(t *testing.T, row []string, a, b result) bool {
	t.Helper()
	if kindName(a.err) != kindName(b.err) || kindName(a.err) != strings.ReplaceAll(row[4], "-", "") {
		t.Fatalf("%s/%s: Go error %v, cgo error %v, want %s", row[0], row[1], a.err, b.err, row[4])
	}
	if a.err != nil {
		return false
	}
	i := int(integer(row[3]))
	if i >= len(a.values) || i >= len(b.values) {
		t.Fatalf("missing output: %v", row)
	}
	av, bv := a.values[i], b.values[i]
	if x, ok := av.(float64); ok {
		y, yIsFloat := bv.(float64)
		if !yIsFloat {
			t.Fatalf("output type mismatch: %v", row)
		}
		o, bound := num(row[5]), num(row[7])*0x1p-52*num(row[6])
		if !(math.Abs(x-o) <= bound && math.Abs(y-o) <= bound && math.Abs(x-y) <= 2*bound) {
			t.Errorf("%s/%s[%d]: Go %v cgo %v oracle %v bound %v", row[0], row[1], i, x, y, o, bound)
		}
		return math.Float64bits(x) == math.Float64bits(y)
	}
	if fmt.Sprint(av) != row[5] || fmt.Sprint(bv) != row[5] {
		t.Errorf("%s/%s[%d]: Go %v cgo %v oracle %s", row[0], row[1], i, av, bv, row[5])
	}
	return fmt.Sprint(av) == fmt.Sprint(bv)
}

func TestAgreementOnFixtureRows(t *testing.T) {
	table := loadCases(t)
	rows, sameBits := 0, 0
	seen := map[string]int{}
	for _, row := range table.Rows {
		pair, ok := functions[row[0]]
		if !ok {
			continue
		}
		rows++
		seen[row[0]]++
		if checkRow(t, row, invoke(pair.goImpl, row), invoke(pair.cgoImpl, row)) {
			sameBits++
		}
	}
	for name := range functions {
		if seen[name] == 0 {
			t.Errorf("no rows of %s", name)
		}
	}
	t.Logf("rows=%d equal-bits value rows=%d (error rows excluded)", rows, sameBits)
}

// TestInvalidInputType checks the error type and the input name for invalid input.
func TestInvalidInputType(t *testing.T) {
	_, _, err := CfTerms(math.NaN(), make([]int64, 4))
	var invalid *expmath.InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "x" || !errors.Is(err, expmath.ErrInvalidInput) {
		t.Fatalf("CfTerms(NaN): %v", err)
	}
	_, err = CfValue(nil)
	if !errors.As(err, &invalid) || invalid.Name != "terms" {
		t.Fatalf("CfValue(nil): %v", err)
	}
	_, _, err = BestRational(1e-10, 10)
	var none *expmath.NoValueError
	if !errors.As(err, &none) || !errors.Is(err, expmath.ErrNoValue) {
		t.Fatalf("BestRational(1e-10): %v", err)
	}
}

// TestConcurrentCalls runs 8 goroutines with different inputs: each gets its own outcome.
func TestConcurrentCalls(t *testing.T) {
	calls := []func() string{
		func() string { return fmt.Sprint(BestRational(math.Pi, 113)) },
		func() string { return fmt.Sprint(BestRational(1.5, 0)) },
		func() string { return fmt.Sprint(RationalWithin(0.75, 0.01)) },
		func() string { return fmt.Sprint(RationalWithin(1.5, -1)) },
		func() string { return fmt.Sprint(CfValue([]int64{3, 7, 15, 1})) },
		func() string { return fmt.Sprint(CfValue([]int64{1, 0})) },
		func() string { t := make([]int64, 8); n, d, err := CfTerms(math.E, t); return fmt.Sprint(n, d, err, t) },
		func() string {
			t := make([]int64, 8)
			n, d, err := CfTerms(math.Inf(1), t)
			return fmt.Sprint(n, d, err, t)
		},
	}
	want := make([]string, len(calls))
	for i, c := range calls {
		want[i] = c()
	}
	var wg sync.WaitGroup
	errs := make(chan string, len(calls))
	for i, c := range calls {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 500 {
				if got := c(); got != want[i] {
					errs <- fmt.Sprintf("goroutine %d: got %q, want %q", i, got, want[i])
					return
				}
			}
		}()
	}
	wg.Wait()
	close(errs)
	for e := range errs {
		t.Error(e)
	}
}

func firstGood(tb testing.TB, function string) []string {
	tb.Helper()
	for _, row := range loadCases(tb).Rows {
		if row[0] == function && row[4] == "-" {
			return row
		}
	}
	tb.Fatalf("no good row of %s", function)
	return nil
}

func bench(b *testing.B, function string, useCgo bool) {
	pair, args := functions[function], firstGood(b, function)
	f := pair.goImpl
	if useCgo {
		f = pair.cgoImpl
	}
	b.ResetTimer()
	for range b.N {
		if r := invoke(f, args); r.err != nil {
			b.Fatal(r.err)
		}
	}
}

func BenchmarkCfTermsGo(b *testing.B)  { bench(b, "cf_terms", false) }
func BenchmarkCfTermsCgo(b *testing.B) { bench(b, "cf_terms", true) }

// The C library has no farey_neighbors function: the Farey benchmarks run
// best_rational on its first good fixture row. These retained names do not
// measure FareyNeighbors; see docs/go.md.
func BenchmarkFareyNeighborsGo(b *testing.B)  { bench(b, "best_rational", false) }
func BenchmarkFareyNeighborsCgo(b *testing.B) { bench(b, "best_rational", true) }

// freshArgs builds the argument list of one fresh row.
func freshArgs(name string, cols []string) []string {
	args := []string{}
	for _, v := range cols {
		if v != "-" {
			args = append(args, v)
		}
	}
	switch name {
	case "convergents":
		size := strconv.Itoa(len(args))
		args = append([]string{size, size}, args...)
	case "pade":
		args = append([]string{strconv.FormatInt(integer(args[0])-1, 10), strconv.FormatInt(integer(args[1])-1, 10), "64"}, args[2:]...)
	case "pade_eval":
		args = append([]string{"1", "1"}, args...)
	case "pslq":
		args = append([]string{"1000", "1000"}, args...)
	case "find_poly":
		args = append([]string{"1000", "1000", "1"}, args...)
	case "identify_linear":
		args = append([]string{"1000", "1000", "2"}, args...)
	}
	return args
}

// checkFreshValues compares the output values with column O within the bound.
func checkFreshValues(t *testing.T, name string, values []any, fields []string) {
	t.Helper()
	want := strings.Split(fields[9], ",")
	if len(values) != len(want) {
		t.Fatalf("%s: output widths %d != %d", name, len(values), len(want))
	}
	bound := num(fields[11]) * 0x1p-52 * num(fields[10])
	for j, value := range values {
		if v, isFloat := value.(float64); isFloat {
			o := num(want[j])
			if !(math.Abs(v-o) <= bound) || bound == 0 && math.Float64bits(v) != math.Float64bits(o) {
				t.Errorf("%s[%d]: %v oracle %v bound %v", name, j, v, o, bound)
			}
		} else if fmt.Sprint(value) != want[j] {
			t.Errorf("%s[%d]: %v oracle %s", name, j, value, want[j])
		}
	}
}

// TestFreshPointsCgo checks each supported function against independent column O.
func TestFreshPointsCgo(t *testing.T) {
	text, err := os.ReadFile("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	seen := map[string]int{}
	for _, line := range strings.Split(string(text), "\n") {
		fields := strings.Split(line, "\t")
		if fields[0] != "f64" {
			continue
		}
		if len(fields) != 13 {
			t.Fatalf("bad fresh row: %s", line)
		}
		name := fields[1]
		pair, ok := functions[name]
		if !ok {
			continue
		}
		args := freshArgs(name, fields[2:9])
		got := invoke(pair.cgoImpl, []string{name, "fresh", strings.Join(args, ",")})
		if got.err != nil {
			t.Fatalf("%s: %v", name, got.err)
		}
		checkFreshValues(t, name, got.values, fields)
		seen[name]++
	}
	for name := range functions {
		if seen[name] < 3 {
			t.Errorf("fresh coverage %s: %d", name, seen[name])
		}
	}
	t.Logf("fresh cgo coverage: %d functions", len(seen))
}

// TestErrorDetailsAndReset checks C field/reason conversion and later success.
func TestErrorDetailsAndReset(t *testing.T) {
	for _, x := range []float64{math.NaN(), 0x1p-63} {
		_, _, err := CfTerms(x, make([]int64, 4))
		if math.IsNaN(x) {
			var invalid *expmath.InvalidInputError
			if !errors.As(err, &invalid) || !errors.Is(err, expmath.ErrInvalidInput) || invalid.Name != "x" || invalid.Reason != "must be finite" || err.Error() != "invalid input x: must be finite" {
				t.Fatalf("C invalid detail: %v", err)
			}
		} else {
			var none *expmath.NoValueError
			if !errors.As(err, &none) || !errors.Is(err, expmath.ErrNoValue) || none.Reason != "x is outside the range 2^-62 <= |x| < 2^62" || err.Error() != "no value: "+none.Reason {
				t.Fatalf("C no-value detail: %v", err)
			}
		}
		terms := make([]int64, 4)
		n, done, err := CfTerms(1.5, terms)
		if err != nil || !done || n != 2 || terms[0] != 1 || terms[1] != 2 {
			t.Fatalf("C success after error: %v %v %v %v", n, done, terms, err)
		}
	}
}
