Will inspect the Blood package and locked libm source availability.
Will port the ten private kernels and add deterministic exact-bit replay.
Will run focused offline checks and required individual gate steps; no whole gate.
Locked libm licence checked and provenance registered before reading ten kernel sources.
Translated eight kernel bodies; initial Blood check exposes array-declaration translation issue; fixing before exact replay.
All ten kernels pass blood check; native tests and replay infrastructure added, first focused test correctly fails on missing numeric parsing API.
- 2027-01-01T19:41:07Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: PROVENANCE.d/blood-kernels.libm.md, blood/check/check.blood, blood/expmath/math_exp.blood, blood/expmath/math_expf.blood, blood/expmath/math_k_cos.blood, blood/expmath/math_k_cosf.blood, blood/expmath/math_k_expo2.blood, blood/expmath/math_k_expo2f.blood, blood/expmath/math_k_sin.blood, blood/expmath/math_k_sinf.blood, blood/expmath/math_k_tan.blood, blood/expmath/math_k_tanf.blood.
Standalone oracle includes unchanged locked private Rust kernels; 3552 cases per function include 2048 fixed-sequence range inputs.
Blood replay stays private by staging identical kernel sources in the check package; no exports or foreign linkage added.
Focused workspace tests started; the existing Node test summary fixture now counts current Blood tests instead of assuming four.
Workspace run found the existing source-policy test requires namespace first; updating it to permit required leading notices. Investigating the separate documentation-links failure.
Individual page, user-text, bibliography, language-coverage and scope checks pass. Full workspace temporarily reported a missing documentation link; the unchanged link test passed on rerun.
Source notices and NOTICE attribution retained. Scaling follows locked generic scalbn, including subnormal double-rounding prevention.
Native Blood tests pass 10/10 in the staged workspace. Blood lint found silent parse catches and unused flag-only evaluations; replaced catches with checked decimal parsing and restored discarded evaluation expressions.
All requested generator --check commands completed; number forms report nine modules complete. Page and language coverage self-tests pass.
Affected Rust importer tests pass 7/7 via mw-test --full; documentation-link rerun passes. Expanded replay to 4064 cases per kernel with special tail arguments.
Full offline workspace test rerun passes. Blood native tests pass 12/12 and lint is clean. Moved private replay dispatcher out of the test-only file so production checker builds include it.
Exact replay found a k_tan NaN-tail payload mismatch: x=0, y=0x7ff8000000000001, odd=1; Rust=0x7ff8000000000000, Blood=0x7ff8000000000001. Investigating NaN operand selection without relaxing bit checks.
All differing rows are being counted by kernel, and the first full input/result tuple for each kernel is printed on replay failure.
Exact diagnostic scan: only k_tan differs, on 48 special NaN-tail rows. Added explicit left-payload selection after the original arithmetic and signed-payload regression tests.
Native Blood tests now pass 14/14, including the signed NaN payload regressions; native lint has zero findings. A simple NaN sum matches Rust, so the reproducer must retain reciprocal correction structure.
Exact replay passes all 40646 rows and every deletion/duplication/corruption mutation. Two generated tables compare byte for byte. All ten assigned kernels are implemented; no omissions.
Recorded a standalone original-k_tan runtime reproducer: Blood prints payload 9221120237041090561; Rust plain replay prints 9221120237041090560. This is NaN payload selection, not a finite-result discrepancy.
- 2027-01-01T19:51:48Z launcher: no commit for 60 s; 945 s elapsed. Files changed so far: CHANGELOG.d/blood-kernels.md, NOTICE, PROVENANCE.d/blood-kernels.libm.md, blood/check/check.blood, blood/expmath/math_exp.blood, blood/expmath/math_expf.blood, blood/expmath/math_k_cos.blood, blood/expmath/math_k_cosf.blood, blood/expmath/math_k_expo2.blood, blood/expmath/math_k_expo2f.blood, blood/expmath/math_k_sin.blood, blood/expmath/math_k_sinf.blood.
- 2027-01-01T19:52:49Z launcher: no commit for 60 s; 1006 s elapsed. Files changed so far: CHANGELOG.d/blood-kernels.md, NOTICE, PROVENANCE.d/blood-kernels.libm.md, blood/check/check.blood, blood/expmath/math_exp.blood, blood/expmath/math_expf.blood, blood/expmath/math_k_cos.blood, blood/expmath/math_k_cosf.blood, blood/expmath/math_k_expo2.blood, blood/expmath/math_k_expo2f.blood, blood/expmath/math_k_sin.blood, blood/expmath/math_k_sinf.blood.
Exact NaN workaround is complete; all arithmetic keeps original order. Reducing the runtime reproducer for the language-limit record, then final focused checks.
Added COMPILER-BUGS section: NaN payload choice in reciprocal correction (language limitation, worked around), with verified standalone sources, commands, environment and output. Restricted expo2 range samples to the intended finite output interval.
All required individual checks run; full tools/gate.sh intentionally not run as prohibited. Other-language build/replay/package and cross-architecture stages remain merge-test work; all-language lint passed.
Final: all ten kernels are implemented; exact replay passes 40646 rows, native Blood tests 15/15, zero Blood lint findings, Rust workspace and focused importer tests pass. No full gate was run. No omissions or unresolved mismatches remain.
Hand-in: source and notice checks, exact table replay, native tests, parser edge tests, full Rust workspace tests, no_std tests, clippy, generators, pages, coverage and all-language lint are green. Full and unrelated language gates remain for merge tests by instruction.
