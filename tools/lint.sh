#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
for place in "$JS_TOOLS/node_modules/.bin" "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin" "$HOME/.local/go/bin" "$HOME/go/bin"; do
    PATH="$PATH:$place"
done
PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$PATH"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
# Standalone lint uses the same writable cache location as the gate.
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/gate-cache}"
export GOMAXPROCS=2
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin || return 1
    git diff --name-only HEAD || return 1
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern" || return 1; done | sort -u
}

lint_capi() {
    C_INC="-I capi/include"
    C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
    for f in $C_FILES; do
        gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null || return 1
    done
    for h in $(files capi 'include/*.h'); do
        echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c - || return 1
        echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ - || return 1
    done
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

type_check() { # each TypeScript project below the folder
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    # The gate's JavaScript syntax check includes shared tooling too.
    for f in $(files tools '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -f tools/lint/tsconfig.lint.json ]; then tsc -p tools/lint/tsconfig.lint.json || return 1; fi
    type_check wasm
}

lint_go() {
    for tool in gofumpt goimports; do
        out=$("$tool" -l go) || return 1
        if [ -n "$out" ]; then printf '%s\n' "$out"; return 1; fi
    done
    (cd go && go vet ./... && staticcheck ./... && golangci-lint run ./...)
}

lint_ada() {
    export RICEMATH_ADA_BUILD="$OUT/ada"
    for gpr_dir in /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
        GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$gpr_dir"
    done
    export GPR_PROJECT_PATH
    mkdir -p "$RICEMATH_ADA_BUILD/obj" || return 1
    gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.adb || return 1
    (cd "$RICEMATH_ADA_BUILD" && nice -n 10 gnatcheck \
      -P "$OLDPWD/ada/ricemath_expmath.gpr" -U \
      -rules -from="$OLDPWD/ada/gnatcheck.rules")
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    javac --release 22 -Xlint:all -Werror -d "$OUT/java" java/src/main/java/com/ricemath/expmath/*.java java/src/test/java/com/ricemath/expmath/*.java || return 1
    javadoc -quiet -Xdoclint:all -Werror -d "$OUT/java-doc" java/src/main/java/com/ricemath/expmath/*.java
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() { # a file waits until the modules that it uses exist
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostics" || wait="$wait $f"
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostics" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM -fnot-reserved=AT $books "$f" || return 1
    done
}

lint_perl() {
for f in $(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL'); do
  perl -Iperl/lib -c "$f" || return 1
  if [ "${f##*.}" = pm ]; then
    pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_output"; exit 1; }
    if printf '%s\n' "$pod_output" | sed '/ pod syntax OK\.$/d' | grep -Eiq 'warning|error'; then
      printf '%s\n' "$pod_output"; exit 1
    fi
  fi
done

# Check suppression syntax.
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
' || return 1
# One process applies the same profile to every source and test.
perlcritic --profile perl/.perlcriticrc $(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL') || return 1

for f in $(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL'); do
  perltidy --profile=perl/.perltidyrc -st "$f" >"$OUT/tidy" || return 1
  diff -u "$f" "$OUT/tidy" || return 1
done

}

lint_matlab() {
if grep -rnE 'mh:ignore_style($|[^-]*$)|pragma Justify\([^,)]*\)|pragma Justify\([^,]*,[^,)]*\)' --include='*.m' matlab; then
  echo "a lint exception needs a reason"; exit 1
fi
if grep -rnE 'mh:ignore_style' --include='*.m' matlab | grep -v ' -- [^ ]'; then
  echo "mh:ignore_style needs ' -- <reason>'"; exit 1
fi
for t in mh_style mh_lint mh_metric; do
  if [ "$t" = mh_metric ]; then "$t" --ci matlab || return 1; else "$t" matlab || return 1; fi
done

M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null || return 1
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC || return 1
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c || return 1

}

lint_excel() {
tsc -p excel/tsconfig.json --noEmit || return 1
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts || return 1
for file in $(files excel '*.ts' '*.js' '*.mjs'); do
  awk '
    /eslint-disable/ && $0 !~ /^[[:space:]]*\/\/ eslint-disable-next-line (@[a-zA-Z0-9_-]+\/)?([a-zA-Z0-9_-]+\/)?[a-zA-Z0-9_][a-zA-Z0-9_-]* -- [^[:space:]].*$/ {
      print FILENAME ":" FNR ": eslint-disable needs a named rule and -- <reason>"; bad = 1
    }
    END { exit bad }
  ' "$file" || return 1
done
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests || return 1
prettier --config excel/package.json --check excel || return 1
}

lint_xll() {
XLL_INCLUDE="$(dirname "$(x86_64-w64-mingw32-gcc -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE" || return 1
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c || return 1
}

lint_kotlin() {
    javac --release 22 -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/expmath/*.java || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java" -d "$OUT/kotlin" \
      kotlin/src/main/kotlin/com/ricemath/expmath/kotlin/*.kt kotlin/src/test/kotlin/*.kt
}

lint_php() {
    for f in $(files php '*.php'); do php -l "$f" >/dev/null || return 1; done
}

lint_swift() {
    for f in $(files swift '*.swift'); do swiftc -frontend -parse "$f" || return 1; done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    function=$language
    [ "$language" != excel-xll ] || function=xll
    (lint_"$function") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
