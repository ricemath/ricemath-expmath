"""Standard-library ctypes bindings for ricemath-expmath, Python 3.10+."""

from ._errors import ERRORS
from ._functions import PUBLIC
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_expmath_version().decode()
globals().update(PUBLIC)
globals().update({error.__name__: error for error in ERRORS})
__all__ = (
    list(PUBLIC) + [error.__name__ for error in ERRORS] + ["LibraryNotFoundError", "__version__"]
)
