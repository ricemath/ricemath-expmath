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

type out struct { integer string; value float64 }
func fl[T Float](v T) out {return out{value:float64(v)}}
func integer(v int64) out {return out{integer:strconv.FormatInt(v,10)}}
type report struct {rows,errorRows,xRows int;worst float64}
type replayCase struct {function,label string;args []string;index int;expected,oracle string;scale,k float64;x *float64}
func number(s string) float64 {v,ok,e:=fixture.Float(s);if e!=nil || !ok {return math.NaN()};return v}
func (c replayCase) arg(i int) float64 {if i<0 || i>=len(c.args) {return math.NaN()};return number(c.args[i])}
func (c replayCase) int(i int) int64 {if i<0 || i>=len(c.args) {return 0};v,_:=strconv.ParseInt(c.args[i],10,64);return v}
func (c replayCase) ints(from,to int) []int64 {v:=make([]int64,to-from);for i:=range v {v[i]=c.int(from+i)};return v}

// cases selects the types
