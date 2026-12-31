Read the verification findings and repository constraints, then repair open findings with focused proof.
Use independent oracle points and regression tests where the requested work is permitted.
Record findings that cannot be closed here with a concrete reason and validation command.
Run focused checks only; the full project gate is reserved for factory validation.
Identified five current binding/package follow-ups; earlier numerical repairs already have replay coverage. Adding contract tests and a MATLAB target-directory regression before its fix.
Added Go/Python and wasm contract witnesses. Confirmed MATLAB rejects target/sverif-tmp before the MEX check; builds of the native and wasm libraries are in progress for executable regression proof.
Native and wasm builds passed. Running fresh binding tests; inspection found wasm success leaves stale exported error detail, and its new test now checks the full detail block is cleared.
Both regressions failed before repair: wasm retained exported error bytes; MATLAB rejected ignored target output. Implemented clearing on wasm success and canonical target-descendant allowance with tracked-folder rejection retained. Added C layout/version/reset and 13-function cgo fresh replay checks.
