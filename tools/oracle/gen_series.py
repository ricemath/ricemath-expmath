"""Generate series data using exact composition, SciPy matrices, and a rounding model."""

import argparse
import importlib
import math
import platform
from fractions import Fraction
from pathlib import Path

import numpy as np

# Oracle packages live in the separate oracle Python environment.
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
linalg = importlib.import_module("scipy.linalg")


def oracle(f: list[float], kind: str) -> list:
    """Compose powers of the zero-constant part using exact rational arithmetic."""
    n = len(f)
    a = [Fraction(v) for v in f]
    h = [Fraction(0), *[v if kind == "exp" else v / a[0] for v in a[1:]]]
    power = [Fraction(1), *[Fraction(0)] * (n - 1)]
    result = [Fraction(0)] * n
    for j in range(n):
        weight = (
            Fraction(1, math.factorial(j))
            if kind == "exp"
            else Fraction((-1) ** j)
            if kind == "reciprocal"
            else Fraction((-1) ** (j + 1), j)
            if j
            else Fraction(0)
        )
        result = [v + weight * p for v, p in zip(result, power, strict=True)]
        power = [
            sum((power[k] * h[i - k] for k in range(i + 1)), Fraction(0))
            for i in range(n)
        ]
    values = [mp.mpf(v.numerator) / v.denominator for v in result]
    if kind == "exp":
        return [v * mp.exp(f[0]) for v in values]
    if kind == "reciprocal":
        return [v / mp.mpf(f[0]) for v in values]
    values[0] = mp.log(f[0])
    return values


def model(f: list[float], kind: str, t: type) -> list:
    """Measure rounding in the prescribed recurrence, using numpy scalars throughout."""
    a = [t(v) for v in f]
    if kind == "reciprocal":
        g = [t(1) / a[0]]
    elif kind == "exp":
        g = [t(np.exp(a[0]))]
    else:
        g = [t(np.log(a[0]))]
    for i in range(1, len(f)):
        s = t(0)
        for k in range(1, i if kind == "log" else i + 1):
            if kind == "reciprocal":
                term = a[k] * g[i - k]
            elif kind == "exp":
                term = (t(k) * a[k]) * g[i - k]
            else:
                term = (t(k) * g[k]) * a[i - k]
            s = s + term
        if kind == "reciprocal":
            g.append(-s / a[0])
        elif kind == "exp":
            g.append(s / t(i))
        else:
            g.append((a[i] - s / t(i)) / a[0])
    return g


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dest = Path(__file__).resolve().parents[2] / "tests" / "data"
    with mp.workdps(60):
        for t, name in ((np.float64, "series.tsv"), (np.float32, "series_f32.tsv")):
            cases = [
                (f"n{n}_c{c}", [c, *[((k % 5) - 2) / 10 for k in range(1, n)]])
                for n in (1, 8, 16)
                for c in (0.5, 1.0, 3.0)
            ] + [
                ("maximum", [1.0, *[(-1.0) ** k / 8 for k in range(1, 32)]]),
                ("geometric", [1.0, -1.0, *[0.0] * 14]),
                ("zero_tail", [1.0, *[0.0] * 7]),
            ]
            eps = float(np.finfo(t).eps)
            rows = [
                f"# tools/oracle/gen_series.py version 1.0; date {date}; precision 60 digits",
                (
                    f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                    f"numpy {np.__version__}; scipy {scipy.__version__}; type {t.__name__}"
                ),
                "# args: out length, f coefficients; increasing powers; errors validate in order.",
                "# Bound: |y-o| <= k eps scale; eps = 2^-52 (f64), 2^-23 (f32).",
                "# scale = largest |o| of the case; k = power of 2 >= max(16, 4 model errors).",
                "# X: scipy.linalg inv/expm/logm of lower triangular Toeplitz f, first column.",
                "# X bound: |y-x| <= k eps scale + |x-o|. Inputs rounded to the file type.",
                "function\tcase\targs\tindex\terror\to\tscale\tk\tx",
            ]
            for kind in ("reciprocal", "exp", "log"):
                fn = f"series_{kind}"
                for case, raw in cases:
                    f = [float(t(v)) for v in raw]
                    o = oracle(f, kind)
                    g = model(f, kind, t)
                    matrix = linalg.toeplitz(f, [f[0], *[0.0] * (len(f) - 1)])
                    operation = {
                        "reciprocal": linalg.inv,
                        "exp": linalg.expm,
                        "log": linalg.logm,
                    }[kind]
                    x = operation(matrix)[:, 0]
                    assert np.all(np.isfinite(x))
                    assert not np.iscomplexobj(x)
                    scale = max(abs(float(v)) for v in o)
                    args = ",".join(map(repr, [len(f), *f]))
                    for i, value in enumerate(o):
                        err = float(abs(mp.mpf(float(g[i])) - value))
                        if scale:
                            err /= eps * scale
                        else:
                            assert err == 0
                        k = 16
                        while k < 4 * err:
                            k *= 2
                        rows.append(
                            "\t".join(
                                map(
                                    str,
                                    [
                                        fn,
                                        case,
                                        args,
                                        i,
                                        "-",
                                        float(value),
                                        scale,
                                        k,
                                        float(x[i]),
                                    ],
                                )
                            )
                        )
                errors = [
                    ("empty_out", 0, [], "invalid:out"),
                    ("long_out", 33, [], "invalid:out"),
                    ("empty_f", 1, [], "invalid:f"),
                    ("short_f", 2, [1.0], "invalid:f"),
                    ("nan", 2, [1.0, math.nan], "invalid:f"),
                    ("infinity", 1, [math.inf], "invalid:f"),
                    ("negative_infinity", 1, [-math.inf], "invalid:f"),
                ]
                tiny = float(np.nextafter(t(0), t(1)))
                if kind == "exp":
                    errors += [
                        ("overflow", 1, [1000.0], "no_value"),
                        (
                            "later_overflow",
                            2,
                            [1.0, float(np.finfo(t).max)],
                            "no_value",
                        ),
                    ]
                else:
                    errors += [
                        ("zero", 1, [0.0], "invalid:f"),
                        ("negative_zero", 1, [-0.0], "invalid:f"),
                    ]
                    errors += (
                        [("overflow", 1, [tiny], "no_value")]
                        if kind == "reciprocal"
                        else [
                            ("negative", 1, [-1.0], "invalid:f"),
                            ("overflow", 2, [tiny, 1.0], "no_value"),
                        ]
                    )
                for case, n, f, error in errors:
                    args = ",".join(map(repr, [n, *f]))
                    rows.append(f"{fn}\t{case}\t{args}\t0\t{error}\t-\t-\t-\t-")
            (dest / name).write_text("\n".join(rows) + "\n", encoding="utf-8")
