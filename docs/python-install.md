# Install pyrmathexpmath

## Install with pip

```sh
pip install pyrmathexpmath
```

- You need Python 3.11 or later (`requires-python = ">=3.11"`).
- The wheel uses the stable ABI (tag `cp311-abi3-<platform>`). One wheel serves these Python versions on one platform.
- The package has no runtime dependency.

The [wheel notes](python-wheels.md) list the platforms that have a wheel.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathexpmath
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathexpmath
```

## Check the installation

Run this code in Python:

```python
import math

import pyrmathexpmath as rm

print(rm.best_rational(math.pi, 113))
```

The code prints `(355, 113)`.

## Build from source

Use this procedure when no wheel matches your platform.
The release workflow publishes wheels only, so build from a clone of the repository.
The commands below are for Linux.

1. Install Rust. The file `rust-toolchain.toml` selects the `stable` channel.
2. Install maturin, version 1.5 or later and earlier than 2.
3. Clone <https://github.com/ricemath/ricemath-expmath> and go to its root folder.
4. Download the crates, because the build commands run offline.
5. Build the C library.
6. Copy the C library and its header into the package.
7. Build the wheel.
8. Install the wheel.

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
cargo build --offline --locked -j 2 --release -p ricemath-expmath-capi
mkdir -p python/pyrmathexpmath/_lib
cp capi/include/ricemath_expmath.h target/release/libricemath_expmath_capi.so python/pyrmathexpmath/_lib/
(cd python && maturin build --quiet --release --offline --locked -j 2 -o ../target/wheels)
python -m pip install --no-deps --no-index target/wheels/pyrmathexpmath-*.whl
```

The name of the C library depends on the system:

| System | File name |
|---|---|
| Linux | `libricemath_expmath_capi.so` |
| macOS | `libricemath_expmath_capi.dylib` |
| Windows | `ricemath_expmath_capi.dll` |

## Use your own C library

The package uses its compiled module when that module is present.
If it is not present, the package loads the C library with `ctypes`.
Only this `ctypes` layer reads the environment variable `RICEMATH_EXPMATH_LIB`.
This layer also reads the header `ricemath_expmath.h` from `_lib/` or from `capi/include/` of the repository.
Set the variable to the full path of your C library:

```sh
export RICEMATH_EXPMATH_LIB="$HOME/ricemath-expmath/target/release/libricemath_expmath_capi.so"
```

When the variable is set, the package tries that file only.
When it is not set, the package first tries `_lib/` in the package.
Then it tries `target/release/` of the repository.

If no library loads, the import raises `LibraryNotFoundError`, a subclass of `OSError`.
The message has this form:

```text
RICEMATH_EXPMATH_LIB=(unset); packaged library=<path>; repository library=<path>
```

## Uninstall

```sh
pip uninstall pyrmathexpmath
```
