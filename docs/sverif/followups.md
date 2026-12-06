KEY_TAIL: SVERIF-FIX-1-CF-ROUND-TRIP
TITLE: Restore the specified exact continued-fraction round trip
SIZE: m
DEPENDS_ON: none
TEXT:
F1. Enable tests/sverif.rs::dyadic_round_trips. Allowed files: src/contfrac.rs, tests/contfrac.rs, tests/sverif.rs, spec/contfrac.yaml. Preserve exact integer expansion, no allocation and the documented numerical bounds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given signed exact dyadics, when full expansion is reconstructed, then identical f64 bits return (tests/sverif.rs::dyadic_round_trips).
2. Given both float types and existing fixtures, when CF replay runs, then integer outputs and route tolerances pass (tests/contfrac.rs).
KEY_TAIL: SVERIF-FIX-2-AUDIT-ROUTES
TITLE: Complete the independent numerical and binding audit routes
SIZE: m
DEPENDS_ON: none
TEXT:
F2, F4. Ignored tests enabled: none. Allowed files: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/, capi/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, wasm/tests/. Limits: tests only. Keep each test under one minute, use no whole-board reads and make no Petri change. Gate execution also needs an environment in which Wine can create its runtime socket directory; no service or system-path edit is authorized by this tests-only row. Retain provenance restrictions; report unavailable routes explicitly. Cover the fourteen C extensions named in F4, their InvalidInput/NoValue details, both declared precisions, and fresh main/edge points.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all 29 functions, when independent O/X/P cases and range-end matrices run, then each available route is asserted and missing routes are named (tests/sverif.rs).
2. Given the fourteen C extensions, when fixture replay runs, then results and error details match independent references for both aliases (capi/tests/replay.rs).
3. Given present binding contracts, when fresh points and success-after-error calls run, then values, widths and stateless errors agree (existing binding replay test files).
KEY_TAIL: SVERIF-FIX-3-DOC-CONTRACTS
TITLE: State the complete public documentation contracts
SIZE: m
DEPENDS_ON: none
TEXT:
F3. Ignored tests enabled: none. Allowed files: src/ documentation comments only, PLAN.md, tests/doc_examples.rs, tests/fn_docs.rs. State dimensionless units, numeric ranges and caller-type computation; correct stale exclusions and the root-reexport claim, add Float/Error examples and remove the duplicate Hermite Usage paragraph without changing implementation.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public item, when docs and doctests run, then units/range/computation rule and a working example are present (tests/fn_docs.rs, tests/doc_examples.rs).
2. Given implemented matrix APIs and bindings, when PLAN scope is compared, then present surfaces are acknowledged and deferred work is distinguished (tests/doc_examples.rs).
