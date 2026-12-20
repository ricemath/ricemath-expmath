Release markers on the base still show 0.1.1 and the root publish guard remains.
Apply only the enumerated release edits, preserving newer content and historical versions.
Run focused release/readme checks and the declared repository gate.
Record any existing test expectations or gate limitations without expanding the task scope.
Both new release-note assertions failed before the release edits; all enumerated edits are now applied at their current text locations.
Rust README tests pass (6/6). Direct Python examples need the package build/import setup; their six static checks pass. Gate is running and its prerequisite/version checks pass.
Focused release-note checks now pass; metadata/scope verification confirms exactly the 27 listed files plus required notes, and other publish guards remain. Gate is testing ARM64.
- 2026-12-20T18:01:00Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-a1c25e804c4649a7bef49e3f2e1be94b.md, excel/manifest.xml, excel/package.json, go/CHANGELOG.md.
- 2026-12-20T18:02:01Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-a1c25e804c4649a7bef49e3f2e1be94b.md, excel/manifest.xml, excel/package.json, go/CHANGELOG.md.
Repository gate continues; monitoring its direct output without changing implementation or release scope.
Repository gate continues; monitoring its direct output without changing implementation or release scope.
Repository gate continues; monitoring its direct output without changing implementation or release scope.
Repository gate continues; monitoring its direct output without changing implementation or release scope.
Repository gate continues; monitoring its direct output without changing implementation or release scope.
Gate stopped at tools/gate.sh:452: Ada metadata remains 0.1.1 in ada/alire.toml:4, outside the exhaustive allowed release edits. All requested edits are written; full Python README tests pass (36/36) with the gate import setup. Preparing the required owner scope question.
Stopped with all enumerated release edits complete, Rust README 6/6, Python README 36/36 and Perl distribution 4/4 passing. Gate fails on unlisted Ada metadata; owner scope decision recorded in NEEDS_OWNER.json. No unlisted release metadata changed.
