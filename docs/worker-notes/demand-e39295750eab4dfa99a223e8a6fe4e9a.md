Will document the existing C API and add its small executable example within the assigned paths.
Will compare generated example output for static and shared linkage in one new gate step.
Will verify a deliberately changed expected value fails, restore it, then run the project gate.
Will report API differences from the named base and validation timing; the launcher owns commits.
Added the example comparison step; its first run fails before the example exists (step helper absent in extracted run; will rerun with helper).
- 2026-12-03T04:34:34Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/examples/example.c, docs/worker-notes/demand-e39295750eab4dfa99a223e8a6fe4e9a.md, tools/gate.sh.
New step failed as intended with missing example.c; wrote the C99 example, API documentation and the three scoped root edits. Capturing output from a real run next.
