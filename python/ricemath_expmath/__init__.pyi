from collections.abc import Sequence

from ._errors import ExpmathError as ExpmathError
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import UnknownError as UnknownError
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__: str

def cf_terms(x: float, terms: list[int]) -> tuple[int, bool]: ...

cf_terms_f32 = cf_terms

def convergents(terms: list[int], p: list[int], q: list[int]) -> None: ...

convergents_f32 = convergents

def cf_value(terms: list[int]) -> float: ...

cf_value_f32 = cf_value

def lll_reduce(basis: list[int], dim: int) -> int: ...

lll_reduce_f32 = lll_reduce

def hermite_normal_form(a: list[int], cols: int) -> int: ...

hermite_normal_form_f32 = hermite_normal_form

def smith_normal_form(a: list[int], cols: int, diag: list[int]) -> int: ...

smith_normal_form_f32 = smith_normal_form

def integer_kernel(a: list[int], cols: int, kernel: list[int]) -> int: ...

integer_kernel_f32 = integer_kernel

def solve_integer(a: list[int], cols: int, b: list[int], x: list[int]) -> None: ...

solve_integer_f32 = solve_integer

def pade(c: list[float], num: list[float], den: list[float], work: list[float]) -> None: ...

pade_f32 = pade

def pade_eval(num: list[float], den: list[float], x: float) -> float: ...

pade_eval_f32 = pade_eval

def series_reciprocal(f: list[float], out: list[float]) -> None: ...

series_reciprocal_f32 = series_reciprocal

def series_exp(f: list[float], out: list[float]) -> None: ...

series_exp_f32 = series_exp

def series_log(f: list[float], out: list[float]) -> None: ...

series_log_f32 = series_log

def pslq(x: Sequence[float], max_coeff: int, max_iter: int, rel: list[int]) -> int: ...

pslq_f32 = pslq
