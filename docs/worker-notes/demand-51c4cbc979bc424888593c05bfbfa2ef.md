Port the quadratic module to native generic Ada within the row size limit.
Read the Rust definition, existing tests, and Ada shared helpers first.
Write failing AUnit coverage, then implement the same checks and arithmetic.
Replay fixtures in both precisions and finish with the project gate.
The module has seven functions; full coverage exceeds 400 lines. Use the packet's foundation-first continuation boundary: sqrt_cf and pell, with the other five functions left explicitly for continuation.
Added AUnit fixture replay and ports of the base Rust properties first; checking the expected missing-package failure before implementation.
Confirmed the tests fail because the quadratic package is absent. Implemented exact integer square root, complete-quotient stepping, bounded convergents, and the two base APIs; now resolving GNAT style checks before running AUnit.
First AUnit run exposed unbounded discriminants allocating oversized result records. Matched existing Ada bounded error lengths; rerunning the replay and integer properties.
