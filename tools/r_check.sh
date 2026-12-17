#!/usr/bin/env bash
# Install the R package of r/ into a new folder under target/ and run its tests.
# The caller builds the C library (cargo build --release -p ricemath-expmath-capi) first.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PATH:$HOME/.local/rlang/bin"
root="$PWD"
export RICEMATH_CAPI_INCLUDE="$root/capi/include"
export RICEMATH_CAPI_LIB="$root/target/release/libricemath_expmath_capi.a"

# A new work folder each run: no object file of an earlier run is used again.
mkdir -p "$root/target/r"
work=$(mktemp -d "$root/target/r/run.XXXXXX")
mkdir -p "$work/pkg" "$work/lib"
cp -R r/. "$work/pkg/"
R CMD INSTALL --no-test-load --library="$work/lib" "$work/pkg"

R_LIBS="$work/lib${R_LIBS:+:$R_LIBS}" RICEMATH_FIXTURES="$root/tests/fixtures" \
  Rscript -e 'library(testthat); library(ricemathexpmath); test_dir("r/tests/testthat", package = "ricemathexpmath", load_package = "installed", stop_on_failure = TRUE)'
