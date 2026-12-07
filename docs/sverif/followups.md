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

STATUS 2026-12-07 (RECHECK 2): criteria 1-3 done in tests/sverif.rs; D2.14, D2.15, D2.19, D4.21 are yes in docs/sverif/report.md.

PROPOSED FOLLOW-UP: SVERIF-FIX-R2-2-FRESH-BINDING-POINTS
TITLE: Add fresh wasm, Go and Python binding points from fresh_points.tsv
SIZE: m
TEXT: Replay the f64 rows of tests/sverif/generated/fresh_points.tsv through wasm/tests/replay.mjs, go/ (pure Go) and python/tests/, and mark D5.5-D5.12 yes or SKIPPED in docs/sverif/report.md. These files are outside the scope of SVERIF-FIX-R2-1, so D5.5-D5.12 stay SKIPPED there.
CRITERIA:
1. Given the fresh f64 rows, when each binding evaluates them, then every result equals column O to the row bound (one test per binding).
