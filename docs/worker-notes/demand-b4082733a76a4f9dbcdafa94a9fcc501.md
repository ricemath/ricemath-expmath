Restore exact signed dyadic continued-fraction round trips within the authorized file set.
Read the plan, provenance, implementation and regression tests before changing the arithmetic.
Enable the regression first, preserve integer expansion and allocation-free numerical bounds.
Run focused Rust tests, then the configured project gate and record its result.
Enabled dyadic_round_trips and reproduced the two-ULP failure at -477/1024; add checked i128 reconstruction for exactly representable dyadics, preserving the existing float fallback.
Checked i128 dyadic reconstruction passes the enabled regression and new signed f32/f64 range tests; fixture replay and overflow fallback pass, and clippy is clean. Run the complete gate next.
First gate stopped at rustfmt on two test assertions; formatted the authorized test file and restarted the gate without changing arithmetic or fixtures.
Restarted gate passed formatting, workspace clippy, lint checks and fixture integrity; Rust workspace tests are passing so far, including all nine focused tests. No fixture or shared-helper changes were needed.
All Rust host tests also pass without default features; documentation builds pass and the validation report is unchanged. The gate is continuing through target builds and binding checks.
Gate stopped at Go staticcheck because its default cache is read-only in this sandbox; retry the unchanged gate with XDG_CACHE_HOME in writable /tmp.
The writable-cache gate rerun passed Rust checks again and reached Go linting without the prior read-only-cache error; implementation and tests are complete, waiting for the remaining gate stages.
Go static analysis reports zero issues, race tests and one-shot benchmarks pass; the gate is now running Go cross builds before the remaining language bindings.
- 2026-12-07T01:09:12Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: docs/worker-notes/demand-b4082733a76a4f9dbcdafa94a9fcc501.md, spec/contfrac.yaml, src/contfrac.rs, tests/contfrac.rs, tests/sverif.rs.
Gate passed Go cross builds and C checks, then the environment find shim corrupted NUL-delimited Perl paths with shortening text. Retry with a shell function invoking /usr/bin/find, retaining the writable cache and unchanged gate.
Using /usr/bin/find resolved Perl discovery; the unchanged gate passed C checks and all Perl syntax checks and is continuing through binding validation.
Perl syntax, critic and tidy checks pass; Perl tests are running. Rust/C checks remain green and no further source changes are required.
All 4080 Perl tests pass; WebAssembly types and all 3887 fixture rows match native bits. The gate has reached Python tests and the remaining interfaces.
Python reports 146 passing tests; MATLAB/Octave tests and 3887-row replay pass with zero differences. Gate continues through Excel checks.
All 20 Excel tests and add-in build pass; XLL cross-build passes and its static analysis/harness checks are next. No additional source edits since the focused tests passed.
XLL static analysis passed, but Wine cannot create its server directory under the inherited read-only runtime path. Retry the unchanged gate with a writable XDG_RUNTIME_DIR in target as well as the existing cache/find adjustments.
Final gate retry uses writable cache/runtime directories and system find; Rust, Go and C checks passed again, now continuing through Perl validation toward the Wine harness.
Final retry has passed Perl syntax/critic/tidy and started Perl tests; waiting for unchanged binding checks and validation of the writable Wine runtime.
Final retry again passes all Perl tests, WebAssembly replay and Python tests; MATLAB and Excel checks precede the remaining Wine harness retry.
Final retry passed MATLAB and Excel again and reached XLL checks with the writable Wine runtime configured; waiting for the final harness and gate result.
Final result: exact dyadic reconstruction, enabled regression, f32/f64 range coverage, overflow fallback and spec updates are complete. All gate stages through XLL static analysis pass; the final Wine harness cannot create /run/user/1000/wine/server-802-1644555 on the read-only filesystem even with XDG_RUNTIME_DIR overridden, so GATE GREEN is unverified. No protected files or gate checks were changed.
