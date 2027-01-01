# Independent recheck 5 evidence

Date: 2027-01-01. Supplied base: `4568085a81c933d0f956c264219a62dd59fae2c1`.
Execution started at `2dc937503336401c4effa1192d9540ce5396d350`, the checkout
containing the launcher-merged repairs. This recheck changes verification documents
only, plus its required worker notes and changelog part. No numerical code,
fixture, dependency, source permission or test assertion is changed.

Commands below ran from the repository root unless explicitly stated otherwise.
Every reported test command exited 0. Build prerequisites are separate from test
execution time. The full gate was expressly prohibited in this session; it is
reserved for factory merge validation. A focused check is not a full-gate pass. No `GATE GREEN` result is claimed.

## Rust, C and documentation witnesses

```sh
nice -n 10 cargo test --offline --locked -j 2 --test sverif --test doc_examples --test fn_docs
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-expmath-capi --test replay
python3 -I tools/check_specs.py
python3 -I tools/check_fixtures.py
python3 -I tools/parts.py --check
```

Results: sverif 12 passed, 0 failed, 0 ignored (0.06 s); doc_examples 31
passed (0.05 s); fn_docs 7 passed (0.52 s); C replay 8 passed (0.07 s).
Specs: 15 specs, 32 functions, 32 implemented, all consistent. Fixtures: all
four manifest entries match. Parts: six joined files consistent.

F1's `dyadic_round_trips` runs normally and passes. F3's current documentation
witnesses pass; `plan_acknowledges_present_matrix_and_binding_surfaces` also
passes. F4's `extensions_fresh_points_after_error` and
`extensions_independent_replay` pass. C replay additionally passes
`header_constants_layout_and_version`, `header_detail_layout_and_widths` and
`error_then_success_with_separate_outputs`.

The historical `tools/check_fn_docs.py` command is absent in this checkout;
the current `fn_docs` Rust test target above supplies executable checker evidence.
`mw-test tests/sverif.rs` failed before test execution: it selected zero files
and supplied `--collect-only` to Cargo, which rejected that argument. The direct
focused Cargo command above executed the requested tests successfully.

Native prerequisites and C smoke:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-expmath-capi -p ricemath-expmath-wasm
mkdir -p target/capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
python3 -I tools/gen_capi.py --check
```

Build and header check passed. C smoke printed `155 checks`.

## Binding repairs

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-expmath-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm target/wasm/ricemath_expmath_wasm.wasm
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-expmath-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/check-types.mjs
nice -n 10 node wasm/tests/replay.mjs
```

Types: 3 value exports, 28 Functions members. Replay: 3887 fixture rows with
equal bits, 84 fresh f64 rows equal column O to the row bound. Error contracts
passed in both precisions, including malformed dispatch and success reset.
Native-only null/panic/unknown statuses remain declared constants; no unsafe
public trigger is required or claimed.

From `go/`:

```sh
nice -n 10 env GOMAXPROCS=2 GOPROXY=off GOTOOLCHAIN=local go test -p 2 -count=1 -tags ricemath_capi -run 'TestFresh|TestErrorDetailsAndReset' ./...
```

Pure Go passed (0.005 s), cgo passed (0.006 s); the internal fixture helper has
no test files. `-count=1` prevents a cached test result. Fresh f64 points,
`TestFreshErrorContract`, `TestFreshPointsCgo` and `TestErrorDetailsAndReset`
supply the numerical and error/reset evidence for D5.7–D5.9.

```sh
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so" nice -n 10 python3 -m pytest -q -p no:cacheprovider python/tests/test_fresh_points.py
```

Four cases passed (0.09 s), covering fresh points, both-precision error detail
and success after failure, and the isolated missing-library override.

## Run-local MATLAB regression

```sh
mkdir -p target/matlab target/sverif-tmp
cp target/wasm/fixture_results.tsv target/matlab/fixture_results.tsv
CFLAGS="-std=c99 -Wall -Wextra -Werror" nice -n 10 mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_expmath_mex.mex
TMPDIR="$PWD/target/sverif-tmp" RICEMATH_EXPMATH_RESULTS="$PWD/target/matlab/fixture_results.tsv" nice -n 10 octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); before = path(); failures = run_tests(); assert(path(), before); exit(failures)"
```

