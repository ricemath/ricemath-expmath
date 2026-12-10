# Install expmath

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/expmath@latest
```

For a fixed version, use `go get ricemath.com/expmath@v0.1.1`.

Import the package:

```go
import "ricemath.com/expmath"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/expmath"
)

func main() {
	fmt.Println(expmath.Version)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the go/ folder of the repository. Go reads this from 1.25.

## Offline builds

Run `go mod vendor` in your module while you are online.
Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-expmath
cd ricemath-expmath/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder cgo holds an optional cgo package. It needs a C compiler and the Rust static library.
Build it with the tag `ricemath_capi`: `go test -tags ricemath_capi ./cgo/...`.
