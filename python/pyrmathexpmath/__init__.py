"""Python bindings for ricemath-expmath, Python 3.11+.

The compiled pyo3 module ``pyrmathexpmath._native_pyo3`` is used when it is present (an installed
wheel); else the standard-library ctypes layer over the C library is used.
"""

from importlib import import_module

from ._notfound import LibraryNotFoundError

try:
    _layer = import_module("pyrmathexpmath._native_pyo3")
except ImportError:
    _layer = None

if _layer is not None:
    _BACKEND = "pyo3"
    ERRORS = _layer.ERRORS
    # Only the library functions: not the error classes, ERRORS or the status helper.
    _SKIP = {"ERRORS", "raise_for_status"} | {error.__name__ for error in ERRORS}
    PUBLIC = {
        name: getattr(_layer, name)
        for name in dir(_layer)
        if not name.startswith("_") and name not in _SKIP
    }
    __version__ = _layer.__version__
else:
    from ._errors import ERRORS
    from ._functions import PUBLIC
    from ._native import LIB

    _BACKEND = "ctypes"
    __version__ = LIB.rm_expmath_version().decode()

from ._dispatch import _install

PUBLIC = _install(PUBLIC)

EXPORTS = (
    PUBLIC
    | {error.__name__: error for error in ERRORS}
    | {"LibraryNotFoundError": LibraryNotFoundError, "__version__": __version__}
)
globals().update(EXPORTS, __all__=list(EXPORTS))
