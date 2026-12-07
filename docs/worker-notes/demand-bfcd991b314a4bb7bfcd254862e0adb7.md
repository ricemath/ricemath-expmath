# demand-bfcd991b: SVERIF R2-1 fresh oracle routes (round 2, scope widened)
- Owner chose option 1: generator may change. Plan: make fresh_points.py call FM.pslq_mp for pslq/find_poly/identify_linear,
  write the route S relation in the upstream (X) column, regenerate the TSV, add a Rust test that checks crate == pslq relation.
- Then mark each statement in docs/sverif/report.md yes or SKIPPED with reason; update followups.md.
- Keep tools/gate.sh green; commit often.
- regenerated TSV with FM.pslq_mp route S in column X; added Rust route-S test; running tests
