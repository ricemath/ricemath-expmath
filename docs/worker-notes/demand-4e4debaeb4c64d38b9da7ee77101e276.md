Read the plan, provenance rules and Ada scaffold before changing code.
Add failing Ada fixture-reader and float-helper tests, then implement the scoped helpers.
Keep changes in ada/ plus this required worker note; preserve fixture data.
Run focused Ada tests and the declared project gate, and record any blockers.

Read the scaffold and replay rules. The locked libm source is not approved in PROVENANCE.md; only ada/ is writable for this row. Implement the independent reader and replay work before recording the source-approval blocker.

Added the reader tests first and observed the missing-body failure. Implemented table parsing, numeric special values and replay comparisons; compiling and testing their edge cases now.

Reader tests pass. A proposed route-X rejection assertion was invalid by the triangle inequality; remove it and retain direct checks of the Rust tolerance formula. AUnit and GNAT are available.

Added and ran a failing replay test before implementing generic replay. Reader and replay now compile; checking typed integer output, case caching, errors and missing functions.

All seven AUnit tests pass and gnatformat is clean. Started the full gate. Wrote the required owner question for the protected PROVENANCE.md change needed before reading libm source; float/libm helpers remain unimplemented.

The seven AUnit tests pass. Replaced the long synthetic TSV expression with container aggregates so each test subprogram remains within 80 lines. The full gate has passed Rust and Go checks so far.

Full gate passed Rust, Go, Ada (including all 16 SPARK checks and seven AUnit tests) and C. It failed at the existing Perl syntax step with a malformed script path. Inspecting the gate text without editing protected tools/.

Diagnosed the Perl gate failure: the environment find shim rewrites NUL-separated output with truncation text. Rerunning the unchanged gate with an exported find function that calls /usr/bin/find directly. No protected file changed.

The gate retry hit a transient disappearing .codegraph/codegraph.lock during the lint self-test repository copy. Retrying without file changes. AUnit passes in 0.02 seconds; all Ada subprogram bodies are within 80 lines.
- 2026-12-14T22:49:52Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: ada/tests/check_api.adb, docs/worker-notes/demand-4e4debaeb4c64d38b9da7ee77101e276.md.

The final full-gate retry is still running with the unmodified project gate and the system find binary. Reader and replay code and all seven focused AUnit tests are saved; waiting for the gate result before handoff.
- 2026-12-14T22:51:22Z launcher: no commit for 60 s; 609 s elapsed. Files changed so far: ada/tests/check_api.adb, docs/worker-notes/demand-4e4debaeb4c64d38b9da7ee77101e276.md.

Full-gate retry remains active; no further code changes. The blocker remains the owner approval for reading and translating libm after a PROVENANCE.md entry.

Still waiting for the full-gate retry. No source file changes since the passing focused AUnit run; the owner question and handoff scope remain unchanged.

The full-gate retry is still pending. Focused validation is complete; no protected source was read or edited, and libm helpers remain blocked on owner approval.
- 2026-12-14T22:54:55Z launcher: no commit for 60 s; 821 s elapsed. Files changed so far: ada/tests/check_api.adb, docs/worker-notes/demand-4e4debaeb4c64d38b9da7ee77101e276.md.

No further implementation changes. Waiting for the full gate; the final handoff will distinguish passing Ada checks from the unfinished libm criterion.

HANDOFF: Reader and replay support are implemented in ada/tests/check_api.adb; seven AUnit tests pass in 0.02 seconds, formatting is clean, and all 16 SPARK checks passed. Float/libm helpers and parity tests remain blocked on the PROVENANCE.md approval requested in NEEDS_OWNER.json. The full-gate retry with system find has not returned (session 77350); no GATE GREEN is claimed. Stop with partial work saved for owner review.
