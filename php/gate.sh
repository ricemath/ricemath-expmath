#!/usr/bin/env bash
# Gate of the PHP package: build the C library, make the replay data, run each test and the page.
set -euo pipefail
dir=${BASH_SOURCE[0]}
case $dir in */*) dir=${dir%/*} ;; *) dir=. ;; esac
cd "$dir/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP 8.2 or later is required, found $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"

echo "PHP gate: $(php -r 'echo PHP_VERSION;')"
python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-expmath-capi
library="$PWD/target/release/libricemath_expmath_capi.so"
[ -f "$library" ] || fail "the build did not make $library"

mkdir -p target/php
cargo run --offline --locked -j 2 --quiet -p ricemath-expmath-wasm --example fixture_results > target/php/replay.tsv

for f in $(find php -name '*.php' | sort); do php -l "$f" >/dev/null; done

export RICEMATH_EXPMATH_LIB="$library"
for t in coverage replay errors loader page; do
  echo "PHP gate: $t"
  if [ "$t" = replay ]; then
    php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 php/tests/replay.php target/php/replay.tsv
  else
    php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$t.php"
  fi
done
echo "PHP gate passed"
