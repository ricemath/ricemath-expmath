# worker notes demand-ddd8f95c30344b3dba7cb0cab707b946
- Plan: check what already exists (NOTICE crate section, tools/third_party_notices.py, wheel/npm/C copies).
- Then add gate --check step, fix libm licence line in NOTICE, copy NOTICE+LICENSE into python/ and wasm/capi, add test for copies.
- Found existing: NOTICE crate sections (libm MIT ok), notices --check passes, gate steps and wheel/npm/C copies wired. Running full gate to find the red step.
