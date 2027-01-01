I will read the repository rules and independent-verification findings.
I will reproduce and repair the retained MATLAB replay failure without weakening checks.
I will run focused tests and applicable lint steps; the factory will run the full gate.
Read retained repair evidence; numerical replay reports zero differences. Next reproduce all Octave failures with verbose test output.
The five direct package regressions need build_pkg on the parent interpreter path; the gate omitted matlab/pkg. Added scoped package-helper path setup to run_tests so the existing tests run under the gate invocation.
