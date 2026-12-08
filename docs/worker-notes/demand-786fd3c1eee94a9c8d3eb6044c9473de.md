# Worker notes: EXPMATH-PYPI-PUBLISH-JOB

- Plan: change the trigger of .github/workflows/wheels.yml to py-v* and workflow_dispatch.
- Add a publish job (trusted publishing, pypi environment, version check, dist prefix check).
- Add docs/python-release.md with the release steps and the trusted publisher fields.
- Add a gate check in tools/gate.sh for the trigger, the publish job, id-token scope and the environment url.
- Run tools/gate.sh; report what it cannot run here.
- 2026-12-08T17:07:19Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-786fd3c1eee94a9c8d3eb6044c9473de.md, tools/gate.sh.
- 2026-12-08T17:08:19Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-786fd3c1eee94a9c8d3eb6044c9473de.md, tools/gate.sh.
- 2026-12-08T17:09:19Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-786fd3c1eee94a9c8d3eb6044c9473de.md, tools/gate.sh.
- 2026-12-08T17:10:20Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-786fd3c1eee94a9c8d3eb6044c9473de.md, tools/gate.sh.
- 2026-12-08T17:11:50Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-786fd3c1eee94a9c8d3eb6044c9473de.md, python/tests/test_pyo3_wheel.py, tools/gate.sh.
- 2026-12-08T17:12:51Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-786fd3c1eee94a9c8d3eb6044c9473de.md, python/tests/test_pyo3_wheel.py, tools/gate.sh.
- 2026-12-08T17:13:51Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-786fd3c1eee94a9c8d3eb6044c9473de.md, python/tests/test_pyo3_wheel.py, tools/gate.sh.
