# Notes
Fix the two pyright findings at python/tests/test_pypi_docs.py:47 (the dict type is too narrow).
Why: the author post-check is lint-red. Then run the focused tests and the gate.
