package expmath

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"ricemath.com/expmath/internal/fixture"
)

// constantRowsOf returns the rows of one function of a fixture table.
func constantRowsOf(t *testing.T, file, function string) [][]string {
	t.Helper()
	table, err := fixture.Read("testdata/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, row := range table.Rows {
		if row[0] == function {
			rows = append(rows, row)
		}
	}
	if len(rows) == 0 {
		t.Fatalf("no rows of %s in %s", function, file)
	}
	return rows
}

func TestConstantDDFixture(t *testing.T) {
	for _, file := range []string{"cases.tsv", "cases_f32.tsv"} {
		rows := constantRowsOf(t, file, "constant_dd")
		if len(rows) != 2*len(constantRows) {
			t.Fatalf("%s: %d rows", file, len(rows))
		}
		for _, row := range rows {
			index, err := strconv.Atoi(row[2])
			if err != nil {
				t.Fatal(err)
			}
			want, _, err := fixture.Float(row[5])
			if err != nil {
				t.Fatal(err)
			}
			hi, lo, err := ConstantDD(ConstantKind(index))
			if err != nil {
				t.Fatal(err)
			}
			got := choose(row[3] == "0", hi, lo)
			if math.Float64bits(got) != math.Float64bits(want) {
				t.Errorf("%s %s[%s]: got %v, want %v", file, row[1], row[3], got, want)
			}
		}
	}
}

func TestConstantFixture(t *testing.T) {
	for _, row := range constantRowsOf(t, "cases.tsv", "constant") {
		index, err := strconv.Atoi(row[2])
		if err != nil {
			t.Fatal(err)
		}
		want, _, err := fixture.Float(row[5])
		if err != nil {
			t.Fatal(err)
		}
		got, err := Constant[float64](ConstantKind(index))
		if err != nil || math.Float64bits(got) != math.Float64bits(want) {
			t.Errorf("f64 %s: got %v, want %v, %v", row[1], got, want, err)
		}
	}
	for _, row := range constantRowsOf(t, "cases_f32.tsv", "constant") {
		index, err := strconv.Atoi(row[2])
		if err != nil {
			t.Fatal(err)
		}
		want, _, err := fixture.Float(row[5])
		if err != nil {
			t.Fatal(err)
		}
		got, err := Constant[float32](ConstantKind(index))
		if err != nil || math.Float64bits(float64(got)) != math.Float64bits(want) {
			t.Errorf("f32 %s: got %v, want %v, %v", row[1], got, want, err)
		}
	}
}

func TestConstantInvalid(t *testing.T) {
	for _, c := range []ConstantKind{-1, 12} {
		if _, _, err := ConstantDD(c); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("ConstantDD(%d): %v", c, err)
		}
		if _, err := Constant[float64](c); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("Constant(%d): %v", c, err)
		}
	}
	hi, lo, err := ConstantDD(Pi)
	if err != nil || hi != math.Pi || math.Abs(lo) > math.Abs(hi)*0x1p-53 {
		t.Errorf("Pi pair: %v %v %v", hi, lo, err)
	}
}
