Plan: add pyright --verifytypes step to tools/gate.sh, fix python/ typing gaps reported by it, keep names/behaviour.
- pyright verifytypes now 100%; added gate step + pyright prereq; next: run ruff, pyright step, gate
- python tests 206 pass; pyright rc nonzero on gap; running gate
- moved pyright check inline (node gate-prerequisites test uses a stub PATH); rerunning gate
- 2026-12-27T04:13:07Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-f19c01fa5a7a45db90eceb0ac5da51d1.md, python/pyrmathexpmath/_errors.py, tools/gate.sh.
- 2026-12-27T04:14:07Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-f19c01fa5a7a45db90eceb0ac5da51d1.md, python/pyrmathexpmath/_errors.py, tools/gate.sh.
- 2026-12-27T04:15:08Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-f19c01fa5a7a45db90eceb0ac5da51d1.md, python/pyrmathexpmath/_errors.py, tools/gate.sh.
- 2026-12-27T04:16:08Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/worker-notes/demand-f19c01fa5a7a45db90eceb0ac5da51d1.md, python/pyrmathexpmath/_errors.py, tools/gate.sh.
- 2026-12-27T04:17:09Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: docs/worker-notes/demand-f19c01fa5a7a45db90eceb0ac5da51d1.md, python/pyrmathexpmath/_errors.py, tools/gate.sh.
- 2026-12-27T04:18:09Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/worker-notes/demand-f19c01fa5a7a45db90eceb0ac5da51d1.md, python/pyrmathexpmath/_errors.py, tools/gate.sh.
