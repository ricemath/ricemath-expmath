# Worker notes: EXPMATH-GATE-LINT-STEP-STOPS-ON-A-LINT-FAULT

- Plan: split the `&&` line in tools/gate.sh (lint standard v1) into two lines.
- Checked: no other plain `&&` check chains in gate.sh (the `have ... &&` and `if` lines are tool-skip logic, left alone).
- Lint checker reports ok with 12 baseline exceptions: no fault to fix, no baseline edit.
- Noqa proof: temporary `# noqa` in tools/check_fixtures.py made check_lints.py exit 1; comment removed.
- Self-test on clean tree: ok.
- Full tools/gate.sh run was refused by the permission layer, so GATE GREEN is not observed. Remaining: run tools/gate.sh and confirm last line GATE GREEN.
- Last line: committing now; commit message at docs/worker-notes/commit-msg-gate-lint.txt.
