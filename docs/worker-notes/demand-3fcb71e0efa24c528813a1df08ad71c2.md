I will read the repository rules and independent-verification findings.
I will reproduce and repair the retained MATLAB replay failure without weakening checks.
I will run focused tests and applicable lint steps; the factory will run the full gate.
Read retained repair evidence; numerical replay reports zero differences. Next reproduce all Octave failures with verbose test output.
The five direct package regressions need build_pkg on the parent interpreter path; the gate omitted matlab/pkg. Added scoped package-helper path setup to run_tests so the existing tests run under the gate invocation.
Focused MATLAB gate invocation now exits 0: 33/33 tests, package 6/6, replay 3887 rows with zero differences. Caller path restoration also passed. Updated follow-up and changelog evidence; checking lint next.
Finished: MATLAB lint passed, generated MEX check passed, focused MATLAB gate step passed 33/33 with caller-path restoration; full gate intentionally left to factory. No fixture, numerical implementation or check was weakened.
