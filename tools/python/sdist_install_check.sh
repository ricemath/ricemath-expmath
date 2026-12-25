#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Install the Python source package in a new virtual environment with NO built C library, check that
# the ctypes layer loads the C functions from the module file, and run the replay test on it.
set -euo pipefail
if [ "$#" -ne 2 ]; then
  echo "usage: $0 <folder with the .tar.gz> <results file>" >&2
  exit 2
fi
root="$(cd "$(dirname "$0")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
test -s "$results" || { echo "results file $results is missing or empty" >&2; exit 1; }
archives=("$sdist_dir"/*.tar.gz)
if [ "${#archives[@]}" -ne 1 ] || [ ! -f "${archives[0]}" ]; then
  echo "want exactly one .tar.gz in $sdist_dir" >&2
  exit 1
fi
archive="${archives[0]}"

# The work folder is outside the repository; the system removes it.
work="$(mktemp -d)"
unset RICEMATH_EXPMATH_LIB PYTHONPATH RICEMATH_EXPMATH_PYO3_DIR
export PYTHONDONTWRITEBYTECODE=1
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
if [ ! -x "$py" ]; then py="$work/venv/Scripts/python.exe"; fi

if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program here: unpack, build the wheel offline, install that wheel.
  mkdir "$work/src" "$work/wheels"
  tar -xzf "$archive" -C "$work/src"
  (cd "$work/src"/* && maturin build --release --offline -o "$work/wheels")
  "$py" -m pip install --no-deps --no-index --find-links "$work/wheels" pyrmathexpmath
fi

site="$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [ -e "$site/pyrmathexpmath/_lib" ]; then
  echo "the install holds _lib/: the source package must carry no built C library" >&2
  exit 1
fi
# The ctypes layer has to load the module file itself.
(cd "$work" && "$py" -I -c '
import importlib.util
import pyrmathexpmath._native as native
origin = importlib.util.find_spec("pyrmathexpmath._native_pyo3").origin
assert native.LIB._name == origin, (native.LIB._name, origin)
print("ctypes layer loaded", origin)
')
mkdir "$work/run"
(cd "$work/run" && RICEMATH_EXPMATH_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider --rootdir . \
  "$root/python/tests/test_replay.py")
