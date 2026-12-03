Will document the existing C API and add its small executable example within the assigned paths.
Will compare generated example output for static and shared linkage in one new gate step.
Will verify a deliberately changed expected value fails, restore it, then run the project gate.
Will report API differences from the named base and validation timing; the launcher owns commits.
Added the example comparison step; its first run fails before the example exists (step helper absent in extracted run; will rerun with helper).
- 2026-12-03T04:34:34Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/examples/example.c, docs/worker-notes/demand-e39295750eab4dfa99a223e8a6fe4e9a.md, tools/gate.sh.
New step failed as intended with missing example.c; wrote the C99 example, API documentation and the three scoped root edits. Capturing output from a real run next.
Focused validation passed: static/shared output comparison (0.23 s added), strict GCC flags with -fanalyzer. One changed expected digit produced diff and exit 1; restored captured output.
Base API report: pell keeps its signature/input check but overflow reason changed from "the fundamental solution is outside u64" to "x is outside u64" or "y is outside u64". PSLQ now recognizes initial relations at iteration 0 and can return NoValue "reduction diagonal is below precision tolerance"; find_poly and identify_linear inherit PSLQ behavior. No listed function removed or signature changed; other additions remain outside this row.
Gate first run stopped at clang-tidy: split multi-variable declarations and added braces to the example (44 lines); no lint exceptions. Simulated no-cc step prints its required skip and ends green. Rerunning full gate.
Full gate has passed C lint (including clang-tidy/cppcheck), workspace tests, 13 document-example tests and C replay/thread tests. Waiting for remaining no_std and Go checks.
Second gate run passed Rust/C checks and thumb no_std core build, but Go staticcheck could not write its default cache outside the checkout (read-only filesystem). Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/; no gate steps changed.
Final content review confirms 15 documented functions, full detail layout and bits, exact captured output, unchanged fixture/test/core files, and only one added gate step; example is 44 lines.
Writable-cache gate run passed staticcheck and golangci-lint (0 issues); Go race tests are running before cross builds and final C steps.
Go race tests and single-iteration benchmarks passed; gate is building cross targets with writable caches. No code or document changes since the lint fixes.
DONE: full tools/gate.sh exited 0 with final line GATE GREEN, including installed thumb no_std C build, static/shared example comparison, strict C lint, Rust/doc tests and Go checks. Used XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/ for sandbox cache writes. Added step measured 0.23 s; mutation test failed with diff/exit 1 and was restored. Launcher owns commits; no git writes performed.
