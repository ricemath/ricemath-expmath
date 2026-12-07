"""Generate independent release audit cases; never call the crate or inspect upstream source."""

import argparse
import importlib
import sys
from collections.abc import Callable
from datetime import UTC, datetime
from fractions import Fraction
from itertools import chain
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
FM, GF, NF, KE, QC, PG, SE, GFIX = ( importlib.import_module(n) for n in ( "formulas", "gen_farey",
        "gen_normal_forms",
        "gen_kernel",
        "gen_quadratic_cf",
        "gen_pell_general",
        "gen_series",
        "gen_fixtures",
    )
)
mp = GFIX.mpmath


def existing(t: type) -> set:
    """Collect full input tuples rounded to the tested precision."""
    return { (v[0], tuple(float(t(float(a))) for a in v[2].split(",")))
        for p in (ROOT / "tests/fixtures").glob("cases*.tsv")
        for line in p.read_text().splitlines()
        if not line.startswith(("#", "function"))
        for v in (line.split("\t"),)
        if v[2] != "-"
    }


def cases(t: type) -> list:
    """Draw signed dyadics, integer families and near-boundary inputs independently."""
    result = []
    def add( fn: str, args: list, values: list, model: list | None = None,
        upstream: list | None = None,
    ) -> None:
        scale = max(abs(float(v)) for v in values) if model is not None else 0
        k = 16
        if model is not None and scale:
            err = max( float(abs(mp.mpf(float(m)) - o)) for m, o in zip(model, values, strict=True)
            )
            while k < 4 * err / (float(np.finfo(t).eps) * scale):
                k *= 2
        result.append((fn, args, values, scale, k, upstream))
    for j in (11, 19, 27):
        x = float(t(j / 16) if j == 11 else
                  t(2.0**-62 * 1.5) if j == 19 else np.nextafter(t(2.0**62), t(0)))
        n, done, terms = FM.cf_terms_exact(x, 64)
        assert FM.cf_terms_mp(x, 64) == (n, done, terms)
        add("cf_terms", [x, 64], [n, int(done), *terms])
        terms = [j, 3, 7, 2]
        ps, qs = FM.convergents_exact(terms)
        add("convergents", terms, [*ps, *qs])
        value = GFIX.mp_exact(FM.cf_fraction(terms))
        add( "cf_value", terms, [value], [FM.cf_value_model(terms, t)], [ps[-1] / qs[-1]] )
        x = float(t(j / 16))
        for signed in (x, -x):
            a = FM.best_rational_exact(signed, 23)
            assert a == FM.best_rational_brute(signed, 23)
            add("best_rational", [signed, 23], list(a))
        a = FM.rational_within_exact(x, 1 / 128)
        assert a == FM.rational_within_brute(x, 1 / 128)
        add("rational_within", [x, 1 / 128], list(a))
        a = GF.neighbors_exact(j, 31, 47)
        assert a == GF.neighbors_brute(j, 31, 47)
        add("farey_neighbors", [j, 31, 47], [*a[0], *a[1]])
        a = GF.between_exact(j, 31, j + 1, 31)
        assert a == GF.between_brute(j, 31, j + 1, 31)
        add("simplest_between", [j, 31, j + 1, 31], list(a))
        quadratic(j, add)
        c = [float(t(v)) for v in (1, j / 16, 1 / 8, -1 / 32, 1 / 64)]
        o, d = FM.pade_mp(c, 2, 2)
        m, md = FM.pade_model(c, 2, 2, t)
        a, b = FM.pade_scipy(c, 2, 2)
        add("pade", [3, 3, *c], [*o, *d], [*m, *md], [*a, *b])
        args = [1, j / 16, 1, -1 / 8, 3 / 16]
        v = Fraction( 1 + Fraction(j, 16) * Fraction(3, 16), 1 - Fraction(1, 8) * Fraction(3, 16) )
        add( "pade_eval", args, [GFIX.mp_exact(v)],
            [FM.pade_eval_model(args[:2], args[2:4], args[4], t)],
            [float(v)],
        )
        for kind in ("reciprocal", "exp", "log"):
            f = [j / 16, 1 / 8, -1 / 16, 1 / 32]
            add("series_" + kind, f, SE.oracle(f, kind), SE.model(f, kind, t))
        relations(j, t, add)
        matrices(j, add)
    return result


