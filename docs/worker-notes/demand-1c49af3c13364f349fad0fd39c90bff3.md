Implement the four initial native XLL functions and registration using fresh ABI declarations.
Write the Wine harness before implementation, then add the specified gate steps.
Keep changes within the authorized paths and record unavailable validation tools.
Toolchain checks passed: mingw-w64, Windows Rust target, Wine, clang-tidy and cppcheck are available. CodeGraph contains no indexed symbols; named files supply the API context.
The harness failed first on the absent ABI header. Fresh declarations, four shape helpers, registration, provenance and gate steps are now written; next run the focused cross build and linters.
Windows static library built successfully. First clang-tidy run found direct-include, declaration and bit-comparison issues; these are corrected before rerunning the focused gate.
The focused -Werror build exposed a MinGW isfinite macro conversion warning; finite integer bounds already exclude infinities and NaNs, so removed the redundant macro call. The full gate has reached Rust tests.
