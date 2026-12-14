#!/usr/bin/env bash
# Run from the repository root. Keep every build product in target/ada.
set -euo pipefail
export RICEMATH_ADA_BUILD="$PWD/target/ada"

if ! command -v gprbuild >/dev/null 2>&1; then
  printf 'SKIPPED: %s\n' gprbuild gnatformat gnatcheck gnatprove AUnit
  exit 0
fi
mkdir -p "$RICEMATH_ADA_BUILD"
nice -n 10 gprbuild -p -P ada/ricemath_expmath.gpr -j2

if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
else
  printf 'SKIPPED: gnatformat\n'
fi
if command -v gnatcheck >/dev/null 2>&1; then
  (cd "$RICEMATH_ADA_BUILD" && nice -n 10 gnatcheck \
    -P "$OLDPWD/ada/ricemath_expmath.gpr" -U \
    -rules -from="$OLDPWD/ada/gnatcheck.rules")
else
  printf 'SKIPPED: gnatcheck\n'
fi
if command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_expmath.gpr -U -j2 \
    --no-subprojects --level=2 --mode=silver --warnings=error \
    --checks-as-errors=on
else
  printf 'SKIPPED: gnatprove\n'
fi
if command -v gprls >/dev/null 2>&1 && gprls -P ada/tests.gpr -s >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -P ada/tests.gpr -j2
  "$RICEMATH_ADA_BUILD/bin/check_api"
else
  printf 'SKIPPED: AUnit\n'
fi
