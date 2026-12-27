# worker notes demand-ddd8f95c30344b3dba7cb0cab707b946
- Plan: check what already exists (NOTICE crate section, tools/third_party_notices.py, wheel/npm/C copies).
- Then add gate --check step, fix libm licence line in NOTICE, copy NOTICE+LICENSE into python/ and wasm/capi, add test for copies.
- Found existing: NOTICE crate sections (libm MIT ok), notices --check passes, gate steps and wheel/npm/C copies wired. Running full gate to find the red step.
- 2026-12-27T05:37:09Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, NOTICE, docs/worker-notes/demand-ddd8f95c30344b3dba7cb0cab707b946.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/pyproject.toml, tools/gate.sh, tools/third_party_notices.py.
- 2026-12-27T05:38:10Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, NOTICE, docs/worker-notes/demand-ddd8f95c30344b3dba7cb0cab707b946.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/pyproject.toml, tools/gate.sh, tools/third_party_notices.py.
- Gate red at Go test TestLicenceFilesEqualRoot: tracked go/NOTICE was stale. Copied root NOTICE to go/NOTICE. Re-running gate.
- Go fix is on HEAD (snapshot commit). Gate re-run started, log /tmp/gate_run188687b.log.
- 2026-12-27T05:40:11Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, NOTICE, docs/worker-notes/demand-ddd8f95c30344b3dba7cb0cab707b946.md, go/NOTICE, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/pyproject.toml, tools/gate.sh, tools/third_party_notices.py.
