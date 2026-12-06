I will fix the author post-check findings in the SVERIF fresh-point generator.
I will preserve the verification scope, generated values, and protected project files.
I will validate the generator, focused Rust tests, and the configured project gate.
Reproduced all 14 reported diagnostics; replaced object callbacks with Callable and reused the oracle mpmath import; simplified iteration and matrix copies.
Pyright, Refurb and Ruff pass; regeneration produced identical TSV data. Active SVERIF tests pass and the ignored F1 witness fails as documented. Full gate is running.
Gate passed Rust default/no_std tests, documentation, lint checks and Go validation; remaining language binding checks continue. No generated-data change was needed.
Gate stopped at Perl because the environment find wrapper truncated NUL-delimited paths. Rerunning the unchanged gate with a shell function invoking system find.
The gate rerun again passes Rust and Go checks; waiting for the remaining binding checks with system find preserving filenames.
System find resolved the gate interruption; C checks and Perl lint/format checks pass, and Perl tests are now running.
Perl tests (4080), WebAssembly replay (3887 rows), and Python tests (146) pass. Gate is checking MATLAB and Excel bindings.
MATLAB package test rejects TMPDIR inside the checkout. Rerunning gate with task-specific external temporary directory and the same local cache; project files remain unchanged.
Final gate rerun uses an external task-specific temporary directory to satisfy the MATLAB package contract; Rust and Go checks pass again.
Final rerun has passed Perl lint and formatting; Perl replay tests are running before the remaining MATLAB and Excel checks.
MATLAB package test now passes with the external task-specific TMPDIR; final replay and Excel/XLL checks remain.
MATLAB tests and replay pass, as do all 20 Excel Node tests; XLL cross-build passed and XLL lint/harness validation is running.
Gate reached final Wine harness after XLL build and lint passed, then Wine could not write its runtime socket directory. Testing a task-specific writable XDG_RUNTIME_DIR.
Complete: all 14 post-check findings fixed; Pyright, Refurb, Ruff and active SVERIF tests pass; regeneration is identical and ignored F1 fails as documented. Full gate passes through XLL lint but final Wine harness is blocked by a read-only runtime directory, including with XDG_RUNTIME_DIR overridden. No protected project files changed.
