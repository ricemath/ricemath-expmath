KEY_TAIL: SVERIF-FIX-R2-1-FRESH-ORACLE-ROUTES
TITLE: Rerun fresh oracle routes and close the skipped statements
SIZE: m
DEPENDS_ON: none
TEXT:
F2. Ignored tests it turns on: none. Re-run tools/sverif/fresh_points.py where mpmath, numpy and scipy are importable under `python3 -I`, add the fresh mpmath.pslq cross-check for find_poly and identify_linear, a fresh high-precision hi/lo constant check, and the fresh wasm, Go and Python binding points; mark each statement yes or SKIPPED with the reason in docs/sverif/report.md. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given find_poly and identify_linear fresh inputs, when mpmath.pslq runs on the same inputs, then the relations agree with the crate results (tests/sverif.rs).
2. Given the 12 constants in both precisions, when hi and lo are compared with a 60-digit reference, then each pair agrees to the stated bound (tests/sverif.rs).
3. Given a box where the oracle modules import, when the generator runs, then fresh_points.tsv is regenerated and the sverif tests pass in under 5 seconds each (tests/sverif.rs).
