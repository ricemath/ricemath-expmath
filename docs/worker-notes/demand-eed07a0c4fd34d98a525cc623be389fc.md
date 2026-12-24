Plan: COBOL calls the C library directly (CALL "rm_expmath_..."), so the "13 missing functions" are missing CALL wrappers and tests.
1. Add cobol/test/DATAROWS.cob: replays tests/data/*.tsv for the 13 functions plus one invalid-input case each.
2. Add cobol/run-tests.sh and a gate.sh step (cobc required, missing = error).
3. Add cobol/README.md user page, check_pages.py entry, trim under-construction.md, functions.md, CHANGELOG.
- Read AGENTS.md, FIXTURES.cob, headers, tsv formats. Next: read call patterns, write DATAROWS.cob.
- 2026-12-24T20:44:49Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-eed07a0c4fd34d98a525cc623be389fc.md.
- 2026-12-24T20:45:50Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-eed07a0c4fd34d98a525cc623be389fc.md.
