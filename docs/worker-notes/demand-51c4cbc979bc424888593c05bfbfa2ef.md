Port the quadratic module to native generic Ada within the row size limit.
Read the Rust definition, existing tests, and Ada shared helpers first.
Write failing AUnit coverage, then implement the same checks and arithmetic.
Replay fixtures in both precisions and finish with the project gate.
The module has seven functions; full coverage exceeds 400 lines. Use the packet's foundation-first continuation boundary: sqrt_cf and pell, with the other five functions left explicitly for continuation.
Added AUnit fixture replay and ports of the base Rust properties first; checking the expected missing-package failure before implementation.
Confirmed the tests fail because the quadratic package is absent. Implemented exact integer square root, complete-quotient stepping, bounded convergents, and the two base APIs; now resolving GNAT style checks before running AUnit.
First AUnit run exposed unbounded discriminants allocating oversized result records. Matched existing Ada bounded error lengths; rerunning the replay and integer properties.
All 28 AUnit tests pass in 0.13 seconds. Quadratic replay covers 221 rows (7 errors) from each precision file, with exact u64 comparisons; the full project gate is running next.
Continuation requirements: port quadratic_cf, pell_negative, pell_nth, pell_general, and pell_general_next; preserve signed complete quotients and checked u128 errors. Replay tests/data/quadratic_cf.tsv and tests/data/pell_general.tsv and port their Rust properties. No fixtures or shared test helpers changed.
Gate prerequisites, fixture integrity, specs, documentation, and initial Rust clippy checks passed. The gate continues through cross-platform checks; the Ada-only additions remain below 400 lines.
The gate has passed ARM64 checks and is running the main Rust tests without failures so far. Waiting for the remaining language checks and final GATE GREEN result.
- 2026-12-15T10:14:59Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: ada/src/ricemath_expmath-quadratic.adb, ada/src/ricemath_expmath-quadratic.ads, ada/tests/check_api.adb, ada/tests/quadratic_cases.adb, ada/tests/quadratic_cases.ads, docs/worker-notes/demand-51c4cbc979bc424888593c05bfbfa2ef.md.
Rust tests, doctests, documentation and no_std checks passed. Go lint is clean; the gate is running the remaining language suites.
Go tests and cross-builds passed. The full gate has reached Ada strict build, formatting, lint, SPARK and AUnit checks.
Full gate found that SPARK rejects derived discriminated result types. Replaced the shared-pattern derivation with a direct variant record; keeping SPARK On for this integer-only unit and running focused proof checks.
- 2026-12-15T10:18:01Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: ada/src/ricemath_expmath-quadratic.adb, ada/src/ricemath_expmath-quadratic.ads, ada/tests/check_api.adb, ada/tests/quadratic_cases.adb, ada/tests/quadratic_cases.ads, docs/worker-notes/demand-51c4cbc979bc424888593c05bfbfa2ef.md.
The direct result record passes SPARK legality. Focused silver proof is still running; next changes will address its concrete diagnostics before another full gate.
Use native u128 modular intermediates, with mathematical bounds documented, and total internal division for unreachable zero states. Widened period counts to u64 so the API does not impose a 32-bit Natural limit.
The revised package builds and all 28 AUnit tests still pass. Running focused silver proof with a short per-goal timeout to get actionable diagnostics quickly.
Focused proof is still running; AUnit remains green. The private recurrence preserves reachable nonsquare operations and defines unreachable zero states without exceptions.
Short-timeout proof identified missing loop variants, conversion bounds, and flow contracts. Added an integer-square-root invariant, bounded period iteration, and direct error construction; rerunning focused proof.
A proof retry hit a stale Why3 socket after interruption. Restarted proof with its own build and temporary directories under target/ada; no gate settings changed.
Focused proof has narrowed the remaining issue to the square-root loop variant. Switched binary-search bounds to signed integers while keeping the square product in u128.
Focused SPARK silver passed all 58 checks. Restarted the full project gate with isolated temporary files under target/ada.
- 2026-12-15T10:26:06Z launcher: no commit for 60 s; 1029 s elapsed. Files changed so far: ada/src/ricemath_expmath-quadratic.adb, ada/src/ricemath_expmath-quadratic.ads, ada/tests/check_api.adb, ada/tests/quadratic_cases.adb, ada/tests/quadratic_cases.ads, docs/worker-notes/demand-51c4cbc979bc424888593c05bfbfa2ef.md.
The final gate rerun is in progress; no further implementation changes are planned. The continuation scope remains the five extension functions and their exact fixture/property tests.
Final rerun passed Rust, Go and Ada formatting; full SPARK is running. The gate reports gnatcheck skipped because that optional tool is unavailable.
Full SPARK proved all 74 project checks; all 28 AUnit tests and Ada gate regression tests passed. The gate then failed in an unrelated Perl syntax-check path; investigating that invocation without changing Perl files.
The Perl failure came from the launcher's find wrapper altering null-delimited output. Rerunning the unchanged gate with a shell function that delegates find to /usr/bin/find; all 74 SPARK checks and 28 AUnit tests already pass.
Final gate continues with native find output. No repository gate, fixture, Rust, Go or Perl file has changed.
- 2026-12-15T10:29:38Z launcher: no commit for 60 s; 1241 s elapsed. Files changed so far: ada/src/ricemath_expmath-quadratic.adb, ada/src/ricemath_expmath-quadratic.ads, ada/tests/check_api.adb, ada/tests/quadratic_cases.adb, ada/tests/quadratic_cases.ads, docs/worker-notes/demand-51c4cbc979bc424888593c05bfbfa2ef.md.
Native find resolved the gate failure. Ada and C checks passed again; Perl syntax checks now pass and lint is running.
- 2026-12-15T10:31:08Z launcher: no commit for 60 s; 1331 s elapsed. Files changed so far: ada/src/ricemath_expmath-quadratic.adb, ada/src/ricemath_expmath-quadratic.ads, ada/tests/check_api.adb, ada/tests/quadratic_cases.adb, ada/tests/quadratic_cases.ads, docs/worker-notes/demand-51c4cbc979bc424888593c05bfbfa2ef.md.
All 4209 Perl tests passed; the standalone package and remaining bindings are next. The authorized continuation boundary is unchanged.
