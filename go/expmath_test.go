package expmath

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-expmath-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
}

func TestModule(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-expmath-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration or dependency")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "x", Reason: "must be finite"}
	missing := &NoValueError{Reason: "no relation"}
	for _, tc := range []struct {
		err        error
		own, other error
		text       string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input x: must be finite"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: no relation"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("unrelated")) {
			t.Fatal("incorrect sentinel match")
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %s", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotMissing *NoValueError
	if !errors.As(fmt.Errorf("context: %w", missing), &gotMissing) || *gotMissing != *missing {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtures(t *testing.T) {
	columns := strings.Fields("function case args index error o scale k x")
	for _, tc := range []struct {
		name string
		rows int
	}{{"cases.tsv", 1235}, {"cases_f32.tsv", 1103}} {
		table, err := fixture.Read("../tests/fixtures/" + tc.name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: %d rows, columns %v", tc.name, len(table.Rows), table.Columns)
		}
		for i, name := range columns {
			if table.Col(name) != i {
				t.Fatalf("column %s", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment only\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("missing file accepted")
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n# comment\n1\t\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][1] != "" {
		t.Fatalf("empty field or comment: %v", err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field string
		want  float64
	}{{"1.25", 1.25}, {"inf", math.Inf(1)}, {"-inf", math.Inf(-1)}, {"nan", math.NaN()}} {
		got, ok, err := fixture.Float(tc.field)
		if err != nil || !ok || !(math.IsNaN(got) && math.IsNaN(tc.want) || math.Float64bits(got) == math.Float64bits(tc.want)) {
			t.Fatalf("Float(%q): %v %v %v", tc.field, got, ok, err)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing float")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid float accepted")
	}
	values, err := fixture.Floats("1,2,-3", ",")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2, -3}) {
		t.Fatalf("list: %v %v", values, err)
	}
	if values, err = fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1,bad", "1,-"} {
		if _, err = fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted list %q", field)
		}
	}
}
