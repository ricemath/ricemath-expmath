I will add focused regression tests for the listed identify, Pade, and rational mutants.
I will keep production code unchanged and use exact mathematics and existing fixtures.
I will check mutation behavior, document equivalent cases and the timeout, then run the project gate.
- 2026-12-03T08:52:11Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-4d64a5e7bcb2435b96f1ec99b6a484ae.md.
The initial mutation scan is running (440 candidates); focused tests will cover coefficient limits, error priority, pivot workspace, and rational boundaries.
Added six integration tests; the first focused build is running alongside the mutation scan. Exact Pade workspace assertions expose both missing swaps and changed tie selection.
All six focused tests pass in under 0.01 seconds; clippy is running. Three mutations appear equivalent by filtering, delegated validation, or identical tie outputs; a fourth requires a continued-fraction tie argument.
- 2026-12-03T08:55:19Z launcher: no commit for 61 s; 279 s elapsed. Files changed so far: docs/worker-notes/demand-4d64a5e7bcb2435b96f1ec99b6a484ae.md, tests/mutants_2_identify_pade.rs.
