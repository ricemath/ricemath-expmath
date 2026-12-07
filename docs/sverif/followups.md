KEY_TAIL: SVERIF-FIX-R3-1-FRESH-BINDING-POINTS
TITLE: Replay fresh f64 points through the wasm, Go and Python bindings
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (binding part, formerly F4 for wasm, Go and Python); statements D5.5-D5.12. Ignored tests it turns on: none. Replay the f64 rows of tests/sverif/generated/fresh_points.tsv through the wasm replay script, the pure Go tests and the Python tests, and mark D5.5-D5.12 yes or SKIPPED with the reason in docs/sverif/report.md.
Files it may change: wasm/tests/replay.mjs, go/expmath_fresh_test.go, python/tests/test_fresh_points.py, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh f64 rows, when the wasm replay evaluates them, then every result equals column O to the row bound (wasm/tests/replay.mjs).
2. Given the fresh f64 rows, when the pure Go test evaluates them, then every result equals column O to the row bound (go/expmath_fresh_test.go).
3. Given the fresh f64 rows, when the Python test evaluates them, then every result equals column O to the row bound (python/tests/test_fresh_points.py).
4. Given the head, when docs/sverif/report.md is read, then D5.5-D5.12 are yes or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-2-FLOAT-POSITION-MATRIX
TITLE: Add the float input position matrix for every float function
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (matrix part); statements D3.1, D3.2. Ignored tests it turns on: none. For each float input position of cf_terms, best_rational, rational_within, pade, pade_eval, pslq, find_poly, identify_linear and the series functions, substitute zero of both signs, a negative finite value, NaN, both infinities, the smallest subnormal and the largest finite value, in f32 and f64, and check the documented result without panic; add paired f32/f64 inputs where f32 overflows and f64 resolves.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each float input position and each special value, when the function runs in f32 and f64, then it returns the documented InvalidInput, NoValue or a finite result and does not panic (tests/sverif.rs).
2. Given paired inputs where the f32 intermediate overflows, when both precisions run, then f32 gives NoValue and f64 gives the documented value (tests/sverif.rs).
3. Given the head, when `cargo test --offline --test sverif` runs, then each new test passes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-3-PINNED-ORACLE-ROUTE-MAP
TITLE: Regenerate fresh points with the pinned oracle and map the routes
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (oracle and route part); statements D7.3, D7.7. Ignored tests it turns on: none. Rerun tools/sverif/fresh_points.py under the pinned oracle (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) and record the versions in the TSV; write the per-function O/X/P route map with each unavailable X route named; run the gate with run-local temporary and cache folders and record its exit code and last line.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the pinned oracle, when the generator runs, then fresh_points.tsv records mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 and the sverif tests pass (tests/sverif.rs).
2. Given every spec function, when the route map is read, then O, X where available and P each name an asserting test and every unavailable X route is named (docs/sverif/report.md).
3. Given run-local temporary and cache folders, when tools/gate.sh runs, then it exits 0, its last line is GATE GREEN, and D7.7 is yes.
