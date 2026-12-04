Implement the XLL user guide and executable documentation check within the named task paths.
Write the C harness check first and demonstrate its failure before adding the document.
Check registration coverage, computed example output, and a deliberate document mismatch.
Add only the README binding bullet; run the project gate and record its result.
Read XLL registration, ABI, replay harness, binding docs and gate commands; next add failing documentation check.
Added docs.c and harness integration first; cross-build and static checks running before the guide exists.
Cross-build dispatch requires five argument slots; fixed. Wine blocked by read-only /run/user/1001/wine; trying writable temporary runtime.
- 2026-12-04T16:14:23Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-20cefbe3c2ab4143a06602edd3c1c95e.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Wrote the full guide and README bullet. Static analysis also reports two pre-existing errors in protected xll.c; harness warnings fixed within scope.
Full gate running. Found writable Wine runtime via a private bubblewrap mount; retrying harness without changing project configuration.
Gate stops at lint exception baseline, so removed include suppressions. Existing replay include and protected xll.c/replay.c diagnostics prevent a green static gate.
Wine document example matches; full replay has 260 existing differences. Added docs-only mode to isolate positive and negative documentation checks.
Rebuilt with strict gcc successfully. Running isolated missing-document, matching-document and changed-example checks; gate has passed core lint and begun all Rust tests.
Missing document and changed example fail correctly; matching document passes. Each Wine check took under 2 seconds. README differs from dependency base by exactly one bullet; required guide wording passes.
Full gate passed Rust tests/docs/no_std then hit read-only external staticcheck cache; rerunning with XDG_CACHE_HOME in target/. Protected source remains untouched.
Edge cases pass: missing function table row and extra example line both fail. Strict gcc build succeeds; all changes confined to four task paths plus required worker notes.
Review: guide covers 27 registrations, unsigned install/unblock, declarations, exact build/lint flags and checked output. Document checks and README comparison pass; awaiting final gate result.
Gate retry passed Go staticcheck with the writable cache and continued through binding tests; no protected file changed.
Go race tests and benchmark smoke runs passed; gate is compiling the cross-platform Go targets. Focused XLL documentation checks are already green.
Waiting for the complete gate; no further implementation changes. Existing XLL clang-tidy and fixture replay failures remain outside the document row scope.
Final: guide, README bullet and 87-line C documentation check implemented. Strict cross-build and all five focused Wine cases pass; README-only-bullet and guide wording checks pass.
Final gate retry exits 2 at the existing Perl syntax-check step because its named Perl script does not exist. No GATE GREEN. Separate XLL checks show protected xll.c/replay.c lint failures, suspicious .c includes (including docs.c), and 260 fixture replay differences. No protected paths or lint baselines changed; no git writes performed.
