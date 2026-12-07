"""Python bindings for ricemath-expmath, Python 3.11+.

The compiled pyo3 module ``pyrmexpmath._native_pyo3`` is used when it is present (an installed
wheel); else the standard-library ctypes layer over the C library is used.
"""

from ._notfound import LibraryNotFoundError

try:
    from . import _native_pyo3 as _layer
except ImportError:
    _layer = None

if _layer is not None:
    BACKEND = "pyo3"
    _NAMES = tuple(
        name for name in dir(_layer) if not name.startswith("_") and callable(getattr(_layer, name))
    )
    PUBLIC = {name: getattr(_layer, name) for name in _NAMES if name != "raise_for_status"}
    ERRORS = _layer.ERRORS
    __version__ = _layer.__version__
else:
    from ._errors import ERRORS
    from ._functions import PUBLIC
    from ._native import LIB

    BACKEND = "ctypes"
    __version__ = LIB.rm_expmath_version().decode()

EXPORTS = (
    PUBLIC
    | {error.__name__: error for error in ERRORS}
    | {"LibraryNotFoundError": LibraryNotFoundError, "__version__": __version__}
)
globals().update(EXPORTS, __all__=list(EXPORTS))
