"""Standard-library ctypes bindings for ricemath-expmath, Python 3.10+."""

from ._errors import ERRORS
from ._functions import PUBLIC
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_expmath_version().decode()
EXPORTS = (
    PUBLIC
    | {error.__name__: error for error in ERRORS}
    | {"LibraryNotFoundError": LibraryNotFoundError, "__version__": __version__}
)
globals().update(EXPORTS)
__all__ = list(EXPORTS)
