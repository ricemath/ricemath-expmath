# Notes
Fix the two pyright findings at python/tests/test_pypi_docs.py:47 (the dict type is too narrow).
Why: the author post-check is lint-red. Then run the focused tests and the gate.
- 2026-12-08T20:36:58Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-74dedceb9cc547b8bcae156b8666567f.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- 2026-12-08T20:37:58Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-74dedceb9cc547b8bcae156b8666567f.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- 2026-12-08T20:38:58Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-74dedceb9cc547b8bcae156b8666567f.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
Last: typed the URL map as dict[str, str]. tools/gate.sh ends GATE GREEN. pyright needs approval in this session, so it did not run.
