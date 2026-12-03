"""Translate a call's own C detail into a typed Python exception."""

from ._native import LIB, Detail


class ExpmathError(Exception):
    """C failure with the complete status, field, reason and optional numbers."""

    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy detail fields so no native storage escapes the call."""
        self.status, self.kind = status, LIB.rm_expmath_error_kind(status)
        self.kind_name = LIB.rm_expmath_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            setattr(self, name, getattr(detail, name) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ExpmathError, ValueError):
    """A core argument is outside its domain."""


class NoValueError(ExpmathError, ArithmeticError):
    """The numerical method produced no value."""


class NullPointerError(ExpmathError, ValueError):
    """A required C pointer is null."""


class PanicError(ExpmathError, ArithmeticError):
    """The C boundary caught an internal panic."""


class UnknownError(ExpmathError):
    """An unrecognized C failure kind."""


ERRORS = (ExpmathError, InvalidInputError, NoValueError, NullPointerError, PanicError, UnknownError)


def check(code: int, detail: Detail) -> None:
    """Raise the kind-specific exception on a nonzero result code."""
    if code:
        raise ERRORS[code & 255 if 0 < (code & 255) < len(ERRORS) else 0](code, detail)
