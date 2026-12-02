Implement the C ABI frame for constants and continued fractions, with stateless positional error codes.
Read the plan, provenance rules and existing core signatures before writing boundary tests.
Keep changes within the named task paths plus this required worker note; preserve core code and fixtures.
Run focused unit tests, the host no_std rlib check and the project gate; leave git writes to the launcher.
Wrote tests first and confirmed the base fails because the C package is absent; added the crate, boundary wrappers and exact manifest/rule edits. Base comparison found documentation updates and private LLL helpers, with no scoped API changes. Running focused compilation next.
Focused tests passed for both float types and integer/DD exports. Clippy exposed doc formatting, let-else and an MSRV const-slice issue; fixed all without exceptions and kept brace-delimited exports intact.
Workspace clippy passed with no exceptions; host no_std rlib compilation passed with warnings denied. Reduced boundary source to 386 formatted lines and tightened parity assertions; full project gate is running.
- 2026-12-02T07:22:26Z launcher: no commit for 61 s; 304 s elapsed. Files changed so far: Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-4cf69e2ace9b4bcfbc532b8b433b692f.md.
Full gate ended GATE GREEN, including root no_std and microcontroller checks; C lint correctly skipped with no C files. Final size cleanup only removes blank lines and simplifies equivalent expressions; rerunning gate and the host no_std rlib check on the final form.
Final cleanup triggered clippy unit_arg for wrapping pointer-write unit results directly; restored explicit writes followed by Ok(()), with no lint exceptions. The final gate is running again.
COMPLETE: final tools/gate.sh exited 0 with last line GATE GREEN; final host no_std rlib check passed with -D warnings. All five boundary tests pass, no lint exceptions were added, and no listed core API differs from the required base; files are ready for the launcher's commit.
