# pyrmathexpmath: notes for Python users

## Number types

Float arguments accept Python floats and integers.
Integer arguments accept Python integers, but not floats.
An integer outside the range of its C type raises `OverflowError`.

```python
import pyrmathexpmath as rm

try:
    rm.pell(-1)
except OverflowError:
    print("n must not be negative")
```

## The f32 names

Each function has a second name that ends in `_f32`.
A float function with this name calculates in f32 and returns Python floats.
For an integer function, the two names do the same calculation.

```python
import pyrmathexpmath as rm

assert rm.cf_value([0, 3]) != rm.cf_value_f32([0, 3])
assert rm.pell_f32(61) == rm.pell(61)
```

## Input sequences and output buffers

An input sequence can be a list or a tuple.
An output buffer must permit item assignment, so use a list.
You set the length of each output buffer before the call.
The call changes the buffer in place, and a failed call can also change it.

```python
import pyrmathexpmath as rm

terms = [0] * 4
assert rm.cf_terms(3.25, terms) == (2, True)
assert terms[:2] == [3, 4]
```

The function `pell_general` takes a list of pairs as its output buffer.
It returns the number of solutions, which can be larger than the length of the list.

```python
import pyrmathexpmath as rm

full = [(0, 0)] * 4
short = []
assert rm.pell_general(13, -3, short) == rm.pell_general(13, -3, full)
```

## NaN and infinity

A function can reject a NaN input.
For example, `cf_terms` raises `InvalidInputError` for NaN.

```python
import pyrmathexpmath as rm

try:
    rm.cf_terms(float("nan"), [0])
except rm.InvalidInputError as error:
    print(error.name, error.reason)
```

The function `cf_terms` also rejects infinity.

```python
import pyrmathexpmath as rm

try:
    rm.cf_terms(float("inf"), [0])
except rm.InvalidInputError as error:
    print(error.name, error.reason)
```

## Errors

A failed library call raises a subclass of `ExpmathError`.
The attribute `kind` is the low byte of the C status code in `status`.

| Kind | Class | Also a subclass of | Source |
|---|---|---|---|
| 1 | `InvalidInputError` | `ValueError` | Rust `Error::InvalidInput` |
| 2 | `NoValueError` | `ArithmeticError` | Rust `Error::NoValue` |
| 3 | `NullPointerError` | `ValueError` | C status code |
| 4 | `PanicError` | `ArithmeticError` | C status code |
| 5 | `UnknownError` | none | other errors |

The attribute `name` holds the name of the bad input, and `reason` holds the cause.
The attribute `position` is the zero-based position of that input in the C function, or `None`.

```python
import pyrmathexpmath as rm

try:
    rm.pell_negative(3)
except rm.NoValueError as error:
    assert error.status == 2
    assert error.position is None
```

## Keyword arguments

You can give each argument by position or by name.
No argument has a default value.

```python
import pyrmathexpmath as rm

assert rm.best_rational(x=0.5, max_den=10) == (1, 2)
```

## Threads and the GIL

The compiled module releases the GIL during the calculation.
The `ctypes` layer also releases it during the C call.
The library keeps no state between calls.
Give each thread its own output buffers.

## Backend in use

An installed wheel uses the compiled pyo3 module `pyrmathexpmath._native_pyo3`.
If that module does not import, the package uses the `ctypes` layer over the C library.
The private attribute `_BACKEND` shows the choice.

```python
import pyrmathexpmath as rm

assert rm._BACKEND in ("pyo3", "ctypes")
```

## Differences from the Rust API

All functions are in one namespace, `pyrmathexpmath`.
A function raises an exception and does not return a `Result`.
Two or more results come back as a tuple.
The `_f32` names replace the Rust type parameter.

```python
import pyrmathexpmath as rm

left, right = rm.farey_neighbors(1, 2, 5)
assert left == (2, 5)
assert right == (3, 5)
```

## Source package and free-threaded wheels

The source package is built by `maturin sdist` and holds the Rust sources of the root crate, `capi/` and `python/pyo3/`, but no built C library: the module `_native_pyo3` links the C functions in (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py` from the C header), and the ctypes layer loads them from the module file as its last step.
The free-threaded wheel is built with `--no-default-features --features free-threaded`, which turns off abi3 and declares the module with `gil_used = false`; it is only for Python 3.14t, because PyO3 has no free-threaded support below 3.14.
Both are built by the jobs `sdist` and `freethreaded` of `.github/workflows/wheels.yml`; their artifacts are named `extra-...`, so the job `publish` does not take them.
