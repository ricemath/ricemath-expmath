Audit release 0.1 against docs/sverif/dod.md without changing implementation files.
Generate independent fresh reference inputs and add Rust verification tests.
Record statement evidence, findings, grades and actionable follow-ups.
Run focused tests and the declared gate; record unavailable checks honestly.
Read scope and all statement groups; inspecting independent oracle interfaces and local package availability before generating cases.
System oracle packages absent; created target-only venv and attempted offline cache installation. C replay covers the original 15 functions; checking extension tests separately.
Added fresh replay test first and ran it against an empty generated file; generator work will supply independent expected values. Offline installation is blocked by a read-only shared cache; no network used.
Found cached mpmath/numpy/scipy packages; Python ABI mismatch requires a Python 3.13 target venv. Initial fresh tests fail on the empty dataset as intended.
Oracle packages now copied locally; repairing interpreter symlinks before generation. Spec and fixture checks pass; no stub/panic macro found in src. Coverage tool cannot run because llvm-tools is absent.
Fresh cases pass in both precisions (0.06 seconds total). Gate exposed only new-harness lint issues; splitting dispatch and exercising common replay before the next gate. No numerical defect observed in sampled main-range cases.
Fresh main-range replay passes for 27 functions; constants have no unused enum inputs. All new Rust/Python lints now pass. Auditing documentation and binding replay omissions for grade-B follow-ups; full gate restarted.
No grade C/D/F witness found, so ignored-test command selects zero tests and exits zero. Recording incomplete edge/binding verification as SKIPPED rather than asserting complete coverage.
Expanded cf_terms fresh cases toward both exact-range ends; adding a signed dyadic round-trip sweep to challenge the stronger D4.1 bit-identity statement.
- 2026-12-06T23:25:35Z launcher: no commit for 60 s; 726 s elapsed. Files changed so far: docs/worker-notes/demand-692d5caa494a4dd4a8c4bed8b533f296.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
Documented F1 as grade D under the literal main-range exact-bit promise, with the distinct fact that tolerance-based values pass. Wrote all 102 statement entries and three grouped follow-ups; awaiting final gate.
Fresh TSV now has one column per input position. Normal run keeps all passing tests enabled; F1 is the sole ignored regression. Reducing audit-only boilerplate to meet the 400-line limit.
Gate blocker traced to the launcher find shim injecting truncation text into NUL-separated filenames; rerunning unchanged gate with system utilities first on PATH. No protected file change is needed.
System-find gate reached MATLAB packaging, which rejects checkout-local TMPDIR; final rerun uses private external temp with local cache; all protected paths remain unchanged. Final audit independently computes the round-trip witness input through standard decimal parsing, avoiding crate-derived expected values.
- 2026-12-06T23:31:41Z launcher: no commit for 60 s; 1093 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-692d5caa494a4dd4a8c4bed8b533f296.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-06T23:33:42Z launcher: no commit for 60 s; 1214 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-692d5caa494a4dd4a8c4bed8b533f296.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-06T23:35:14Z launcher: no commit for 60 s; 1305 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-692d5caa494a4dd4a8c4bed8b533f296.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
Private-temp gate passed MATLAB, then system Node lacked TypeScript. Final gate preserves original PATH and overrides only find; focused tests and all 102 report rows remain verified.
Original-Node gate remains active; source scope and focused validations are settled, and the sole ignored regression still reproduces F1.
- 2026-12-06T23:39:17Z launcher: no commit for 60 s; 1548 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-692d5caa494a4dd4a8c4bed8b533f296.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
No further implementation or test changes are needed for the recorded finding; waiting for the unchanged gate with corrected tool selection and temporary output.
All suites through Excel passed; final XLL Wine harness needs writable XDG_RUNTIME_DIR. Retrying with a private runtime directory, unchanged gate and protected files.
Focused XLL probe still cannot create the Wine server directory despite private XDG_RUNTIME_DIR; checking executable selection before another full gate can claim success.
- 2026-12-06T23:41:49Z launcher: no commit for 60 s; 1701 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-692d5caa494a4dd4a8c4bed8b533f296.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
Audit artifacts complete: grade D, 102 statements, 168 fresh cases, three follow-ups, one reproducible ignored failure. Gate is blocked only at Wine startup by a read-only runtime location; no GATE GREEN claim.
- 2026-12-06T23:43:20Z launcher: no commit for 60 s; 1791 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-692d5caa494a4dd4a8c4bed8b533f296.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-06T23:44:22Z launcher: no commit for 61 s; 1853 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-692d5caa494a4dd4a8c4bed8b533f296.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
