"""Translate a call's own C detail into a typed Python exception."""

from ._native import LIB, Detail


class ExpmathError(Exception):
    """C failure with the complete status, field, reason and optional numbers."""


    def __init__(self, status: int, detail: Detail) -> None:
        """Copy detail fields so no native storage escapes the call."""
        self.status: int = status
        self.kind: int = LIB.rm_expmath_error_kind(status)
        self.kind_name: str = LIB.rm_expmath_error_kind_name(status).decode()
        self.name: str = detail.field.decode()
        self.reason: str = detail.reason.decode()
        self.position: int | None = (status >> 8) - 1 if status >= 256 else None
        self.expected: int | None = detail.expected if detail.set & 1 else None
        self.found: int | None = detail.found if detail.set & 2 else None
        self.index: int | None = detail.index if detail.set & 4 else None
        self.expected_value: int | None = detail.expected_value if detail.set & 8 else None
        self.found_value: int | None = detail.found_value if detail.set & 16 else None
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ExpmathError, ValueError):
    """Kind-specific error: invalid input."""


class NoValueError(ExpmathError, ArithmeticError):
    """Kind-specific error: no value."""


class NullPointerError(ExpmathError, ValueError):
    """Kind-specific error: null pointer."""


class PanicError(ExpmathError, ArithmeticError):
    """Kind-specific error: panic in the library."""


class UnknownError(ExpmathError):
    """Kind-specific error: unknown kind."""


ERRORS: tuple[type[ExpmathError], ...] = (
    ExpmathError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)


def check(code: int, detail: Detail) -> None:
    """Raise the kind-specific exception on a nonzero result code."""
    if code:
        raise ERRORS[code & 255 if 0 < (code & 255) < len(ERRORS) else 0](code, detail)
