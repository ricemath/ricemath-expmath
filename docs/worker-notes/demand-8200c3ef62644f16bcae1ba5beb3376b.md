# demand-8200c3ef worker notes

Fix the duplicate-body finding: test_replay.flatten copies test_part2.flatten.
Plan: import flatten from test_part2 in test_replay (test_part2 loads no ctypes layer at import), delete the copy, run the gate.
- removed test_replay.flatten copy, import from test_part2; running gate
