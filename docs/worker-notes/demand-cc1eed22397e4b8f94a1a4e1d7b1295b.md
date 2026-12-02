I will inspect the existing Go PSLQ and identify port and reduce its added lines to the 400-line budget.
I will preserve numerical operation order and fixture coverage, changing only the four task Go files plus these required notes.
I will run the focused Go tests and the declared project gate to verify the reduction.
Inspected the existing 500-line port and Rust tests; consolidating fixture adapters while retaining all required property ports and fixture error checks.
Focused race tests passed all 159 fixture rows and required properties; reducing test table scaffolding further. Go lint passed; its cache is read-only, so subsequent gate runs use a temporary cache.
Stopped because the filesystem filled: command startup and file writes fail with no space left on device. The four Go files total 402 lines; the final consolidation and full gate remain blocked.
Filesystem writes recovered; finishing the consolidation to 399 Go lines and running final focused tests and gate.
Final focused race tests pass at 399 Go lines, with all 159 fixture rows logged and all requested property ports present. Rust, fixture, documentation and lint gate steps have passed; Go gate checks are running.
Gate reached Go lint but staticcheck could not write its default cache; rerunning with XDG_CACHE_HOME inside the checkout as well as the temporary lint cache.
Completed: four Go task files total 399 lines; no requested Rust property port omitted; all 159 fixture rows and focused race tests pass. Full tools/gate.sh exited 0 with final line GATE GREEN using writable temporary/cache directories; git diff --check is clean.
