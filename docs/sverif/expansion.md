# Expansion after release 0.1

This is a proposal, not a change to PLAN.md or an authorization to implement it.
Evidence: PLAN.md (Scope, Later, E1–E13), all 14 current spec files,
PROVENANCE.md, src/lib.rs public declarations, and docs/sverif/dod.md (D1, D5–D7).
The inventory is specification-based; no implementation completeness claim is made.
SKIPPED: pinned upstream documentation, adjacent-module names/docstrings and paper/book
text. This session forbids network access and the permitted inputs contain no upstream
inventory. No download was attempted. Upstream function completeness and new upstream
API names remain unverified. Candidate motivations below use repository topics or
explicitly proposed user workflows, not purported findings in unread documentation.

Current specs already cover Farey neighbors, strict simplest-between, quadratic CF,
negative/nth/generalized Pell, Hermite/Smith forms, integer kernels/solves and series
reciprocal/exp/log. These are not new candidates even though PLAN.md's Later paragraph
still excludes normal forms. The extra functions are module APIs; src/lib.rs root
re-exports alone are not a complete inventory. Existing language ports are not additions
in this plan. The done bar (D5.1) records pyo3 as absent/pending.

All sketches use crate Float/Error unless qualified; `Big*`, `Expr`, `Family`,
`TaylorSource` and `CfSource` are conceptual types with no chosen implementation.
An adjacent owner is a recommendation, not a verified catalog assignment: only DISC-2,
D1, D3 and the name linalg-small are available in these inputs.

Source/terms keys, from PROVENANCE.md; no upstream code or source text was read here:

- R: repository specs and mathematical definitions; new implementation under the
  project's MIT OR Apache-2.0 terms, no upstream code to port.
- F: Python fractions/math documentation, pinned 3.14.4, PSF-2.0; oracle only.
- M: mpmath documentation, pinned 1.4.1, BSD-3-Clause; oracle only.
- N: numpy documentation, pinned 2.5.5, BSD-3-Clause; float model/cross-check only.
- S: scipy.interpolate.pade documentation, pinned 1.18.1, BSD-3-Clause; oracle only.
- P: Ferguson, Bailey and Arno (1999); LLL paper (1982); Bailey/Borwein papers;
  Baker/Graves-Morris book, as listed in PROVENANCE.md. Citation only, no copied
  text; unread with missing locators. These are not software licence grants.

No third-party dataset is proposed. Generated fixtures must come from definitions.
Any later formula catalog or constant table needs separate source terms and owner
approval before ingestion. Licence/version entries above are repository records,
not fresh checks of upstream archives. A new source requires a provenance row first.

Sizes below are counts of medium rows, each capped at 40 minutes of model writing
plus separate test time. `B=6–12` means an additional 1–2 rows per done-bar surface:
C, wasm, Go pure, Go cgo, ctypes and pyo3. This is separate from Rust/spec/oracle work;
pyo3 needs an owner decision and is not assumed present. Other existing ports
(Perl, MATLAB, Office.js and XLL) need an explicit release-surface decision and separate
estimates. No binding is silently covered by a core estimate. Deferred research blocks
are discovery rows; their full implementation estimates must wait for discovery.

O means independent exact Python integers/Fractions or mpmath at 60 digits.
X means a second algorithm/library, named per row; exact rows need no float x column.
P means Rust properties. An unavailable X package is disclosed, never counted as pass.
New executable checks must finish under one minute. Every future numerical row needs
separate authorized generator work before fixture replay; rows cannot edit fixtures,
tools or tests/common. Keep no_std, no allocation, checked integers, libm-only,
no new dependencies, no unsafe and the source denylist. Big-number candidates are
blocked on explicit owner approval. No Petri changes, board reads or state files arise.

