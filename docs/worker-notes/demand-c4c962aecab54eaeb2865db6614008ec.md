# demand-c4c962 notes
- Task: fix post-check findings (FURB179, bloat 526>400 lines).
- Plan: cut python/go/wasm fresh-point tests, reuse helpers in python/tests/test_replay.py, use chain.from_iterable.
- Go fresh test rewritten as a table: 287 -> 224 lines, lint 0 issues, test ok. Next: Python cut + FURB179.
