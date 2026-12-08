# Python package

The package `python/pyrmathexpmath/` has two layers with the same public names, parameters, defaults, error
classes, error fields and messages:

- the compiled pyo3 module `pyrmathexpmath._native_pyo3` (`python/pyo3/`), which calls the Rust core directly;
- the `ctypes` layer, which calls the C library of `capi/` and uses the Python standard library only.

`import pyrmathexpmath` uses `pyrmathexpmath._native_pyo3` when it is present, else the `ctypes` layer. Both give
the same bits, status codes and error fields as the Rust core.

## Install

The PyPI package `pyrmathexpmath` is an abi3 platform wheel (`cp311-abi3-<platform>`, CPython 3.11 or later).
The wheel uses the compiled module: it holds `pyrmathexpmath/_native_pyo3.abi3.so` (`.pyd` on Windows) and the
`ctypes` layer files. It has no runtime dependency.

```sh
pip install pyrmathexpmath
```

```python
import pyrmathexpmath
```

`python/pyproject.toml` builds the wheel with maturin (`bindings = "pyo3"`,
`module-name = "pyrmathexpmath._native_pyo3"`, abi3 through the pyo3 feature `abi3-py311`):
`cd python && maturin build --release --locked`. `.github/workflows/wheels.yml` builds the wheels with
`PyO3/maturin-action` for Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (amd64), replays the
fixtures through the installed wheel and keeps the wheels as artifacts; it uploads nothing to PyPI and uses
no secret.

## Status

Version 0.1.0 is not on PyPI yet. Until it is, build the wheel with maturin as above or use the package from
this repository.

## Call overhead: ctypes vs pyo3

Measured on Linux x86_64, CPython 3.14, release builds, best of 3 runs of 200000 calls:

| Call | `ctypes` | pyo3 |
| --- | --- | --- |
| `cf_value([3, 7, 15, 1])` | 26.4 µs | 1.7 µs |
| `pell(7)` | 22.6 µs | 0.63 µs |
| `best_rational(math.pi, 1000)` | 22.7 µs | 0.45 µs |

The `ctypes` layer converts each argument and builds the C error detail in Python, so each call costs about
20 µs more than through the pyo3 module. For many small calls, use the wheel (the pyo3 module).

## Why ctypes

The C library has a stable plain ABI (`docs/c-api.md`) and its header is generated. `ctypes` loads that
library with no compiler, no build step for Python and no dependency. The package reads the generated header
to find the prototypes, so a new C function appears in the package after the header is regenerated. The
`ctypes` layer is the fallback when the pyo3 module is not present, for example from a repository checkout.

## Setup

1. Build the C library: `cargo build --release -p ricemath-expmath-capi`. This makes
   `target/release/libricemath_expmath_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Run Python with `PYTHONPATH=python` from the repository root.
3. To load another build of the library, set `RICEMATH_EXPMATH_LIB` to its full path. With no override,
   the `ctypes` layer loads `_lib/<library>` next to `_native.py`, then the repository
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

`pyrmathexpmath._native_pyo3` has every public function of the ctypes package (f64 and `_f32` forms), with
the same names, parameter names and results (`python/pyo3/src/functions.rs`, grouped by source module).
Slice inputs use the buffer protocol (`array.array`, `memoryview`) or any sequence. Output slices are
written back in place, as the ctypes layer does. Pure math runs with the GIL released (`Python::detach`).
`python/pyo3/tests/test_pyo3_parity.py` checks names, signatures, error classes and result bits against
the ctypes layer.