| ID / kind | Name and Rust signature sketch | Why a user wants it (source) | Source / licence | Oracle routes | Size (m rows) | Needs / ownership / exclusion assessment |
|---|---|---|---|---|---|---|
| C1 Convenience | `cf_terms_ratio(p: i64, q: u32, terms: &mut [i64]) -> Result<(usize, bool), Error>` | Expand a ratio the caller already has without rounding through a float (spec/contfrac formula, proposed workflow). | R, F | O exact Euclid; X independent backward Fraction reconstruction plus canonicality; P determinant/prefix. | Core 1–2; B=6–12. | DISC-2; no new tool/crate; draft cf_terms_ratio.yaml; approve seed-module scope. |
| C2 Convenience | `rational_in_interval(p1: i64, q1: u32, p2: i64, q2: u32) -> Result<(i64, u32), Error>` | Accept exact closed bounds rather than a float midpoint/tolerance or strict bounds (spec/rational and spec/farey). | R, F | O exact candidate comparison; X exhaustive small denominators; P containment/minimality. | Core 1–2; B=6–12. | DISC-2; no new tool/crate; draft rational_in_interval.yaml; choose closed-interval tie rule. |
| C3 Convenience | `pade_eval_many<T: Float>(num: &[T], den: &[T], xs: &[T], out: &mut [T]) -> Result<(), Error>` | Evaluate one fitted rational function at caller sample points (spec/pade, proposed repeated-evaluation workflow). | R, M, N | O 60-digit rational values; X numpy.polyval ratio; P scalar agreement/prefix failure. | Core 1–2; B=6–12. | DISC-2; no new tool/crate; draft pade_eval_many.yaml; choose partial-output contract. |
| C4 Convenience | `pade_eval_derivative<T: Float>(num: &[T], den: &[T], x: T) -> Result<(T, T), Error>` | Get a rational approximant's value and slope for sensitivity or iteration (spec/pade quotient, proposed workflow). | R, M, N, P (Padé book unread) | O 60-digit symbolic coefficient derivative; X numpy.polyval on derivative arrays; P constants/quotient identity. | Core 1–2; B=6–12. | DISC-2; no new tool/crate; draft pade_eval_derivative.yaml; approve overflow and pole contract. |
| C5 Convenience | `pade_from_derivatives<T: Float>(d: &[T], num: &mut [T], den: &mut [T], work: &mut [T]) -> Result<(), Error>` | Avoid confusing derivatives with Taylor coefficients (src/pade.rs Usage). | R, F, M, S | O exact factorial conversion then independent solve; X scipy Padé; P agreement with coefficient input. | Core 1–2; B=6–12. | DISC-2; reserve conversion workspace; cap order and settle factorial overflow first. |
| S1 Sibling | `identify_families<T: Float>(x: T, basis: &[T], families: &[Family], out: &mut [Expr]) -> Result<usize, Error>` | Search formula families beyond linear identification (PLAN scope 3, mpmath identify named there). | R, M, P (Bailey/Borwein unread); future catalog terms need owner check. | O constructed formulas at 60 digits; X mpmath identify only after pinned API verification; P residual/search bounds. | Discovery 1–2; implementation split pending; B additional. | DISC-2; exclusion still holds: expression model, bounded search and false-positive policy missing; caller families avoid bundled data. |
| S2 Sibling | `pslq_precise(x: &[BigFloat], max_coeff: &BigInt, rel: &mut [BigInt]) -> Result<(), Error>` | Resolve relations beyond fixed float precision (PLAN scope 2, deferred D6). | R, M, P (PSLQ paper unread). | O constructed exact relations; X mpmath.pslq; P primitive relation/residual. | Discovery 1–2; implementation split pending; B additional. | DISC-2 atop D1 arithmetic; exclusion still holds: R4-5 unresolved and dependencies/allocation prohibited. |
| S3 Sibling | `lll_exact(basis: &mut [BigInt], dim: usize) -> Result<u32, Error>` | Reduce lattices without the current integer range and floating decisions (PLAN scope 2). | R, F, P (LLL paper unread). | O exact Fractions; X independent exact reduction conditions, no approved external LLL package; P lattice equivalence. | Discovery 1–2; implementation split pending; B additional. | DISC-2 atop D1; exclusion still holds: bigint choice, workspace and growth limits unresolved. |
| S4 Sibling | `bkz(basis: &mut [i64], dim: usize, block: usize, work: &mut [i64]) -> Result<(), Error>` | Request stronger lattice reduction than LLL (PLAN Later). | R; new BKZ literature needs provenance/licence review first. | O exact tiny-block enumeration; X unavailable approved BKZ package; P lattice preservation. | Discovery 1–2; implementation split pending; B additional. | DISC-2 provisionally; exclusion still holds: research, enumeration budget and overflow policy; never use denied lattice packages. |
| S5 Sibling | `constant_precise(c: Constant, out: &mut BigFloat) -> Result<(), Error>` | Obtain constants beyond double-double precision (PLAN scope 4). | R, M; no imported constant table. | O mpmath at requested precision plus guard digits; X independent defining series; P rounding consistency. | Discovery 1–2; implementation split pending; B additional. | D3 constants should own it, DISC-2 delegates after D1 arithmetic; exclusion still holds: bigfloat/dependency decision. |
| S6 Sibling | `generalized_cf<T: Float>(source: &mut impl CfSource<T>, limit: u32, work: &mut [T]) -> Result<T, Error>` | Evaluate function CFs rather than finite simple integer CFs (PLAN Later). | R, M; new function formulas need provenance review. | O independent function values at 60 digits; X second convergent recurrence; P finite truncation identities. | Discovery 1–2; implementation split pending; B additional. | DISC-2 for engine; function families belong to their catalog owners (IDs unavailable); exclusion still holds: convergence/rescaling policy absent. |
| S7 Sibling | `pade_from_function<T: Float>(f: &mut impl TaylorSource<T>, num: &mut [T], den: &mut [T], work: &mut [T]) -> Result<(), Error>` | Start from a function instead of caller coefficients (PLAN Later). | R, M, S, P (Padé book unread). | O analytic Taylor coefficients; X scipy Padé; P polynomial exactness/series residual. | Discovery 1–2; implementation split pending; B additional. | DISC-2 adapter; automatic differentiation engine belongs elsewhere (catalog ID unavailable); exclusion still holds: coefficient source and derivative accuracy unspecified. |
| A1 Adjacent | `series_compose<T: Float>(f: &[T], g: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>` | Substitute one truncated series into another before Padé fitting (spec/series formal-series topic). | R, F, M | O Fraction polynomial composition; X independent sampled/interpolated small polynomials; P identity/associativity to truncation. | Core 2; B=6–12. | DISC-2; no new crate; require g0=0 for formal truncated composition; choose order/work limits. |
| A2 Adjacent | `lll_reduce_with_transform(basis: &mut [i64], dim: usize, transform: &mut [i64]) -> Result<u32, Error>` | Track which original lattice vectors produce a reduced basis (spec/lll lattice-equivalence property). | R, F, P (LLL paper unread). | O exact Fraction decisions with integer transform; X exact U B check and determinant; P unimodularity. | Core 2; B=6–12. | DISC-2; no new crate; fixed 8-by-8 bounds; decide transform overflow and mutation semantics. |
| A3 Adjacent | `solve_rational(a: &[i64], cols: usize, b: &[i64], numer: &mut [i64], denom: &mut [u64]) -> Result<(), Error>` | Solve a small system that has rational but no integer solution (spec/kernel solve_integer domain). | R, F | O Fraction elimination; X exact substitution/rank; P permutation and denominator reduction. | Core 2; B=6–12. | linalg-small recommended, catalog ID unavailable; owner must confirm placement and cross-crate prohibition before any integration. |

