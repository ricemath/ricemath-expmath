I will inspect the merged Ada Pade port against the Rust API and repository rules.
I will add or correct focused Ada tests before any needed implementation changes.
I will keep the task within the Ada port scope and run the declared gate.
The existing port has all five functions and 524-row replay per precision; I am checking missing Rust properties and running the baseline gate and Ada build.
- 2026-12-15T07:27:57Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, README.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-dfc5a23d80014aaf93d8de7f198fdf18.md, go/README.md, python/README.md, spec/batch.yaml.
Baseline Ada AUnit passed all 23 tests. Added Rust property and validation ports for Pade and series, including both precisions, shifted slices, overflow, and unused tails; compiling them now.
The new type-agreement test exposed an Ada operator visibility error in the test; explicit scalar conversions fix it. Formatting and focused rebuild are in progress; the full gate has passed Rust default-mode tests.
Strict Ada compilation now passes after shortening one test comment. Added explicit units and errors to each series API comment; running the expanded AUnit suite and format check.
Expanded AUnit passes all 30 tests, including 524 fixture rows per precision and seven new property/check tests. Format and subprogram-length checks pass; the full gate has reached the binding checks.
Timed AUnit completes in 0.13 seconds. The change adds 247 Ada lines, creates no Ada files, and keeps each new subprogram below 80 lines; Go lint passed in the full gate.
The full gate passed Go race tests and benchmarks and is now cross-building the Go port; no functional Ada defects were found by the added tests.
Go cross-builds passed. The gate reached Ada strict build, formatting, SPARK proof, and AUnit; gnatcheck is unavailable and is explicitly skipped by the declared gate.
Ada gate passed strict build, format, all 16 SPARK checks, all 30 AUnit tests, and gate regressions. The full gate stopped at a Perl command naming a missing file; checking replacement paths before correcting the gate.
The Perl failure was caused by the worker find wrapper inserting truncated-output text into a NUL-delimited filename stream, not a missing repository file. Rerunning the unchanged gate with the worker shim directory removed from PATH.
The unchanged gate rerun is passing cached Rust checks with native tool output; no repository gate changes were needed for the wrapper failure.
Native-tool rerun passed Ada again and passed all Perl syntax/POD files, confirming the previous failure was wrapper output corruption; remaining bindings are running.
Perl lint and formatting passed with native tools; Perl tests are running. The Ada code and tests are complete, with no additional source changes needed.
All 4,209 Perl tests passed. The gate is checking the standalone Perl distribution before moving to later bindings.
Standalone Perl tests and WebAssembly replay passed, including 3,887 equal-bit rows. The gate has reached Python and the remaining bindings.
Python ctypes tests passed (204 passed, 3 skipped); pyo3 lint and unit tests passed, and its extension build is running. Ada changes remain within the 400-line added-change limit.
Python wheel installation tests passed; MATLAB generated-file, lint, and Octave tests are passing. Waiting for the final spreadsheet and packaging gate steps.
MATLAB replay and all 21 Excel tests passed; the gate reached Windows XLL checks. Final diff remains limited to Ada tests/API comments and this required worker note.
XLL cross-build and lint passed, but Wine failed because /run/user/1000 is read-only. Rerunning the unchanged gate with XDG_RUNTIME_DIR under target/ and native tools, preserving all checks.
The gate rerun with a writable Wine runtime directory has passed cached Rust checks and is repeating the Go/binding checks. Repository source and gate checks remain unchanged.
The final gate rerun passed Rust, Go, Ada, and C again and is repeating Perl checks; no new test failures or source changes occurred.
Final rerun passed all 4,209 repository Perl tests; standalone distribution checks are running. Elapsed time is about 18 minutes, leaving ample time for the remaining gate steps.
Standalone Perl and WebAssembly passed again, and ctypes Python tests passed. Waiting for the final gate to return through cached Python, MATLAB, Excel, and XLL checks.
Installed-wheel tests passed again; MATLAB checks are passing. No further code changes have been made while the required full gate runs.
MATLAB and Excel passed in the final rerun; XLL cross-build passed and its lint/harness steps are running with the writable runtime directory.
Wine still uses /run/user/1000 despite XDG_RUNTIME_DIR. The full gate again passed every earlier stage; checking Wine command resolution and temporary-directory overrides before the final run.
Direct Wine harness retries with XDG_RUNTIME_DIR removed and TMPDIR redirected still hit the read-only runtime path. Checking the installed native Wine launcher to isolate the environment issue without changing gate checks.
Final: completed Ada Pade Rust property/error-test ports and per-function series API comments. All 30 AUnit tests pass in 0.13 s, including 524 rows per precision; strict build, formatting, 16 SPARK checks, and Ada gate regressions pass. gnatcheck is unavailable. Full gate passes through XLL build/lint but cannot run the Wine harness: wineserver cannot create /run/user/1000/wine/server-802-174518c on the read-only filesystem, even with native launcher and runtime/temp overrides. No gate checks were changed or skipped to hide this environment failure; remaining validation is the Wine harness and subsequent gate steps on a writable runtime environment.
