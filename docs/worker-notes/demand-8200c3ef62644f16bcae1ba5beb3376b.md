# Worker notes demand-8200c3ef
Plan: fix gate failure test_installed_wheel_uses_the_pyo3_module (python/tests/test_pyo3_wheel.py:33).
Read the test and the gate wheel step, find why ctypes layer is used instead of pyo3 module, fix, run gate.
- cause: test_replay imported test_part2 (cases() loads _native at import); moved flatten into test_replay. Next: run gate.
