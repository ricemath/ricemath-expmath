# Open items after independent recheck 5

Date: 2027-01-01. Base: `4568085a81c933d0f956c264219a62dd59fae2c1`.
Current grade: **B**. Detailed fresh commands and results are in
[recheck-5.md](recheck-5.md); the current finding ledger is at the end of
[report.md](report.md).

## F2 — B — full-gate validation pending (D7.7)

Given the completed verification documents and the merged repairs, when the
factory runs `tools/gate.sh` with the prescribed run-local temporary/cache
folders, then it must exit 0 and end with `GATE GREEN` before D7.7 can be yes.
The session instructions expressly prohibited that command here. No new code
repair is identified by the focused checks and no historical gate pass is
substituted for the factory result.

The previously failing MATLAB portion was rerun with TMPDIR inside target:
33/33 tests, package 6/6, 3887 replay rows with zero differences, and caller-path
restoration passed with exit 0. This closes the specific failure, while the
whole-gate result remains pending.

## F2 — B — source/inventory limit

Given the missing permitted upstream inventory and source text, when upstream
completeness is assessed, then it must remain unverified and citations must
retain their honest read statuses and missing locators. The repository's
source restrictions and offline operation prevent inventing the missing proof.
This is a retained limit, not a request to use a denied package or source.
D1.13 passes because the limitation is disclosed; it does not certify upstream
public-function completeness.

The existing route map also identifies every unavailable X route and its
reason. Available O/S/P evidence passed again; an O/S call is not a substitute
for an unavailable independent X implementation. D7.3 requires X where
available and therefore remains yes with those limitations disclosed.

## Closed repairs

F1, F3 and F4 are closed by the newly executed Rust, documentation and C/binding
checks. The numerical-edge, relation, constant, binding-status/error/reset,
fresh cgo and run-local MATLAB portions of F2 are closed with fresh evidence.
No follow-up code row is proposed for those repaired gaps. No test is ignored,
no generated fixture was written, and no implementation code changed in this
recheck. The two open F2 items above retain grade B.
