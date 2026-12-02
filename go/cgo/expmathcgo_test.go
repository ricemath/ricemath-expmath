//go:build cgo

package expmathcgo

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	expmath "github.com/ricemath/ricemath-expmath-rust/go"
	"github.com/ricemath/ricemath-expmath-rust/go/internal/fixture"
)

// result is the outcome of one call: integer outputs, a float output and the error.
type result struct {
	ints []int64
	f    float64
	err  error
}

// impl is one implementation of a function on the argument text of a fixture row.
type impl func(args []string) result

type pairOf struct{ goImpl, cgoImpl impl }

func num(s string) float64 {
	v, _ := strconv.ParseFloat(s, 64)
	return v
}

func ints(fields []string) []int64 {
	out := make([]int64, 0, len(fields))
	for _, f := range fields {
		v, _ := strconv.ParseInt(f, 10, 64)
		out = append(out, v)
	}
	return out
}

func list(args []string, from int) []int64 {
	if len(args) <= from {
		return nil
	}
	return ints(args[from:])
}

func fraction(p int64, q uint32, err error) result {
	return result{ints: []int64{p, int64(q)}, err: err}
}

func termsOut(n int, done bool, terms []int64, err error) result {
	flag := int64(0)
	if done {
		flag = 1
	}
	return result{ints: append([]int64{int64(n), flag}, terms[:n]...), err: err}
}

func convOut(p, q []int64, err error) result {
	return result{ints: append(append([]int64{}, p...), q...), err: err}
}

func maxDen(s string) uint32 { return uint32(num(s)) }

var functions = map[string]pairOf{
	"cf_terms": {
		func(a []string) result {
			t := make([]int64, int(num(a[1])))
			n, d, err := expmath.CfTerms(num(a[0]), t)
			return termsOut(n, d, t, err)
		},
		func(a []string) result {
			t := make([]int64, int(num(a[1])))
			n, d, err := CfTerms(num(a[0]), t)
			return termsOut(n, d, t, err)
		},
	},
	"convergents": {
		func(a []string) result {
			p, q := make([]int64, int(num(a[0]))), make([]int64, int(num(a[1])))
			err := expmath.Convergents(list(a, 2), p, q)
			return convOut(p, q, err)
		},
		func(a []string) result {
			p, q := make([]int64, int(num(a[0]))), make([]int64, int(num(a[1])))
			err := Convergents(list(a, 2), p, q)
			return convOut(p, q, err)
		},
	},
	"cf_value": {
		func(a []string) result {
			v, err := expmath.CfValue[float64](list(a, 0))
			return result{f: v, err: err}
		},
		func(a []string) result {
			v, err := CfValue(list(a, 0))
			return result{f: v, err: err}
		},
	},
	"best_rational": {
		func(a []string) result { return fraction(expmath.BestRational(num(a[0]), maxDen(a[1]))) },
		func(a []string) result { return fraction(BestRational(num(a[0]), maxDen(a[1]))) },
	},
	"rational_within": {
		func(a []string) result { return fraction(expmath.RationalWithin(num(a[0]), num(a[1]))) },
		func(a []string) result { return fraction(RationalWithin(num(a[0]), num(a[1]))) },
	},
}

func loadCases(tb testing.TB) *fixture.Table {
	tb.Helper()
	table, err := fixture.Read("../../tests/fixtures/cases.tsv")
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

func equalInts(a, b []int64) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

// TestAgreementOnFixtureRows runs each case of cases.tsv with pure Go and cgo.
// Integer outputs must be equal. A float output must be within k*eps*scale of
// the oracle and the two values within 2*k*eps*scale of each other.
func TestAgreementOnFixtureRows(t *testing.T) {
	table := loadCases(t)
	done := map[string]bool{}
	rows, sameBits := 0, 0
	seen := map[string]int{}
	for _, row := range table.Rows {
		pair, ok := functions[row[0]]
		if !ok {
			continue
		}
		rows++
		seen[row[0]]++
		key := row[0] + "\t" + row[1]
		args := splitArgs(row[2])
		goRes, cgoRes := pair.goImpl(args), pair.cgoImpl(args)
		if done[key] {
			goto value
		}
		done[key] = true
		if kindName(goRes.err) != kindName(cgoRes.err) || (row[4] != "-" && kindName(cgoRes.err) != row[4]) {
			t.Errorf("%s: error go %v, cgo %v, fixture %q", key, goRes.err, cgoRes.err, row[4])
		}
		if goRes.err == nil && !equalInts(goRes.ints, cgoRes.ints) {
			t.Errorf("%s: go %v, cgo %v", key, goRes.ints, cgoRes.ints)
		}
	value:
		if row[4] != "-" || row[0] != "cf_value" {
			sameBits++
			continue
		}
		o, scale, k := num(row[5]), num(row[6]), num(row[7])
		unit := 0x1p-52 * scale
		if d := math.Abs(cgoRes.f - o); d > k*unit {
			t.Errorf("%s: cgo %v, oracle %v, bound %v", key, cgoRes.f, o, k*unit)
		}
		if d := math.Abs(goRes.f - cgoRes.f); d > 2*k*unit {
			t.Errorf("%s: go %v, cgo %v, bound %v", key, goRes.f, cgoRes.f, 2*k*unit)
		}
		if math.Float64bits(goRes.f) == math.Float64bits(cgoRes.f) {
			sameBits++
		}
	}
	for name := range functions {
		if seen[name] == 0 {
			t.Errorf("no rows of %s", name)
		}
	}
	t.Logf("rows=%d equal-bits rows=%d", rows, sameBits)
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
			return splitArgs(row[2])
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
		if r := f(args); r.err != nil {
			b.Fatal(r.err)
		}
	}
}

func BenchmarkCfTermsGo(b *testing.B)  { bench(b, "cf_terms", false) }
func BenchmarkCfTermsCgo(b *testing.B) { bench(b, "cf_terms", true) }

// The C library has no farey_neighbors function: the Farey benchmarks run
// best_rational, the nearest fraction with a bounded denominator, which
// walks the same Farey sequence.
func BenchmarkFareyNeighborsGo(b *testing.B)  { bench(b, "best_rational", false) }
func BenchmarkFareyNeighborsCgo(b *testing.B) { bench(b, "best_rational", true) }
