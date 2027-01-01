"""Check type dispatch against the shared number-form list and unchanged plain ABI."""

import ast
import copy
import csv
import inspect
import re
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathexpmath as rm
import pytest
from pyrmathexpmath._forms import FORMS
from pyrmathexpmath._functions import PUBLIC


def test_ratio_dispatch() -> None:
    """Given exact inputs, when called, then rational results stay fractions."""
    assert rm.best_rational(Fraction(11, 4), 100) == Fraction(11, 4)
    assert isinstance(rm.best_rational(2, 100), Fraction)
    assert rm.rational_within(Fraction(11, 4), Fraction(1, 8)) == Fraction(8, 3)


def test_integer_precision_and_bool() -> None:
    """Given lossy integers or bools, when dispatched, then conversion fails."""
    for value in (2**53 + 1, Fraction(2**53 + 1)):
        with pytest.raises((ValueError, OverflowError)):
            rm.cf_terms(value, [0] * 4)
    with pytest.raises(TypeError):
        rm.best_rational(x=True, max_den=100)


# These are ABI exclusions, each explained in the Number types section.
_EXCLUDED = {
    "batch_kernel",
    "pade_eval_batch",
    "series_reciprocal_batch",
    "constant",
    "constant_dd",
}


def _rows() -> list[dict[str, str]]:
    """Read the authoritative manifest, including any functions added later."""
    root = Path(__file__).resolve().parents[2]
    with (root / "docs/number-forms.tsv").open() as source:
        return list(csv.DictReader(source, delimiter="\t"))


def _example(text: str) -> list:
    """Translate the manifest's literal Rust example into fresh Python arguments."""
    text = re.sub(r"&(mut )?", "", text).replace("_f64", "")
    text = re.sub(
        r"\[([^][]+); (\d+)\]", lambda m: repr([ast.literal_eval(m[1])] * int(m[2])), text
    )
    return ast.literal_eval("[" + text + "]")


def test_manifest_coverage() -> None:
    """Given each listed form, then a binding or a technical page reason exists."""
    page = (Path(__file__).resolve().parents[1] / "README.md").read_text()
    for row in _rows():
        name = row["function"]
        if name in _EXCLUDED:
            assert name in page or name == "batch_kernel"
            continue
        assert callable(getattr(rm, name))
        if row["f32"] != "-":
            assert callable(getattr(rm, name + "_f32"))
        if row["ratio"] != "-" or row["integer"] != "-":
            assert name in FORMS
            if not FORMS[name][1]:
                assert name in page
                assert "no ratio" in page
        if name in FORMS:
            assert set(FORMS[name][0]) <= set(inspect.signature(getattr(rm, name)).parameters)


@pytest.mark.parametrize(
    "row", [r for r in _rows() if r["example"] and r["function"] not in _EXCLUDED]
)
def test_manifest_examples(row: dict[str, str]) -> None:
    """Given each manifest example, then every carried form agrees with its plain call."""
    name = row["function"]
    arguments = _example(row["example"])
    expected_args = copy.deepcopy(arguments)
    expected = PUBLIC[name](*expected_args)
    actual_args = copy.deepcopy(arguments)
    assert getattr(rm, name)(*actual_args) == expected
    assert actual_args == expected_args
    if row["f32"] != "-":
        single_args = copy.deepcopy(arguments)
        expected_args = copy.deepcopy(arguments)
        assert getattr(rm, name + "_f32")(*single_args) == PUBLIC[name + "_f32"](*expected_args)
        assert single_args == expected_args
    reals, ratio, _ = FORMS.get(name, ({}, False, False))
    if ratio:
        parameters = list(inspect.signature(getattr(rm, name)).parameters)
        for kind in (Fraction, int):
            exact_args = copy.deepcopy(arguments)
            for key in reals:
                index = parameters.index(key)
                exact_args[index] = (
                    max(1, int(exact_args[index])) if kind is int else kind(exact_args[index])
                )
            plain_args = copy.deepcopy(exact_args)
            for key in reals:
                index = parameters.index(key)
                plain_args[index] = float(plain_args[index])
            expected = PUBLIC[name](*plain_args)
            actual = getattr(rm, name)(*exact_args)
            if name in {"best_rational", "rational_within"}:
                assert isinstance(actual, Fraction)
                assert isinstance(expected, tuple)
                assert actual == Fraction(*expected)
            else:
                assert actual == expected
            assert exact_args == plain_args


def test_numpy_selection() -> None:
    """Given f32 scalar or array inputs, then dispatch uses the explicit f32 function."""
    np = pytest.importorskip("numpy")
    for row in _rows():
        name = row["function"]
        if not row["example"] or name not in FORMS:
            continue
        args = _example(row["example"])
        parameters = list(inspect.signature(getattr(rm, name)).parameters)
        for key, sequence in FORMS[name][0].items():
            index = parameters.index(key)
            args[index] = (
                [np.float32(v) for v in args[index]] if sequence else np.float32(args[index])
            )
        expected_args = copy.deepcopy(args)
        assert getattr(rm, name)(*args) == getattr(rm, name + "_f32")(*expected_args)
        assert args == expected_args


def test_mixed_inputs_and_limits() -> None:
    """Given mixed inputs and conversion limits, then dispatch preserves or rejects them."""
    assert rm.rational_within(2, 0.125) == rm.rational_within(2.0, 0.125)
    assert rm.rational_within(Fraction(11, 4), 0.125) == rm.rational_within(2.75, 0.125)
    with pytest.raises(OverflowError):
        rm.rational_within(2**53 + 1, 0.125)
    with pytest.raises(ZeroDivisionError):
        rm.best_rational(Fraction(1, 0), 100)
    with pytest.raises(rm.InvalidInputError):
        rm.cf_terms_f32(2.0**128, [0] * 4)
    with pytest.raises(OverflowError):
        rm.best_rational(Fraction(2**64, 3), 100)
    with pytest.raises(TypeError):
        rm.pslq([Fraction(1), Fraction(3, 2)], 100, 1000, [0] * 2)


def test_no_implicit_numpy_import() -> None:
    """Given a fresh interpreter, then importing the binding never imports NumPy."""
    subprocess.run(
        [sys.executable, "-c", "import sys, pyrmathexpmath; assert 'numpy' not in sys.modules"],
        check=True,
        capture_output=True,
        timeout=10,
    )
