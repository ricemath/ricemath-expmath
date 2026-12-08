"""The pyo3 exception classes equal those of the ctypes layer (python/pyrmathexpmath/_errors.py)."""

import importlib

import pytest
from pyrmathexpmath import _errors
from pyrmathexpmath._native import Detail

# The module is built by the gate step, so static checkers cannot see it.
native = importlib.import_module("pyrmathexpmath._native_pyo3")

# The private helper is the subject of these tests (owner rule: checked before the functions).
RAISE = vars(native)["_raise_for_status"]
STATUSES = (1, 2, 3, 4, 5, 6, 7, 255, 256, 257, 513, 2 + 256 * 3, 1 + 256 * 9, -1)


def test_pyo3_exception_classes_match_the_ctypes_layer() -> None:
    """Given the module, when imported, then each class has the same name, bases and number."""
    assert len(native.ERRORS) == len(_errors.ERRORS)
    for status, (mine, theirs) in enumerate(zip(native.ERRORS, _errors.ERRORS, strict=True)):
        assert mine.__name__ == theirs.__name__, status
        assert getattr(native, mine.__name__) is mine
        assert mine.__module__ == "pyrmathexpmath._native_pyo3"
        bases = [base.__name__ for base in mine.__bases__]
        assert bases == [base.__name__ for base in theirs.__bases__], mine.__name__
        assert issubclass(mine, native.ExpmathError)
        assert [b for b in theirs.__bases__ if b.__module__ == "builtins"] == [
            b for b in mine.__bases__ if b.__module__ == "builtins"
        ]


def _ctypes_error(status: int, field: str, reason: str) -> _errors.ExpmathError:
    detail = Detail()
    detail.field, detail.reason = field.encode(), reason.encode()
    with pytest.raises(_errors.ExpmathError) as caught:
        _errors.check(status, detail)
    return caught.value


@pytest.mark.parametrize("status", STATUSES)
@pytest.mark.parametrize(("field", "reason"), [("", ""), ("x", "must be finite")])
def test_each_status_maps_to_the_same_class(status: int, field: str, reason: str) -> None:
    """Given a C status, when the helper raises it, then class, message and fields are equal."""
    theirs = _ctypes_error(status, field, reason)
    with pytest.raises(native.ExpmathError) as caught:
        RAISE(status, field, reason)
    mine = caught.value
    assert type(mine).__name__ == type(theirs).__name__
    assert native.ERRORS.index(type(mine)) == _errors.ERRORS.index(type(theirs))
    assert str(mine) == str(theirs)
    assert mine.args == theirs.args
    assert vars(mine) == vars(theirs)


def test_status_zero_raises_nothing() -> None:
    """Given status 0, when the helper runs, then nothing is raised, as in check."""
    assert RAISE(0) is None
    _errors.check(0, Detail())
