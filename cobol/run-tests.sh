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
# The page: the first ```cobol block of cobol/README.md is compiled and run, and its output is the
# next block without a language. Lines are compared without trailing spaces; NUL bytes fail the test.
page="$out/page"
mkdir "$page"
awk -v prog="$page/PAGE.cob" -v outf="$page/expected.txt" '
  /^```/ {
    if (!inb) {
      inb = 1; lang = substr($0, 4); sel = ""
      if (lang == "cobol" && !seenp) { seenp = 1; sel = "prog" }
      else if (lang == "" && seenp && !seeno) { seeno = 1; sel = "out" }
    } else { inb = 0; sel = "" }
    next
  }
  inb && sel == "prog" { print > prog }
  inb && sel == "out" { print > outf }
' cobol/README.md
[ -s "$page/PAGE.cob" ] && [ -s "$page/expected.txt" ] || { echo "cobol/README.md has no complete program with its output block" >&2; exit 1; }
cobc -x -free -fnot-reserved=AT -fstatic-call -I cobol/copy -o "$page/page" "$page/PAGE.cob" -L "$lib" -lricemath_expmath_capi
LD_LIBRARY_PATH="$lib" "$page/page" > "$page/actual.txt"
sed 's/[[:space:]]*$//' "$page/expected.txt" > "$page/expected.norm"
sed 's/[[:space:]]*$//' "$page/actual.txt" > "$page/actual.norm"
if ! cmp -s "$page/expected.norm" "$page/actual.norm"; then
  echo "output of the program on cobol/README.md differs from the page:" >&2
  diff "$page/expected.norm" "$page/actual.norm" | cat -v >&2 || true
  exit 1
fi
[ "$(tr -cd '\000' < "$page/actual.txt" | wc -c)" -eq 0 ] || { echo "output of the program has NUL bytes" >&2; exit 1; }
echo "== cobol/README.md page program: output matches the page"
echo "COBOL tests passed"
