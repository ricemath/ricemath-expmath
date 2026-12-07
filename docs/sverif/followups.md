KEY_TAIL: SVERIF-FIX-R4-1-WASM-STATUS-ERRORS
TITLE: Check the wasm status codes, ExpmathError fields and error-state reset
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (wasm binding part); statements D5.6 and the wasm part of D5.12. Ignored tests it turns on: none. Add wasm tests that provoke safe InvalidInput, NoValue and BAD_CALL results through the public exports, decode each status (OK=0, INVALID_INPUT=1, NO_VALUE=2, NULL_POINTER=3, PANIC=4, UNKNOWN_ERROR=5, BAD_CALL=100) against wasm/js/expmath.d.ts, inspect ExpmathError status, code, input and reason, and run a success call after a failure. Mark D5.6 and the wasm part of D5.12 yes or SKIPPED with the reason in docs/sverif/report.md.
Files it may change: wasm/tests/replay.mjs, wasm/tests/check-types.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a safe invalid call and a safe no-value call, when the wasm module runs them, then ExpmathError carries status 1 or 2 with its code, input and reason (wasm/tests/replay.mjs).
2. Given a malformed dispatch, when the wasm call runs, then the status is BAD_CALL=100 (wasm/tests/replay.mjs).
3. Given a failed call followed by a valid call, when both run, then the second call succeeds with no previous error state (wasm/tests/replay.mjs).
4. Given the head, when docs/sverif/report.md is read, then D5.6 is yes or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-2-GO-ERRORS-AND-CGO-REPLAY
TITLE: Check the Go error types and replay fresh points through go/cgo
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (Go binding part); statements D5.8, D5.9 and the Go part of D5.12. Ignored tests it turns on: none. Add pure Go tests that check InvalidInputError Name and Reason, NoValueError Reason, Error text, errors.Is against ErrInvalidInput and ErrNoValue, and errors.As on public calls; replay the fresh f64 rows of tests/sverif/generated/fresh_points.tsv for the 13 declared go/cgo functions and map C InvalidInput and NoValue to the Go error categories; run a success call after a failure. Mark D5.8, D5.9 and the Go part of D5.12 yes or SKIPPED with the reason in docs/sverif/report.md.
Files it may change: go/expmath_fresh_test.go, go/cgo/expmathcgo_test.go, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given safe invalid and no-value public calls, when pure Go runs them, then errors.Is and errors.As give the documented error type with Name and Reason (go/expmath_fresh_test.go).
2. Given the fresh f64 rows of the 13 cgo functions, when go/cgo evaluates them, then every result equals column O to the row bound (go/cgo/expmathcgo_test.go).
3. Given a cgo invalid call, when it runs, then the Go error keeps the C field and reason (go/cgo/expmathcgo_test.go).
4. Given the head, when docs/sverif/report.md is read, then D5.8 and D5.9 are yes or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-3-PYTHON-ERROR-CONTRACT
TITLE: Check the Python ExpmathError and LibraryNotFoundError contract
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (Python binding part); statements D5.11 and the Python part of D5.12. Ignored tests it turns on: none. Add Python tests that run safe invalid and no-value public calls and inspect the ExpmathError classification, parameter and reason, load the native library from an isolated missing path and expect LibraryNotFoundError, and run a success call after a failure. Mark D5.11 and the Python part of D5.12 yes or SKIPPED with the reason in docs/sverif/report.md.
Files it may change: python/tests/test_fresh_points.py, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a safe invalid call and a safe no-value call, when Python runs them, then ExpmathError keeps the C classification, parameter and reason (python/tests/test_fresh_points.py).
2. Given a missing native library path, when the loader runs, then it raises LibraryNotFoundError (python/tests/test_fresh_points.py).
3. Given a failed call followed by a valid call, when both run, then the second call succeeds (python/tests/test_fresh_points.py).
4. Given the head, when docs/sverif/report.md is read, then D5.11 is yes or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-4-C-TYPES-AND-ERROR-RESET
TITLE: Check the C header types, constants and error-state reset
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (C part of D5.12); statement D5.12. Ignored tests it turns on: none. Add C replay tests that assert the status constants, the version values and the result structure sizes and integer widths of the C header, and run a success call after a failed call with separate outputs. Mark D5.12 yes when rows R4-1 to R4-3 and this row have covered every binding, else SKIPPED with the reason, in docs/sverif/report.md.
Files it may change: capi/tests/replay.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C header, when the replay test runs, then every status constant and the version values equal their declaration (capi/tests/replay.rs).
2. Given the C result structures, when their sizes and field widths are checked, then they match the declared integer widths (capi/tests/replay.rs).
3. Given a failed C call followed by a valid call with separate outputs, when both run, then the second call succeeds with no previous error state (capi/tests/replay.rs).
4. Given the head, when docs/sverif/report.md is read, then D5.12 is yes or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-5-MATLAB-PKG-RUN-LOCAL-TMPDIR
TITLE: Let the MATLAB package test pass with a run-local TMPDIR
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (gate part); statement D7.7. Ignored tests it turns on: none. With TMPDIR="$PWD/target/sverif-tmp" the gate exits 1 at matlab/tests/test_pkg.m: build_pkg>external_directory asserts that the package output is outside the checkout, and the output folder comes from the temporary folder, which is inside the checkout. Make test_pkg.m give build_pkg an output folder outside the checkout (or make the check accept the ignored target/ folder), keep the assertion for every other folder of the checkout, run the gate in the D7.7 form and mark D7.7 yes or no with the exit code and last line in docs/sverif/report.md.
Files it may change: matlab/tests/test_pkg.m, matlab/pkg/build_pkg.m, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given TMPDIR inside target/ of the checkout, when matlab/tests/test_pkg.m runs, then it passes 1 of 1 (matlab/tests/test_pkg.m).
2. Given an output folder in a tracked folder of the checkout, when build_pkg runs, then it still fails with `package output must be outside the checkout` (matlab/tests/test_pkg.m).
3. Given run-local temporary and cache folders, when tools/gate.sh runs, then it exits 0, its last line is GATE GREEN, and D7.7 is yes (docs/sverif/report.md).
