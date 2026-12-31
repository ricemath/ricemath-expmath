I will read PLAN.md and the existing documentation example checks first.
Then I will write worked examples using only documented repository behavior.
I will add the page link and focused gate coverage, keeping the changes in scope.
I will run the page checks and relevant tests, then record their results.
The page, README link, and Rust/Python example checks are in place.
The focused Rust tests and Python page test pass; the first Python runner draft hit lint rules, so it now runs checked-in matching scripts with runpy.
Next I am running clippy and reviewing the final diff for scope and accuracy.
- 2026-12-31T07:05:21Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: README.md, docs/pages/examples.md, docs/worker-notes/demand-ce93cdffa5ae4950a9857bc5b1830f7b.md, python/examples/worked_circle.py, python/examples/worked_growth.py, python/examples/worked_panel.py, python/tests/test_worked_examples.py, tests/worked_examples.rs.
Final check: cargo fmt, all-target clippy, focused Rust doc/example tests, the Python worked-example test, Ruff, and diff whitespace checks pass; the full tools/gate.sh was not run because this session explicitly reserves it for factory review.
