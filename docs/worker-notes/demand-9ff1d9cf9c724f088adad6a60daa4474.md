Read the verification findings and repository constraints, then repair open findings with focused proof.
Use independent oracle points and regression tests where the requested work is permitted.
Record findings that cannot be closed here with a concrete reason and validation command.
Run focused checks only; the full project gate is reserved for factory validation.
Identified five current binding/package follow-ups; earlier numerical repairs already have replay coverage. Adding contract tests and a MATLAB target-directory regression before its fix.
Added Go/Python and wasm contract witnesses. Confirmed MATLAB rejects target/sverif-tmp before the MEX check; builds of the native and wasm libraries are in progress for executable regression proof.
Native and wasm builds passed. Running fresh binding tests; inspection found wasm success leaves stale exported error detail, and its new test now checks the full detail block is cleared.
Both regressions failed before repair: wasm retained exported error bytes; MATLAB rejected ignored target output. Implemented clearing on wasm success and canonical target-descendant allowance with tracked-folder rejection retained. Added C layout/version/reset and 13-function cgo fresh replay checks.
Go fresh/error tests pass in pure and cgo packages. Python fresh/error/missing-library tests pass (4 cases). MATLAB package integration and both new checks pass with TMPDIR inside target. The mw-test wrapper chose Rust for a Python path and collected zero tests; used the declared Python gate command on the focused file instead.
Wasm replay now passes all 3887 fixture rows, 84 independent fresh rows and both-precision error/reset contracts. Fixed strict Rust test lint findings without exceptions; recording all five repair entries and honest upstream/gate limitations.
C replay passes eight tests and strict capi/wasm clippy passes. Existing Rust sverif passes all 12 tests with no ignores. Changed-language lint passes; full language lint is running. Current report rows now link binding proof and explicitly defer the prohibited whole gate to factory validation.
An added MATLAB traversal edge test found an unresolved '..' suffix could bypass the new target allowance; reproduced 4/5 passing, then blocked unresolved parents and added a source-symlink regression. Rechecking package tests and MATLAB lint; full lint continues independently.
