Plan: wrap 5 header functions (cf_terms, convergents, cf_value, best_rational, rational_within) in go/cgo.
Header has no farey C function, so the Farey benchmarks use best_rational (flag in final answer).
Test is table-driven over cases.tsv. Static lib built OK with cargo.
