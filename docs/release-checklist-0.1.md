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

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-6655a2b21ce440db8515947a643d6d08.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/constants.yaml`
- `spec/contfrac.yaml`
- `spec/identify.yaml`
- `spec/lll.yaml`
- `spec/pade.yaml`
- `spec/pslq.yaml`
- `spec/quadratic.yaml`
- `spec/rational.yaml`
- `src/constants.rs`
- `src/contfrac.rs`
- `src/error.rs`
- `src/float.rs`
- `src/identify.rs`
- `src/lib.rs`
- `src/lll.rs`
- `src/pade.rs`
- `src/pslq.rs`
- `src/quadratic.rs`
- `src/rational.rs`
- `tests/common/mod.rs`
- `tests/constants.rs`
- `tests/contfrac.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/cases_f32.tsv`
- `tests/fixtures.rs`
- `tests/identify.rs`
- `tests/lll.rs`
- `tests/pade.rs`
- `tests/pslq.rs`
- `tests/quadratic.rs`
- `tests/rational.rs`
- `tests/replay_guard.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`

## crates.io package

The `include` key of `Cargo.toml` sets the package files. The gate step
`crates.io package: file list and size` checks the list of `cargo package --list` and the
archive size. Output line of the step on this repository:

    crates.io package: 82 files, archive 169615 bytes

Extra paths (tuple `EXTRA` of the step) and the test that reads each:

- `/PLAN.md`: `tests/doc_examples.rs` (`include_str!("../PLAN.md")`).
- `/docs/guide/**`: `tests/doc_examples.rs` (reads `docs/guide/*.md` and `docs/guide/index.md`).
- `/tools/gate.sh`: `tests/lint_standard.rs` (`include_str!("../tools/gate.sh")`).
- `/tools/lint/**`: `tests/lint_standard.rs` (copies the lint configuration and runs
  `check_lints.py`) and `tests/fn_docs.rs` (runs `tools/lint/check_fn_docs.py`).
- `/.cargo/config.toml`: `tests/lint_standard.rs` (copies it into its test tree).

Because `tools/gate.sh` is a needed extra path, the prerequisite test for a path that is not
allowed uses `docs/release-checklist-0.1.md`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate settings of `ricemath-expmath`, Trusted Publishing: add repository
   `ricemath/ricemath-expmath-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required
   reviewers.
3. Later versions: set `version` in `Cargo.toml`, then push the tag `v<version>`. The
   workflow `.github/workflows/release.yml` publishes nothing for a version that is on
   crates.io.

Proof of the packed files (step 7: `cargo package --allow-dirty --offline`, then
`cargo test --offline` in a copy of `package/ricemath-expmath-0.1.0/` outside the
repository): NOT RUN. The authoring session could not run `cargo package` without an
interactive permission prompt. The owner runs it once and writes the last line of each
command here:

- `cargo package --allow-dirty --offline`: not run.
- `cargo test --offline` in the copy: not run.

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
