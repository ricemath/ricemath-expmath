Release markers on the base still show 0.1.1 and the root publish guard remains.
Apply only the enumerated release edits, preserving newer content and historical versions.
Run focused release/readme checks and the declared repository gate.
Record any existing test expectations or gate limitations without expanding the task scope.
Both new release-note assertions failed before the release edits; all enumerated edits are now applied at their current text locations.
Rust README tests pass (6/6). Direct Python examples need the package build/import setup; their six static checks pass. Gate is running and its prerequisite/version checks pass.
Focused release-note checks now pass; metadata/scope verification confirms exactly the 27 listed files plus required notes, and other publish guards remain. Gate is testing ARM64.
