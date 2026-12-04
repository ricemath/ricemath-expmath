Implement the four initial native XLL functions and registration using fresh ABI declarations.
Write the Wine harness before implementation, then add the specified gate steps.
Keep changes within the authorized paths and record unavailable validation tools.
Toolchain checks passed: mingw-w64, Windows Rust target, Wine, clang-tidy and cppcheck are available. CodeGraph contains no indexed symbols; named files supply the API context.
The harness failed first on the absent ABI header. Fresh declarations, four shape helpers, registration, provenance and gate steps are now written; next run the focused cross build and linters.
Windows static library built successfully. First clang-tidy run found direct-include, declaration and bit-comparison issues; these are corrected before rerunning the focused gate.
The focused -Werror build exposed a MinGW isfinite macro conversion warning; finite integer bounds already exclude infinities and NaNs, so removed the redundant macro call. The full gate has reached Rust tests.
Cross compilation now passes -Werror. Clang must use the MinGW platform headers without GCC builtin intrinsic headers; adjusted discovery from the import library location.
Focused binaries build. Wine needs a writable XDG_RUNTIME_DIR under target because the sandbox blocks /run/user; testing with a private runtime directory. Clang include ownership is being corrected without disabling checks.
Full gate stopped at existing Go staticcheck because its default cache is read-only. Will rerun with explicit writable cache environment; testing Wine TMPDIR separately.
Wine itself cannot create /run/user/1001/wine in this sandbox, even with private TMPDIR and XDG_RUNTIME_DIR. No host runtime directories were changed. Cppcheck bounds and const findings corrected; scoped clang exceptions address MinGW umbrella-header ownership only.
Both XLL artifacts compile with the full warning set. Cppcheck is clean. Remaining runtime validation is blocked by Wine startup in the read-only host runtime directory; full gate continues through Go cross builds.
Added malformed range, fractional capacity, oversized dimension and convergent-overflow harness cases. Wine fresh/kept-prefix startup attempts both failed in 0.00 seconds at the protected runtime directory; successful harness timing cannot be measured here.
Clang-tidy is clean for project code. Cppcheck flagged a conservative alias-related reassignment in the new edge test; use separate overflow input storage. Full gate reached Perl but an existing file enumeration produced an invalid concatenated path.
The Perl gate failure comes from the launcher find shim truncating its NUL-separated output. Rerunning the unchanged gate with /usr/bin before the launcher shims and writable cache environment. No task file outside the permitted implementation and notes paths was changed.
The real lint gate rejects all new exceptions through its frozen baseline. Removed every suppression and now include the actual MinGW declaration headers directly; lint standard v1 passes unchanged.
Clang-tidy now passes with no suppressions, using direct MinGW headers. Frozen lint baseline remains unchanged. Full gate rerun is active with actual system find and writable Go caches.
PE import inspection found a libgcc DLL dependency from C thread-local storage. Added static libgcc linkage to the XLL so Excel and Wine need only Windows runtime DLLs.
Commit provenance wording: Excel C API facts: public Microsoft reference, own declarations (owner decision 2026-12-04). The four named C signatures are unchanged; later C exports remain outside this row.
Measured XLL steps: cached Rust build under 1 second, cross link 4 seconds, clang-tidy/cppcheck 10 seconds. Missing-compiler simulation prints four SKIPPED lines and ends GATE GREEN. Wine startup is blocked, so successful fresh/kept-prefix timings are unavailable.
