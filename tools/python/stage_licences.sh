#!/usr/bin/env bash
# Copy the licence files and NOTICE of the repository root into python/ before `maturin build`.
# maturin does not fail when a file of `license-files` is missing, so this script stops instead.
# Run it from anywhere; it works on the repository root. The copies are not in git.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences: ERROR: $name is missing in the repository root" >&2
    exit 1
  fi
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
echo "stage_licences: copied LICENSE-MIT, LICENSE-APACHE and NOTICE into python/"
