# worker notes EXPMATH-PACKAGES-CARRY-LICENCE-TEXTS
- Plan: add tools/third_party_notices.py from task text, run --write, add gate step --check, fix libm licence line in NOTICE, copy NOTICE/LICENSE into python/ for wheels, add npm/C NOTICE check.
- wrote tools/third_party_notices.py, ran --write, fixed libm line in NOTICE. Next: gate step, python copies, tests.
- gate steps added, wheels.yml cp, pyproject license-files, python copies untracked. Next: CHANGELOG, run gate pieces.
