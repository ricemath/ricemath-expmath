# Worker notes demand-8200c3ef
Plan: fix gate failure test_installed_wheel_uses_the_pyo3_module (python/tests/test_pyo3_wheel.py:33).
Read the test and the gate wheel step, find why ctypes layer is used instead of pyo3 module, fix, run gate.
- cause: test_replay imported test_part2 (cases() loads _native at import); moved flatten into test_replay. Next: run gate.
- 2026-12-07T23:01:43Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-8200c3ef62644f16bcae1ba5beb3376b.md, python/tests/test_replay.py.
- 2026-12-07T23:02:44Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-8200c3ef62644f16bcae1ba5beb3376b.md, python/tests/test_replay.py.
- 2026-12-07T23:03:45Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-8200c3ef62644f16bcae1ba5beb3376b.md, python/tests/test_replay.py.
- 2026-12-07T23:04:46Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-8200c3ef62644f16bcae1ba5beb3376b.md, python/tests/test_replay.py.
- 2026-12-07T23:05:46Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/worker-notes/demand-8200c3ef62644f16bcae1ba5beb3376b.md, python/tests/test_replay.py.
- 2026-12-07T23:06:46Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/worker-notes/demand-8200c3ef62644f16bcae1ba5beb3376b.md, python/tests/test_replay.py.
- 2026-12-07T23:07:47Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/worker-notes/demand-8200c3ef62644f16bcae1ba5beb3376b.md, python/tests/test_replay.py.
- tools/gate.sh: wheel step 19 passed in 1.26s, last line GATE GREEN. Done.
