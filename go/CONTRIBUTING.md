# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from spec/ in the repository.
A change starts there. Then the Go code follows.

## Test

- Run `go test ./...` in go/.
- Run `tools/gate.sh` in the repository root for everything. A good run ends with `GATE GREEN`.

## Format and lint

The gate runs gofumpt, goimports, `go vet`, staticcheck and golangci-lint.
The file .golangci.yml in this folder holds the lint settings.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures in the repository. The gate checks this.
Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-expmath/issues.
