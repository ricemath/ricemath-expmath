#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also and required Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "SKIPPED: no JavaScript files"
elif have node; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $*"; return 1; }
}

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || { echo 'Go module must use only the standard library'; exit 1; }
  if command -v cc >/dev/null 2>&1; then
    cargo build --offline --locked $J --release -p ricemath-expmath-capi
  fi
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt and goimports"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "race tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "C library: the header is generated and valid C99"
python3 -I tools/gen_capi.py --check
if command -v cc >/dev/null 2>&1; then
  printf '#include "ricemath_expmath.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
else
  echo "SKIPPED: cc is not installed; C library header check"
fi

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-expmath-capi
mkdir -p target/capi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

step "C library: the header names equal the exported symbols"
if command -v nm >/dev/null 2>&1; then
  sed -nE 's/^(int32_t |const char \*)(rm_expmath_[a-z0-9_]+)\(.*/\2/p' capi/include/ricemath_expmath.h | LC_ALL=C sort > target/capi/names.header
  nm -D --defined-only target/release/libricemath_expmath_capi.so | awk '$3 ~ /^rm_expmath_/ { print $3 }' | LC_ALL=C sort > target/capi/names.library
  test -s target/capi/names.header
  diff -u target/capi/names.header target/capi/names.library
else
  echo "SKIPPED: nm is not installed; C library symbol check"
fi

step "C library: no_std code on the host"
cargo rustc --offline --locked $J -p ricemath-expmath-capi --lib --crate-type rlib --no-default-features -- -D warnings

step "C library: no_std static library for thumbv7em-none-eabihf"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline --locked $J --release -p ricemath-expmath-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_expmath_capi.a
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host; no_std C library"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_expmath_capi -lm -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
    marked && $0 == "```text" { block = 1; marked = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.actual
  diff -u target/capi/example.expected target/capi/example.actual
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
  diff -u target/capi/example.expected target/capi/example-shared.actual
else
  echo "SKIPPED: cc is not installed; C library example"
fi

PATH="$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

step "Perl: perl -c and podchecker (perl/)"
perl_test2=false
if perl -MTest2::V0 -e1 >/dev/null 2>&1; then perl_test2=true; fi
while IFS= read -r -d '' f; do
  if [[ "$f" == *.t ]] && ! "$perl_test2"; then
    echo "SKIPPED: Test2::V0 is not installed; perl -c $f"
  else
    perl -Iperl/lib -c "$f"
  fi
  if [[ "$f" == *.pm ]]; then
    pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_output"; exit 1; }
    if printf '%s\n' "$pod_output" | sed '/ pod syntax OK\.$/d' | grep -Eiq 'warning|error'; then
      printf '%s\n' "$pod_output"; exit 1
    fi
  fi
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0 | sort -z)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check suppression syntax even when perlcritic is unavailable.
perl -MFile::Find -e '
  my $bad = 0;
  find({ no_chdir => 1, wanted => sub {
    return unless -f $_;
    open my $fh, "<", $_ or die "$_: $!";
    while (my $line = <$fh>) {
      if ($line =~ /##\s*no\s+critic\b/ &&
          $line !~ /## no critic \([A-Za-z]\w*(?:::\w+)+(?:\s*,\s*[A-Za-z]\w*(?:::\w+)+)*\) -- \S.*$/) {
        print STDERR "$File::Find::name:$.: suppression needs named policies and a reason\n";
        $bad = 1;
      }
    }
    close $fh or die "$_: $!";
  }}, "perl");
  exit $bad;
'
if have perlcritic; then
  while IFS= read -r -d '' f; do
    perlcritic --profile perl/.perlcriticrc "$f"
  done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0 | sort -z)
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  while IFS= read -r -d '' f; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0 | sort -z)
fi

step "Perl: tests under prove"
if "$perl_test2"; then
  prove -I perl/lib -r perl/t
else
  echo "SKIPPED: Test2::V0 is not installed; Perl tests under prove"
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! have node; then
  :
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
else
  cargo build --offline --locked $J --release -p ricemath-expmath-wasm --target wasm32-unknown-unknown
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm target/wasm/
  node wasm/tests/check-types.mjs
  cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! have node; then
  :
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
else
  node wasm/js/example.mjs target/wasm/ricemath_expmath_wasm.wasm > target/wasm/example.actual
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
    marked && $0 == "```text" { block = 1; marked = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so" RICEMATH_EXPMATH_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric (matlab/)"
if grep -rnE 'mh:ignore_style($|[^-]*$)|pragma Justify\([^,)]*\)|pragma Justify\([^,]*,[^,)]*\)' --include='*.m' matlab; then
  echo "a lint exception needs a reason"; exit 1
fi
if grep -rnE 'mh:ignore_style' --include='*.m' matlab | grep -v ' -- [^ ]'; then
  echo "mh:ignore_style needs ' -- <reason>'"; exit 1
fi
for t in mh_style mh_lint mh_metric; do
  if have "$t"; then
    if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
  else
    echo "SKIPPED: $t is not installed"
  fi
done

step "MATLAB: MEX gateway C lint"
if ! have mkoctfile; then
  echo "SKIPPED: mkoctfile is not installed"
else
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC; else echo "SKIPPED: clang-tidy is not installed"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c; else echo "SKIPPED: cppcheck is not installed"; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-expmath-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_expmath_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_EXPMATH_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
else
  echo "SKIPPED: octave or mkoctfile is not installed"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && have node; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: node or excel/tools/addin.mjs is unavailable"
fi
step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else
    echo "SKIPPED: @types/node is not installed; Excel test types"
  fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
while IFS= read -r -d '' file; do
  awk '
    /eslint-disable/ && $0 !~ /^[[:space:]]*\/\/ eslint-disable-next-line (@[a-zA-Z0-9_-]+\/)?([a-zA-Z0-9_-]+\/)?[a-zA-Z0-9_][a-zA-Z0-9_-]* -- [^[:space:]].*$/ {
      print FILENAME ":" FNR ": eslint-disable needs a named rule and -- <reason>"; bad = 1
    }
    END { exit bad }
  ' "$file"
done < <(find excel -type f \( -name '*.ts' -o -name '*.js' -o -name '*.mjs' \) -print0)
if have eslint; then
  if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else
    echo "SKIPPED: typescript-eslint is not installed"
  fi
fi
if have prettier; then prettier --config excel/package.json --check excel; fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && have node; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: node or excel/manifest.xml is unavailable"
fi
step "Excel: custom functions under Node over the wasm module"
if ! have node; then
  :
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
else
  RICEMATH_EXPMATH_WASM="$PWD/target/wasm/ricemath_expmath_wasm.wasm" RICEMATH_EXPMATH_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && have node && have tsc; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: node, tsc or excel/tools/addin.mjs is unavailable"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  have "$XLL_CC" || return 1
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || {
    echo "SKIPPED: rust target $XLL_TARGET is not installed"; return 1;
  }
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-expmath-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-expmath-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
  NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_expmath_capi.a"
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_expmath.xll
  $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_INCLUDE="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_expmath.xll target/xll/fixture_results.tsv tests/fixtures
fi

printf '\nGATE GREEN\n'
