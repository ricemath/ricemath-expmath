# EXPMATH-LINT-CLEAR-ALL

Clear counted lint exceptions (`#[expect]`, NOLINT, cppcheck-suppress, `//nolint`) by fixing code, then shrink `tools/lint/baseline.txt`. Keep an exception only when the code cannot satisfy the lint, with a specific reason at the site. Behaviour and public API stay the same; `tools/lint/check_lints.py` and `tools/gate.sh` must pass.

Baseline currently lists only `src/lib.rs 1` (the required SIMD `unsafe_code` expect). Next: run the checker, inventory every counted marker, and fix any that are not required.
