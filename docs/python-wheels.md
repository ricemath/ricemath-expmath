# pyrmathexpmath wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux`, `x86_64` | `cp311-abi3` |
| Linux (glibc) | aarch64 | `manylinux`, `aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx`, `x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx`, `arm64` | `cp311-abi3` |
| Windows | amd64 | `win_amd64` | `cp311-abi3` |

- The workflow builds no `musllinux` wheel.
- The macOS wheels target macOS 11.0 or later (`MACOSX_DEPLOYMENT_TARGET`).
- The workflow sets `manylinux: auto` and gives no glibc version number.
- The file name of each wheel shows its full tag.
- The release build uses Rust 1.100.1.

## Contents of a wheel

- The compiled pyo3 module `pyrmathexpmath._native_pyo3`.
- The Python files of the package, which include the `ctypes` layer.
- The type stub `__init__.pyi` and the marker file `py.typed`.

The workflow does not copy the C library into the package before the build.
Thus a wheel from this workflow uses the compiled module, not the `ctypes` layer.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow does not build a source distribution.
To build the package yourself, read the [install guide](python-install.md).

## How a release is made

A pushed tag `py-v<version>` starts the workflow.
The workflow builds the wheels and replays the test data through each installed wheel.
The publish job checks that the tag matches the version in `python/pyproject.toml`.
Then it uploads the wheels with PyPI trusted publishing.
A manual run of the workflow does not publish.
The [release guide](python-release.md) gives the steps.
