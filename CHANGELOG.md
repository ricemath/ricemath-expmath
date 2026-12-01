# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 in `tools/lint/`).
- Shared API: the sealed `Float` trait (f32, f64, libm, `from_i64`, `round_to_i64`, `floor`) and
  `Error` with its helpers.
- `contfrac::cf_terms` (the exact continued fraction of a float), `contfrac::convergents` and
  `contfrac::cf_value`, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 12 functions (rational approximation, sqrt periods and Pell,
  Pade, PSLQ, LLL, constants, identification); fixtures for all 15 functions from exact integer
  arithmetic and an mpmath oracle at 60 digits, an independent route for each, and numpy, scipy or
  standard-library values; tolerance factors and case selection from a float model of the stated
  operations; fixture and spec checks in the gate.
