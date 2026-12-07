# demand-bfcd991b: SVERIF R2-1 fresh oracle routes (round 2, scope widened)
- Owner chose option 1: generator may change. Plan: make fresh_points.py call FM.pslq_mp for pslq/find_poly/identify_linear,
  write the route S relation in the upstream (X) column, regenerate the TSV, add a Rust test that checks crate == pslq relation.
- Then mark each statement in docs/sverif/report.md yes or SKIPPED with reason; update followups.md.
- Keep tools/gate.sh green; commit often.
- regenerated TSV with FM.pslq_mp route S in column X; added Rust route-S test; running tests
- sverif 8/8 pass in 0.08 s; fresh 60-digit constant run matched all 12 fixture pairs
- report rows updated (D2.14/15/19, D4.21 yes; D5.5-12, D3.x, D7.3 SKIPPED with reason); followups appended; running gate
- 2026-12-07T07:29:16Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/mutants/6-identify.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-bfcd991b314a4bb7bfcd254862e0adb7.md, tests/mutants_6_identify.rs, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T07:30:16Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/mutants/6-identify.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-bfcd991b314a4bb7bfcd254862e0adb7.md, tests/mutants_6_identify.rs, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T07:31:17Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/mutants/6-identify.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-bfcd991b314a4bb7bfcd254862e0adb7.md, tests/mutants_6_identify.rs, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T07:32:18Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/mutants/6-identify.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-bfcd991b314a4bb7bfcd254862e0adb7.md, tests/mutants_6_identify.rs, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T07:33:18Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/mutants/6-identify.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-bfcd991b314a4bb7bfcd254862e0adb7.md, tests/mutants_6_identify.rs, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
