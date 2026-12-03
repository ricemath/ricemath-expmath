Previously uncaught: 12; killed by this row: 9; equivalent: 3.

Original locations are from the packet; rational functions moved when other APIs
were added. Tests are in `tests/mutants_2_identify_pade.rs`, using exact mathematics,
error fields, and caller-visible workspace bits. Production code is unchanged.

| Location (original; current if moved) | Mutation | Result and checkable reason |
| --- | --- | --- |
| `identify.rs:84`, `positive_last` | `<` to `<=` | Equivalent: `.find` excludes zero, so the selected integer satisfies `< 0` exactly when it satisfies `<= 0`. |
| `identify.rs:148`, `find_poly` | `<` to `<=` | Killed by `coefficient_limit_one_is_inclusive`: the polynomial of zero succeeds at coefficient limit 1. |
| `identify.rs:148`, `find_poly` | `<` to `==` | Killed by `negative_coefficient_limit_precedes_overflowing_powers`: a negative limit must report `max_coeff` before overflowing powers reach PSLQ's finite-input check. |
| `identify.rs:216`, `identify_linear` | `<` to `<=` | Killed by `coefficient_limit_one_is_inclusive`: the unit relation for zero succeeds at limit 1. |
| `identify.rs:216`, `identify_linear` | `<` to `==` | Killed by `coefficient_limit_one_is_inclusive`: replacing `< 1` with `== 1` rejects the valid coefficient limit 1. |
| `pade.rs:160`, `eliminate` | `>` to `>=` | Killed by `pade_keeps_first_pivot_on_equal_magnitudes`: equal leading entries retain the first row in the caller's workspace. |
| `pade.rs:168`, `eliminate` | `!=` to `==` | Killed by `pade_swaps_a_strictly_larger_pivot`: the larger second-row pivot must move to the workspace's first row. |
| `pade.rs:169`, `eliminate` | `*` to `+` | Killed by `pade_swaps_a_strictly_larger_pivot`: the changed split leaves no full second row, skips the swap, and changes the workspace. |
| `pade.rs:169`, `eliminate` | `*` to `/` | Killed by `pade_swaps_a_strictly_larger_pivot`: the changed split leaves no first row, skips the swap, and changes the workspace. |
| `rational.rs:111`; now `:231:49`, `best_rational` | `<` to `<=` | Equivalent: the only changed comparison is equal candidate tuples, which return identical numerator and denominator through either branch. |
| `rational.rs:111`; now `:231:49`, `best_rational` | `<` to `==` | Equivalent: at an exact distance tie the last convergent has the smaller denominator (or the smaller integer when both denominators are 1), so the tuple comparison never selects the semiconvergent. |
| `rational.rs:168`; now `:288:25`, `rational_within` | `+` to `-` | Killed by `interval_integer_nearest_to_center_can_round_up`: an interval containing both 0 and 1 around 3/4 must choose 1. |

The best-rational tie argument uses the adjacent candidates' determinant magnitude
1: their midpoint has reduced denominator `2*q*q1`; for a binary input, both
coprime candidate denominators must therefore be powers of two, so one is 1.
A midpoint between an integer and its neighbor with denominator `q > 1` has that
integer as the last convergent: the reciprocal of the fractional distance is
`2*q`, so the neighbor's denominator exceeds the bound when that step is rejected.
For two integers, floor division makes the last convergent the smaller integer.
Thus the original strict tuple comparison is false at every reachable distance tie.

Timeout review: `rational.rs:192` (now `:312:21`), `simplest`, `<` to `>`.
The `loop` has no iteration counter or explicit iteration limit. The real method
terminates by Euclidean descent and terminal tests; the changed comparison removes
the interval-crossing terminal case and can continue outside the descent invariant.
Production code is unchanged; this unbounded mutated loop needs owner follow-up.

Validation: cargo-mutants 27.1.0 was run with the packet's unrestricted command
before and after the test additions; both broad passes were interrupted because
440 candidates could not finish within the session budget. The second output
uses `target/mutants-identify-pade-rerun` because the interrupted first pass held
its output lock. Every observed broad-pass MISSED entry is included above.
A separate scan selects all twelve listed locations/operators plus the listed
timeout, without changing mutation operators or the tested package.
The focused scan completed: 13 tested, 9 caught, 3 missed (the equivalents above),
and 1 timeout at `simplest:312:21` after 103 seconds. Its exit code was 3 because
of the expected equivalent misses and timeout. All six new tests finish well under
five seconds; the timeout is solely the intentionally mutated loop.

The unchanged `tools/gate.sh` exited 0 with final line `GATE GREEN`, using writable
XDG, Go, and golangci-lint caches under `target/` after the default staticcheck
cache proved read-only. Standard and no_std tests, lint, cross builds, C checks,
and Perl checks passed.
