# Release 0.1.0: owner checklist

Release 0.1.0 is ready for the owner and is not yet published. This dry run keeps
`publish = false`; it runs no publish command and creates no tag.

## First publish

Run these steps from the repository root. The publish commands below are instructions for
the owner; they were not executed as part of this dry run.

1. Remove `publish = false` from `Cargo.toml`.
2. Run `nice -n 10 tools/gate.sh`; require exit status 0 and the final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and review the package contents.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish`.
6. Tag the published head `v0.1.0` with `git tag v0.1.0`.

## Package contents checked in this dry run

The following is the output of `cargo package --offline --locked --list --allow-dirty`.
The dirty-tree option permits review before the release documentation is committed.
`tests/fixtures/` and `tools/` are both included, as listed below. Cargo also includes
this checklist and the required worker note. Review whether those documents should ship
before publishing; this dry run changes no packaging rules.

<!-- package-list -->

## Open points carried from PLAN.md

The following points from "Not measured or not done in the seed" remain open:

- Float tolerances come from a model of the stated operation order. A different order
  can round differently; the factor 4 of `k` may not cover ill-conditioned Pade cases.
- Speed is not measured.
- No comparison with PARI/GP, fplll or another package (denied or not installed).
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, but no build
  with the 1.85 toolchain has been run.
- No CI workflow file exists; adding one is an owner step.

The separate validation note about PSLQ also remains: different operation orders have
not been measured for identical iteration decisions or relations on every case.

The owner point in "Why this crate" remains open: R4-5, the bigint choice (`dashu` or
`num-bigint`). Release 0.1 uses fixed precision and only `libm`; big integers and big
floats, multi-precision PSLQ and exact bigint LLL wait for that decision.