Passed: docs 2/2, errors 2/2, part1 9/9, package 6/6, replay 2/2, shapes
12/12: 33 total. Replay: 3887 rows, zero differences. Constants are not exposed
by this MATLAB replay and were reported missing, not counted as replayed.
Caller-path equality assertion passed. The package help-cache warning and Octave
shutdown diagnostics did not change exit 0. The six package cases retain
rejection of tracked-source output, target-like prefixes, parent traversal and
symlink escape. This closes the observed package failure, not D7.7's full gate.

## Independent oracle recheck without writing generated data

`python3 -I -c 'import mpmath'` succeeded; no fallback interpreter was needed.
Installed versions: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3. These are not the
pinned versions recorded in the generated header. The existing
`sverif::fresh_points_record_the_pinned_oracle` checks that header and passed;
it does not prove that this session used those pinned versions.

This command re-executes all available fresh-point reference routes and checks
the complete encoded values, bounds and route-S outputs against the saved rows.
It calls the oracle only; it does not call the crate or write generated files.

```sh
nice -n 10 python3 -I - <<'PY'
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location('fresh', 'tools/sverif/fresh_points.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
rows = [r.split('\t') for r in Path('tests/sverif/generated/fresh_points.tsv').read_text().splitlines() if not r.startswith('#')]
count = 0
with m.mp.workdps(60):
    for t, precision in ((m.np.float64, 'f64'), (m.np.float32, 'f32')):
        actual = m.cases(t)
        saved = [r for r in rows if r[0] == precision]
        assert len(actual) == len(saved)
        for (fn, args, values, scale, k, route), r in zip(actual, saved, strict=True):
            assert fn == r[1]
            assert [str(a) for a in args] == r[2:2 + len(args)]
            assert [str(v) if isinstance(v, int) else format(float(v), '.17g') for v in values] == r[9].split(',')
            assert str(scale) == r[10] and str(k) == r[11]
            assert ('-' if route is None else ','.join(map(str, route))) == r[12]
            count += 1
print('independent oracle reproduced', count, 'rows; no generated file written')
PY
```

Output: `independent oracle reproduced 168 rows; no generated file written`.

The following separately rechecks all 12 constant definitions by routes O/S and
the saved f64 hi/lo pairs, at 60 decimal digits. Rust's constant witness above
checks crate outputs against those pairs and the f32 rounding bound.

```sh
nice -n 10 python3 -I - <<'PY'
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location('fresh', 'tools/sverif/fresh_points.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
rows = [r.split('\t') for r in Path('tests/fixtures/cases.tsv').read_text().splitlines() if r.startswith('constant_dd\t')]
with m.mp.workdps(60):
    for name in dict.fromkeys(r[1] for r in rows):
        o = m.FM.constant_o(name)
        s = m.FM.constant_s(name)
        assert abs(o - s) <= m.mp.mpf('1e-55') * abs(o), name
        pair = m.FM.dd_split(o)
        expected = tuple(float(r[5]) for r in rows if r[1] == name)
        assert tuple(v.hex() for v in pair) == tuple(v.hex() for v in expected), name
print('constants: 12 independent O/S definitions and hi/lo pairs reproduced at 60 digits')
PY
```

These allowed package calls establish numerical evidence. They do not establish
upstream public-function completeness, read an upstream paper, or manufacture
an unavailable route X. The existing route map retains its unavailable entries.

## Document checks

`python3 -I tools/lint/check_lints.py` passed (two baseline exceptions, unchanged).
`nice -n 10 sh tools/lint.sh matlab` passed. The report consistency check verifies
that F1/F3/F4 are closed, both open ledger items have grade B, the last line
assigns B, D7.7 is the sole non-yes statement, and follow-ups name those same
open items. Both Python snippets above were executed again directly from this
document to verify that the recorded commands reproduce their stated output.
The first draft consistency check caught a missing explicit GATE GREEN
disclosure in this evidence page; the disclosure was added before rerunning.
