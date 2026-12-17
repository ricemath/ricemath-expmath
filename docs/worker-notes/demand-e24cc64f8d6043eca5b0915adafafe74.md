# EXPMATH-LINT-CLEAR-ALL

Clear counted lint exceptions (`#[expect]`, NOLINT, cppcheck-suppress, `//nolint`) by fixing code, then shrink `tools/lint/baseline.txt`. Keep an exception only when the code cannot satisfy the lint, with a specific reason at the site. Behaviour and public API stay the same; `tools/lint/check_lints.py` and `tools/gate.sh` must pass.

Baseline currently lists only `src/lib.rs 1` (the required SIMD `unsafe_code` expect). Next: run the checker, inventory every counted marker, and fix any that are not required.
Checker passed: `lint standard v1: ok, 1 baseline exceptions`. No NOLINT, cppcheck-suppress, or nolint markers in sources. The SIMD `unsafe_code` expect is required by rule R1 and already has a specific reason. Adding a regression test that the live baseline stays justified.
`cargo test --test lint_standard` 10 passed; clippy `-D warnings` on that test is clean. Next: `check_lints.py --self-test`, then `tools/gate.sh`.
Self-test passed (`ok, self-test, 1 baseline exceptions`). `tools/gate.sh` was still green through host tests, no_std tests, and into `cargo doc` when the 20 minute run was stopped. No library change: the only counted exception is the required SIMD `unsafe_code` expect, and `live_baseline_exceptions_have_specific_reasons` locks that in.
- 2026-12-17T15:24:50Z launcher: no commit for 61 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md.
- 2026-12-17T15:25:51Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md.
- 2026-12-17T15:26:54Z launcher: no commit for 60 s; 246 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md.
- 2026-12-17T15:27:58Z launcher: no commit for 60 s; 310 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md.
- 2026-12-17T15:29:02Z launcher: no commit for 60 s; 374 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md.
- 2026-12-17T15:30:06Z launcher: no commit for 60 s; 439 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md.
- 2026-12-17T15:31:08Z launcher: no commit for 60 s; 500 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md.
- 2026-12-17T15:32:10Z launcher: no commit for 60 s; 563 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md.
- 2026-12-17T15:37:11Z launcher: no commit for 62 s; 863 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md, tests/lint_standard.rs.
- 2026-12-17T15:38:17Z launcher: no commit for 63 s; 929 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md, tests/lint_standard.rs.
- 2026-12-17T15:39:25Z launcher: no commit for 62 s; 997 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md, tests/lint_standard.rs.
- 2026-12-17T15:40:33Z launcher: no commit for 61 s; 1065 s elapsed. Files changed so far: docs/worker-notes/demand-e24cc64f8d6043eca5b0915adafafe74.md, tests/lint_standard.rs.
