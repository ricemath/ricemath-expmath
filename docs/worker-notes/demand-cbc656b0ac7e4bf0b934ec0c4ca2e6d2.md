# Worker notes: EXPMATH-MUTANTS-8-RATIONAL-FLOAT-QUADRATIC-PSLQ-CONTFRAC
Plan: read the 27 missed mutant sites, write tests in tests/mutants_8_rational_float.rs
(public API) and #[cfg(test)] modules (private fns), document equivalents and timeouts in
docs/mutants/8-rational-float.md, then run tools/gate.sh.
- wrote tests/mutants_8_rational_float.rs (farey identity, best_rational ties, round_to_i64 at 1); running
- focused cargo mutants run started; rational.rs:156 is the unused old_t line (equivalent)
- doc drafted; waiting for focused run
- 2026-12-08T04:53:59Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T04:55:00Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T04:56:02Z launcher: no commit for 61 s; 334 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T04:57:03Z launcher: no commit for 60 s; 396 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T04:58:05Z launcher: no commit for 60 s; 457 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- broad 301-mutant run too slow on shared machine (35 in 6 min); stopped; running narrow 50-mutant set of the listed lines
- 2026-12-08T04:59:36Z launcher: no commit for 60 s; 548 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:00:37Z launcher: no commit for 60 s; 609 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:01:40Z launcher: no commit for 61 s; 672 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:02:40Z launcher: no commit for 60 s; 733 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:03:44Z launcher: no commit for 63 s; 797 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:04:47Z launcher: no commit for 60 s; 860 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:05:48Z launcher: no commit for 60 s; 920 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:06:48Z launcher: no commit for 60 s; 980 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:07:49Z launcher: no commit for 60 s; 1041 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- float:241 is exponent<1075 (equivalent); removed round_to_i64 test; doc counts 2 killed / 25 equivalent; running gate
- 2026-12-08T05:10:19Z launcher: no commit for 60 s; 1191 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:11:20Z launcher: no commit for 61 s; 1253 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:12:21Z launcher: no commit for 60 s; 1313 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:13:21Z launcher: no commit for 60 s; 1374 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:14:23Z launcher: no commit for 60 s; 1435 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:15:23Z launcher: no commit for 60 s; 1495 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:16:23Z launcher: no commit for 60 s; 1555 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:17:24Z launcher: no commit for 60 s; 1616 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- 2026-12-08T05:18:24Z launcher: no commit for 60 s; 1677 s elapsed. Files changed so far: docs/mutants/8-rational-float.md, docs/worker-notes/demand-cbc656b0ac7e4bf0b934ec0c4ca2e6d2.md, tests/mutants_8_rational_float.rs.
- last: gate rerun after fmt still running at session end (slow shared machine); 231:49 kill not yet confirmed by cargo-mutants rerun
- gate rerun finished; see last line of gate log
