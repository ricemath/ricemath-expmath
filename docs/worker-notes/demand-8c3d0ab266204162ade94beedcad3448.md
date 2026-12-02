Plan: wrap 5 header functions (cf_terms, convergents, cf_value, best_rational, rational_within) in go/cgo.
Header has no farey C function, so the Farey benchmarks use best_rational (flag in final answer).
Test is table-driven over cases.tsv. Static lib built OK with cargo.
- 2026-12-02T22:58:28Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-8c3d0ab266204162ade94beedcad3448.md, go/cgo/doc.go, go/cgo/expmathcgo.go, go/cgo/expmathcgo_test.go.
