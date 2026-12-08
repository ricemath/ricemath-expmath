# Worker notes: EXPMATH-MUTANTS-8-RATIONAL-FLOAT-QUADRATIC-PSLQ-CONTFRAC
Plan: read the 27 missed mutant sites, write tests in tests/mutants_8_rational_float.rs
(public API) and #[cfg(test)] modules (private fns), document equivalents and timeouts in
docs/mutants/8-rational-float.md, then run tools/gate.sh.
- wrote tests/mutants_8_rational_float.rs (farey identity, best_rational ties, round_to_i64 at 1); running
- focused cargo mutants run started; rational.rs:156 is the unused old_t line (equivalent)
- doc drafted; waiting for focused run
