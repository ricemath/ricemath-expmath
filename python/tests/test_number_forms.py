"""Check type dispatch against the shared number-form list and unchanged plain ABI."""

from fractions import Fraction

import pyrmathexpmath as rm
import pytest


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
