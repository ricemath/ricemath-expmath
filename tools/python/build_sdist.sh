#!/usr/bin/env bash
# Usage: build_sdist.sh OUT_FOLDER
# Build the Python source package from python/ with maturin. maturin takes LICENSE-MIT, LICENSE-APACHE
# and NOTICE from the root crate and stops when python/ holds copies of them, so those copies are moved
# out of python/ before maturin runs and moved back on EXIT, also after a failure.
set -euo pipefail
if [ "$#" -ne 1 ]; then
  echo "usage: $0 OUT_FOLDER" >&2
  exit 2
fi
root="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
stash="$(mktemp -d)"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)

restore() {
  for f in "${licences[@]}"; do
    if [ -e "$stash/$f" ]; then
      mv -f "$stash/$f" "$root/python/$f"
    fi
  done
  rmdir "$stash" 2>/dev/null || true
}
trap restore EXIT

for f in "${licences[@]}"; do
  if [ -e "$root/python/$f" ]; then
    mv "$root/python/$f" "$stash/$f"
  fi
done

(cd "$root/python" && PYTHONDONTWRITEBYTECODE=1 ${MATURIN:-maturin} sdist --out "$out")
