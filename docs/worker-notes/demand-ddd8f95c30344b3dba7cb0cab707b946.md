# worker notes EXPMATH-PACKAGES-CARRY-LICENCE-TEXTS
- Plan: add tools/third_party_notices.py from task text, run --write, add gate step --check, fix libm licence line in NOTICE, copy NOTICE/LICENSE into python/ for wheels, add npm/C NOTICE check.
- wrote tools/third_party_notices.py, ran --write, fixed libm line in NOTICE. Next: gate step, python copies, tests.
- gate steps added, wheels.yml cp, pyproject license-files, python copies untracked. Next: CHANGELOG, run gate pieces.
- 2026-12-27T05:30:25Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, NOTICE, docs/worker-notes/demand-ddd8f95c30344b3dba7cb0cab707b946.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/pyproject.toml, tools/gate.sh, tools/third_party_notices.py.
- 2026-12-27T05:31:25Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, NOTICE, docs/worker-notes/demand-ddd8f95c30344b3dba7cb0cab707b946.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/pyproject.toml, tools/gate.sh, tools/third_party_notices.py.
- gate run stops at Rust doctest (env: /tmp worker dir missing), before my steps; ran my steps by hand: notices --check, lint, staged check all pass. Last line: wrap up.