def route_s(values: list[float], t: type) -> list[int]:
    """Route S: mpmath.pslq at 60 digits on the inputs rounded to the tested precision."""
    rel = FM.pslq_mp([mp.mpf(float(t(v))) for v in values], 1000)
    assert rel is not None, values
    return rel


def relations(j: int, t: type, add: Callable[..., None]) -> None:
    """Cross-check integer relations: route O by formula, route S (mpmath.pslq) in column X."""
    rel = route_s([j, 32], t)
    assert rel == [32, -j], rel
    add("pslq", [j, 32], [32, -j], upstream=rel)
    rel = route_s([1, j / 32], t)
    rel = [-c for c in rel] if next(c for c in reversed(rel) if c) < 0 else rel
    assert rel == [-j, 32], rel
    add("find_poly", [j / 32], [-j, 32], upstream=rel)
    rel = route_s([j / 16, 2], t)
    assert rel == [32, -j], rel
    add("identify_linear", [j / 16, 2], [32, -j], upstream=rel)


def quadratic(j: int, add: Callable[..., None]) -> None:
    """Cross-check integer quadratic families."""
    n = j * j + 1
    root, period, terms = FM.sqrt_cf_exact(n, 64)
    assert FM.sqrt_cf_mp(n) == (root, period, terms)
    add("sqrt_cf", [n, 64], [root, period, *terms])
    add("pell", [n], list(FM.pell_exact(n)))
    for fn, args in ( ("quadratic_cf", (0, 1, n, 64)), ("pell_negative", (n,)),
        ("pell_nth", (n, 2)),
    ):
        error, values = QC.evaluate(fn, args)
        assert error == "-"
        add(fn, list(args), values)
    for fn, args in (("pell_general", (n, -1, 8)), ("pell_general_next", (n, j, 1))):
        error, values = PG.evaluate(fn, args)
        assert error == "-"
        add(fn, list(args), values)


def flat(rows: list) -> list:
    """Flatten integer matrix rows."""
    return list(chain.from_iterable(rows))


def matrices(j: int, add: Callable[..., None]) -> None:
    """Cross-check matrix families."""
    basis = [[j, 1], [1, 4]]
    reduced, swaps, distance = FM.lll_run(basis, exact=True)
    assert distance > 1e-9
    FM.lll_check(basis, reduced)
    add("lll_reduce", [2, *flat(basis)], [swaps, *flat(reduced)])
    for fn in ("hermite_normal_form", "smith_normal_form"):
        a = [row.copy() for row in basis]
        if fn == "hermite_normal_form":
            rank = NF.hnf_o(a, 2)
            values = [rank, *flat(a)]
        else:
            rank, diag = NF.smith_o(a, 2)
            assert (rank, diag) == NF.smith_x(basis, 2)
            values = [rank, *diag]
        add(fn, [2, *flat(basis)], values)
    add("integer_kernel", [2, *flat(basis)], KE.oracle(basis, [], solve=False))
    rhs = [sum(row) for row in basis]
    add("solve_integer", [2, *flat(basis), *rhs], KE.oracle(basis, rhs, solve=True))


def main() -> None:
    """Write only generated audit data, with independently measured bounds."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path, help="Source reading is prohibited")
    if parser.parse_args().upstream_src:
        parser.error("PROVENANCE permits package calls, not upstream source reading")
    stamp = datetime.now(UTC).date()
    scipy = importlib.import_module("scipy")
    rows = [(f"# generator: tools/sverif/fresh_points.py {stamp}; python "
             f"{sys.version.split()[0]}, mpmath {mp.__version__}, numpy {np.__version__}, "
             f"scipy {scipy.__version__}")]
    with mp.workdps(60):
        for t, precision in ((np.float64, "f64"), (np.float32, "f32")):
            old = existing(t)
            for fn, args, values, scale, k, upstream in cases(t):
                assert (fn, tuple(float(t(v)) for v in args)) not in old, (fn, args)
                encoded = [ str(v) if isinstance(v, int) else format(float(v), ".17g")
                    for v in values
                ]
                suffix = "-" if upstream is None else ",".join(map(str, upstream))
                fields = [precision, fn, *map(str, args), *["-"] * (7 - len(args)),
                          ",".join(encoded), str(scale), str(k), suffix]
                rows.append("\t".join(fields))
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text( "\n".join(rows) + "\n" )


if __name__ == "__main__":
    main()
