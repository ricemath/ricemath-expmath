Implement the C ABI frame for constants and continued fractions, with stateless positional error codes.
Read the plan, provenance rules and existing core signatures before writing boundary tests.
Keep changes within the named task paths plus this required worker note; preserve core code and fixtures.
Run focused unit tests, the host no_std rlib check and the project gate; leave git writes to the launcher.
Wrote tests first and confirmed the base fails because the C package is absent; added the crate, boundary wrappers and exact manifest/rule edits. Base comparison found documentation updates and private LLL helpers, with no scoped API changes. Running focused compilation next.
Focused tests passed for both float types and integer/DD exports. Clippy exposed doc formatting, let-else and an MSRV const-slice issue; fixed all without exceptions and kept brace-delimited exports intact.
Workspace clippy passed with no exceptions; host no_std rlib compilation passed with warnings denied. Reduced boundary source to 386 formatted lines and tightened parity assertions; full project gate is running.
