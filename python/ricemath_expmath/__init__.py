"""Standard-library ctypes bindings for ricemath-expmath, Python 3.10+."""

from ._errors import ERRORS
from ._functions import PUBLIC
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_expmath_version().decode()
globals().update(PUBLIC)
globals().update({error.__name__: error for error in ERRORS})
# Keep exports explicit for static tools; tests compare this list with the factory table.
__all__ = [
    "cf_terms",
    "cf_terms_f32",
    "convergents",
    "convergents_f32",
    "cf_value",
    "cf_value_f32",
    "lll_reduce",
    "lll_reduce_f32",
    "hermite_normal_form",
    "hermite_normal_form_f32",
    "smith_normal_form",
    "smith_normal_form_f32",
    "integer_kernel",
    "integer_kernel_f32",
    "solve_integer",
    "solve_integer_f32",
    "pade",
    "pade_f32",
    "pade_eval",
    "pade_eval_f32",
    "series_reciprocal",
    "series_reciprocal_f32",
    "series_exp",
    "series_exp_f32",
    "series_log",
    "series_log_f32",
    "pslq",
    "pslq_f32",
    "ExpmathError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "LibraryNotFoundError",
    "__version__",
]
