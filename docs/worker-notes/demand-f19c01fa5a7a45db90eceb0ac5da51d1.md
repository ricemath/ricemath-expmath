Plan: add pyright --verifytypes step to tools/gate.sh, fix python/ typing gaps reported by it, keep names/behaviour.
- pyright verifytypes now 100%; added gate step + pyright prereq; next: run ruff, pyright step, gate