The four drafts keep the current spec keys and use `status: proposed`; their fixture
paths and test paths describe future artifacts, not files created or checks passed here.
They require generated O/X evidence and P tests in both float types where applicable.
Use E12 bounds measured from an independent operation-order model, never the crate;
integer results are exact. No reference numbers or new fixtures are included here.

Ranked list (best use/size first; every candidate included). Each line names the
pre-start decision. This ranking is advisory and changes no existing task plan.

1. C1 cf_terms_ratio — draft [cf_terms_ratio.yaml](proposed/cf_terms_ratio.yaml); approve contfrac seed-file access and the proposed q/output checks.
2. C3 pade_eval_many — draft [pade_eval_many.yaml](proposed/pade_eval_many.yaml); accept prefix writes on numerical failure and choose binding batch shapes.
3. C2 rational_in_interval — draft [rational_in_interval.yaml](proposed/rational_in_interval.yaml); approve smallest-numerator ties and acceptance of unreduced endpoints.
4. C4 pade_eval_derivative — draft [pade_eval_derivative.yaml](proposed/pade_eval_derivative.yaml); accept NoValue for nonfinite intermediates even when the exact quotient is finite.
5. C5 pade_from_derivatives — choose conversion workspace, maximum order and input interpretation.
6. A1 series_compose — fix zero-inner-constant restriction, order cap and workspace length.
7. A2 lll_reduce_with_transform — fix transform orientation and partial mutation on overflow.
8. S1 identify_families — choose bounded expression representation and rejection policy; verify pinned upstream documentation first.
9. A3 solve_rational — confirm linalg-small ownership and rational-result normalization.
10. S6 generalized_cf — approve a bounded engine and convergence/rescaling contract before selecting function formulas.
11. S7 pade_from_function — decide whether a coefficient provider meets the intent or a separate differentiation engine is required.
12. S2 pslq_precise — resolve D1/R4-5, permitted dependency and storage model with the owner.
13. S3 lll_exact — resolve bigint storage and checked-growth budgets after D1.
14. S5 constant_precise — confirm D3 ownership, arithmetic backend and correct-rounding promise.
15. S4 bkz — authorize new literature/provenance research and an explicitly bounded enumeration scope.
