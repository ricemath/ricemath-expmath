# demand-bfcd991b: SVERIF R2-1 fresh oracle routes (round 2, scope widened)
- Owner chose option 1: generator may change. Plan: make fresh_points.py call FM.pslq_mp for pslq/find_poly/identify_linear,
  write the route S relation in the upstream (X) column, regenerate the TSV, add a Rust test that checks crate == pslq relation.
- Then mark each statement in docs/sverif/report.md yes or SKIPPED with reason; update followups.md.
- Keep tools/gate.sh green; commit often.
- regenerated TSV with FM.pslq_mp route S in column X; added Rust route-S test; running tests
- sverif 8/8 pass in 0.08 s; fresh 60-digit constant run matched all 12 fixture pairs
- report rows updated (D2.14/15/19, D4.21 yes; D5.5-12, D3.x, D7.3 SKIPPED with reason); followups appended; running gate
