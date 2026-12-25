#!/usr/bin/env bash
# Build and run every COBOL test of cobol/test/ against the C library of target/release.
# Run from anywhere: cobol/run-tests.sh. A missing cobc or a missing library is an error.
# The C library comes from: cargo build --release -p ricemath-expmath-capi
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
command -v cobc >/dev/null 2>&1 || { echo "required tool cobc (GnuCOBOL 3 or later) is not installed" >&2; exit 1; }
version="$(cobc --version | head -n 1 | grep -oE '[0-9]+\.[0-9]+' | head -n 1)"
[ "${version%%.*}" -ge 3 ] || { echo "cobc $version found, GnuCOBOL 3 or later is needed" >&2; exit 1; }
lib="$root/target/release"
[ -f "$lib/libricemath_expmath_capi.so" ] || { echo "missing $lib/libricemath_expmath_capi.so: run cargo build --release -p ricemath-expmath-capi" >&2; exit 1; }
out="$(mktemp -d)"
trap 'rm -r "$out"' EXIT
cd "$root"
for src in cobol/test/FIXTURES.cob cobol/test/DATAROWS.cob; do
  name="$(basename "$src" .cob)"
  # AT is a table name in FIXTURES.cob; -fstatic-call links the C functions into the program.
  cobc -x -Wall -free -fnot-reserved=AT -fstatic-call -I cobol/copy -o "$out/$name" "$src" -L "$lib" -lricemath_expmath_capi
  echo "== $name"
  LD_LIBRARY_PATH="$lib" "$out/$name"
done
echo "COBOL tests passed"
