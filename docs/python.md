# Python package

The package `python/pyrmexpmath/` calls the C library of `capi/` with `ctypes`. It uses the Python
standard library only and gives the same bits, status codes and error fields as the Rust core.

## Install

The PyPI package `pyrmexpmath` is a platform wheel (`py3-none-<platform>`) with the C library inside, in
`pyrmexpmath/_lib/`. It has no runtime dependency.

```sh
pip install pyrmexpmath
```

```python
import pyrmexpmath
```

`python/setup.py` builds the wheel: it runs `cargo build --release --locked -p ricemath-expmath-capi` and
copies the library and its header into the wheel. `.github/workflows/wheels.yml` builds the wheels for
Linux, macOS and Windows and keeps them as artifacts; it uploads nothing to PyPI.

## Status

Version 0.1.0 is not on PyPI yet. Until it is, build the wheel with
`python3 -m pip wheel --no-deps -w target/wheels python` or use the package from this repository.

## Why ctypes

The C library has a stable plain ABI (`docs/c-api.md`) and its header is generated. `ctypes` loads that
library with no compiler, no build step for Python and no dependency. The package reads the generated header
to find the prototypes, so a new C function appears in the package after the header is regenerated.

## Setup

1. Build the C library: `cargo build --release -p ricemath-expmath-capi`. This makes
   `target/release/libricemath_expmath_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Run Python with `PYTHONPATH=python` from the repository root.
3. To load another build of the library, set `RICEMATH_EXPMATH_LIB` to its full path. With no override,
   the package loads `_lib/<library>` next to `_native.py` (an installed wheel), then the repository
   `target/release/` build. When the library cannot be loaded, the import raises `LibraryNotFoundError`
   with all three paths.

## API

Every function takes the arguments of the Rust function by name. An output buffer (a list) is an argument
that the call fills in place. A scalar output is returned: one value, or a tuple when there are two or more.
`cf_terms` returns `(n, complete)` with `complete` a `bool`; `farey_neighbors` returns two pairs. A Python
integer that does not fit its C type raises `OverflowError`; the package never narrows it. The name with the
suffix `_f32` rounds in f32. The four integer-only functions `convergents`, `lll_reduce`, `sqrt_cf` and `pell`
have the same C function for both names.

| Python function | `_f32` function | C function |
| --- | --- | --- |
| `cf_terms` | `cf_terms_f32` | `rm_expmath_cf_terms` |
| `convergents` | `convergents_f32` | `rm_expmath_convergents` |
| `cf_value` | `cf_value_f32` | `rm_expmath_cf_value` |
| `lll_reduce` | `lll_reduce_f32` | `rm_expmath_lll_reduce` |
| `hermite_normal_form` | `hermite_normal_form_f32` | `rm_expmath_hermite_normal_form` |
| `smith_normal_form` | `smith_normal_form_f32` | `rm_expmath_smith_normal_form` |
| `integer_kernel` | `integer_kernel_f32` | `rm_expmath_integer_kernel` |
| `solve_integer` | `solve_integer_f32` | `rm_expmath_solve_integer` |
| `pade` | `pade_f32` | `rm_expmath_pade` |
| `pade_eval` | `pade_eval_f32` | `rm_expmath_pade_eval` |
| `series_reciprocal` | `series_reciprocal_f32` | `rm_expmath_series_reciprocal` |
| `series_exp` | `series_exp_f32` | `rm_expmath_series_exp` |
| `series_log` | `series_log_f32` | `rm_expmath_series_log` |
| `pslq` | `pslq_f32` | `rm_expmath_pslq` |
| `find_poly` | `find_poly_f32` | `rm_expmath_find_poly` |
| `identify_linear` | `identify_linear_f32` | `rm_expmath_identify_linear` |
| `sqrt_cf` | `sqrt_cf_f32` | `rm_expmath_sqrt_cf` |
| `pell` | `pell_f32` | `rm_expmath_pell` |
| `quadratic_cf` | `quadratic_cf_f32` | `rm_expmath_quadratic_cf` |
| `pell_negative` | `pell_negative_f32` | `rm_expmath_pell_negative` |
| `pell_nth` | `pell_nth_f32` | `rm_expmath_pell_nth` |
| `pell_general` | `pell_general_f32` | `rm_expmath_pell_general` |
| `pell_general_next` | `pell_general_next_f32` | `rm_expmath_pell_general_next` |
| `farey_neighbors` | `farey_neighbors_f32` | `rm_expmath_farey_neighbors` |
| `simplest_between` | `simplest_between_f32` | `rm_expmath_simplest_between` |
| `best_rational` | `best_rational_f32` | `rm_expmath_best_rational` |
| `rational_within` | `rational_within_f32` | `rm_expmath_rational_within` |

The package does not wrap the constant functions of the C library. Other names of `__all__`:
`__version__` (the string of `rm_expmath_version`) and `LibraryNotFoundError`.

Error classes. A failed call raises a subclass of `ExpmathError`: `InvalidInputError` (also a `ValueError`),
`NoValueError` and `PanicError` (both also an `ArithmeticError`), `NullPointerError` (also a `ValueError`)
and `UnknownError`. Fields of an error: `status` (the C code), `kind`, `kind_name`, `name` (the argument
or field, as in the Rust core), `reason`, `position` (the zero-based C argument of kind 1, else `None`) and
`expected`, `found`, `index`, `expected_value`, `found_value` (`None` unless the C detail sets them).

## Threads

Calls from several threads need no lock. The C library has no state. Each call makes its own detail struct
and its own buffers, and `ctypes` releases the interpreter lock during the C call. `python/tests/test_threads.py`
runs every function from 8 threads and compares each result with the serial run.

## Equal bits

The test `python/tests/test_replay.py` replays every row of the Rust fixture run through the package and
compares every result slot by bit pattern, and each error by status and field. The step of `tools/gate.sh`
runs it with `pytest`.

## Example

The program [python/examples/example.py](../python/examples/example.py) prints the same lines as the C
example (`capi/examples/example.c`):

<!-- expected output of python/examples/example.py -->
```text
pi: 3.1415926535897931
pi dd: 3.1415926535897931 1.2246467991473532e-16
cf: 8 0 3 7 15 1 292 1 1 1
rational: 355/113
pell: 1766319049 226153980
poly: -2 0 1
pi f32: 3.14159274
error: 257 1 invalid_input 0 n: must not be a perfect square
```

## pyo3 module functions

`pyrmexpmath._native_pyo3` has every public function of the ctypes package (f64 and `_f32` forms), with
the same names, parameter names and results (`python/pyo3/src/functions.rs`, grouped by source module).
Slice inputs use the buffer protocol (`array.array`, `memoryview`) or any sequence. Output slices are
written back in place, as the ctypes layer does. Pure math runs with the GIL released (`Python::detach`).
`python/pyo3/tests/test_pyo3_parity.py` checks names, signatures, error classes and result bits against
the ctypes layer.
