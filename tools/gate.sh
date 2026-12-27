#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# Keep tool caches writable when the user's cache directory is read-only.
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/gate-cache}"
export CARGO_NET_OFFLINE=true
# A missing program is an error in the gate (see tests/tool_present/mod.rs).
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed 2>/dev/null) || fail "cannot list installed Rust targets"
  case "
$installed
" in
    *"
$1
"*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

# Check every prerequisite before invoking cargo or starting any build.
for tool in c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy \
  podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc \
  eslint prettier aarch64-linux-gnu-gcc qemu-aarch64 gfortran fpm; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
python3 -c 'import setuptools' >/dev/null 2>&1 || fail "required Python module setuptools is missing"
python3 -c 'import wheel' >/dev/null 2>&1 || fail "required Python module wheel is missing"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is not installed"
done
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
shopt -s nullglob
for workflow in .github/workflows/*.yml; do
  line_number=0
  while IFS= read -r line || [ -n "$line" ]; do
    line_number=$((line_number + 1))
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]]; then
      if [[ ! "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[a-zA-Z0-9_.-]+/[a-zA-Z0-9_.-]+(/[a-zA-Z0-9_./-]+)?@[a-fA-F0-9]{40}\ \#\ [^[:space:]].*$ ]]; then
        fail "$workflow:$line_number: workflow action is not pinned by full commit hash with a tag"
      fi
    fi
  done < "$workflow"
done
shopt -u nullglob

step "workflow action pins: full sha, and the publish action names a real commit"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "npm workflow: publish only from a tag in environment npm; a manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "workflows name no retired macOS runner (macos-13, macos-14)"
python3 -I - <<'PY_RETIRED_RUNNERS'
import re
import sys
from pathlib import Path

retired = re.compile(r"macos-1[34](?![0-9])")
bad = []
for path in sorted(Path(".github/workflows").glob("*.yml")):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if retired.search(line):
            bad.append(f"{path}:{number}: retired runner (use macos-15-intel or macos-15)")
if bad:
    sys.exit("\n".join(bad))
PY_RETIRED_RUNNERS

step "wheels.yml publishes to PyPI from py-v tags only"
python3 -I - <<'PY_WHEELS_PUBLISH'
import re
from pathlib import Path


def check_wheels(text):
    """Return an error message for a wheels.yml that breaks the publish rules, or None."""
    lines = text.splitlines()
    if not re.search(r'^\s*tags:\s*\[\s*"py-v\*"\s*\]\s*$', text, re.M):
        return "trigger must be tags py-v*"
    if re.search(r'"v\*"|\'v\*\'|^\s*-\s*["\']?v\*', text, re.M):
        return "a v* tag trigger must not start the wheels workflow"
    if not re.search(r"^\s*workflow_dispatch:", text, re.M):
        return "workflow_dispatch trigger is required"
    blocks = {}
    current = None
    in_jobs = False
    for line in lines:
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if in_jobs and re.match(r"^\S", line):
            in_jobs = False
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line) if in_jobs else None
        if match:
            current = match.group(1)
            blocks[current] = []
        elif current is not None:
            blocks[current].append(line)
    if "publish" not in blocks:
        return "missing job publish"
    publish = "\n".join(blocks["publish"])
    # A job whose artifacts are all named extra- feeds no release: publish takes only wheels-*.
    def extra_only(body):
        names = re.findall(r"^\s*name:\s*(\S+)\s*$", body, re.M)
        uploads = [n for n in names if n.startswith(("wheels-", "extra-"))]
        return bool(uploads) and all(n.startswith("extra-") for n in uploads)

    build_jobs = [
        name
        for name in blocks
        if name != "publish" and not extra_only("\n".join(blocks[name]))
    ]
    if not build_jobs:
        return "no build job before publish"
    if not re.search(r"^    needs:\s*(\[.*\]|" + "|".join(build_jobs) + r")\s*$", publish, re.M):
        return "publish must need the build jobs"
    for name in build_jobs:
        if re.search(r"id-token:\s*write", "\n".join(blocks[name])):
            return "only the publish job may have id-token: write"
    if not re.search(r"^\s*id-token:\s*write\s*$", publish, re.M):
        return "publish must have id-token: write"
    if not re.search(r"^\s*if:\s*startsWith\(github\.ref, 'refs/tags/py-v'\)\s*$", publish, re.M):
        return "publish must run only on refs/tags/py-v"
    if not re.search(r"^\s*name:\s*pypi\s*$", publish, re.M):
        return "publish must use environment pypi"
    if not re.search(r"^\s*url:\s*https://pypi\.org/p/pyrmathexpmath\s*$", publish, re.M):
        return "environment url must be https://pypi.org/p/pyrmathexpmath"
    if "python/pyproject.toml" not in publish or "py-v" not in publish:
        return "publish must check the version against the py-v tag"
    if not re.search(r"pypa/gh-action-pypi-publish@[a-fA-F0-9]{40}", publish):
        return "publish must use pypa/gh-action-pypi-publish pinned by full commit hash"
    if not re.search(r"^\s*packages-dir:\s*dist\s*$", publish, re.M):
        return "publish must set packages-dir: dist"
    return None


PY_WHEELS_TEXT = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
error = check_wheels(PY_WHEELS_TEXT)
if error:
    raise SystemExit("wheels.yml: " + error)
PY_WHEELS_PUBLISH

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("release files: " + message)


try:
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
except (OSError, ValueError) as error:
    raise SystemExit("release files: " + str(error)) from error
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"(cff-version|title|license):[ \t]*(.*)", line)
    if match:
        key, value = match.groups()
        require(key not in fields, "duplicate CITATION.cff " + key)
        fields[key] = value.strip()
    owner = re.fullmatch(r'\s*(?:-\s+)?(orcid|doi|date-released):[ \t]*(.*)', line)
    if owner:
        key, value = owner.groups()
        require(value.strip() == '\"\"', "CITATION.cff " + key + " must be empty")
require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(fields.get("license") == '\"MIT OR Apache-2.0\"', "CITATION.cff license must be MIT OR Apache-2.0")
title = fields.get("title", "")
if title.startswith('"'):
    try:
        title = json.loads(title)
    except ValueError as error:
        raise SystemExit("release files: invalid CITATION.cff title") from error
require(isinstance(title, str) and bool(title.strip()), "CITATION.cff title is required")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", ".zenodo.json " + key + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "Python package version equals the crate version"
python3 -I - <<'PY_VERSION'
import tomllib
from pathlib import Path

crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
python = tomllib.loads(Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
if python != crate:
    raise SystemExit(f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}")
PY_VERSION

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile

LIMIT = 5000000
FIXED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Files that tests under tests/ read (see the include key of Cargo.toml).
EXTRA = (
    "PLAN.md", "docs/guide/", ".cargo/config.toml",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def allowed(path):
    if path in FIXED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    listing = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    raise SystemExit("crates.io package: cargo package --list failed: " + str(error)) from error
if listing.returncode != 0:
    raise SystemExit("crates.io package: cargo package --list failed:\n" + listing.stderr)
paths = [line.strip() for line in listing.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        raise SystemExit("crates.io package: path not allowed in the package: " + path)
for path in REQUIRED:
    if path not in paths:
        raise SystemExit("crates.io package: required file not in the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    raise SystemExit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY_PACKAGE

step "crates.io package: tests run from the unpacked package (no python3, node or git)"
python3 -I - <<'PY_UNPACKED'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = os.getcwd()
target = os.path.join(repo, "target", "package-test")
for old in glob.glob(os.path.join(repo, "target", "package", "ricemath-expmath-*.crate")):
    os.remove(old)
done = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if done.returncode != 0:
    raise SystemExit("unpacked package: cargo package failed:\n" + done.stderr)
crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-expmath-*.crate"))
if len(crates) != 1:
    raise SystemExit("unpacked package: expected exactly one .crate file, found " + str(len(crates)))
work = tempfile.mkdtemp(prefix="expmath-unpacked-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work, filter="data")
    roots = glob.glob(os.path.join(work, "ricemath-expmath-*"))
    if len(roots) != 1:
        raise SystemExit("unpacked package: expected one folder in the .crate file")
    # A thin PATH: links to the build tools, and scripts that stand in for the other programs.
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        script = os.path.join(bin_dir, tool)
        with open(script, "w", encoding="utf-8") as handle:
            handle.write("#!/bin/sh\necho 'gate: " + tool + " is not available in the package test' >&2\nexit 127\n")
        os.chmod(script, 0o755)
    env = {key: value for key, value in os.environ.items() if key != "RICEMATH_REPO_TESTS"}
    env["PATH"] = bin_dir
    env["CARGO_TARGET_DIR"] = target
    env["CARGO_NET_OFFLINE"] = "true"
    # A test program of an earlier run holds the path of its deleted folder: build the package afresh.
    subprocess.run(
        ["cargo", "clean", "--offline", "-p", "ricemath-expmath"], cwd=roots[0], env=env,
        capture_output=True, text=True, check=False,
    )
    run = subprocess.run(
        ["cargo", "test", "--offline"], cwd=roots[0], env=env,
        capture_output=True, text=True, check=False,
    )
    if run.returncode != 0:
        sys.stdout.write(run.stdout)
        sys.stdout.write(run.stderr)
        raise SystemExit("unpacked package: cargo test failed")
    counts = [int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", run.stdout, re.M)]
    total = sum(counts)
    print(f"unpacked package: {len(counts)} test programs, {total} tests passed")
    if total == 0:
        raise SystemExit("unpacked package: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_UNPACKED

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register and method sections"
python3 -I tests/bibliography/run_tests.py
python3 -I tools/bibliography.py --check

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "user text: no plan row, no task name, no Row or task before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "public functions have Usage, Examples, See also and required Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "batch benchmark document and README checks"
cargo test --offline --locked $J -p ricemath-expmath --bench batch
cargo test --offline --locked $J -p ricemath-expmath --features simd --bench batch

step "ARM64 SIMD clippy and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J -p ricemath-expmath --all-targets --features simd --target aarch64-unknown-linux-gnu -- -D warnings
cargo clippy --offline --locked $J -p ricemath-expmath --lib --no-default-features --features simd --target aarch64-unknown-linux-gnu -- -D warnings
cargo test --offline --locked $J -p ricemath-expmath --features simd --target aarch64-unknown-linux-gnu --test batch_simd
cargo test --offline --locked $J -p ricemath-expmath --release --features simd --target aarch64-unknown-linux-gnu --test batch --test batch_simd
cargo test --offline --locked $J -p ricemath-expmath --release --no-default-features --features simd --target aarch64-unknown-linux-gnu --test batch --test batch_simd

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test

step "third-party notices: NOTICE holds the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check

step "npm package and C archive stage the same NOTICE, LICENSE-MIT and LICENSE-APACHE as the root"
python3 -I - <<'PY_STAGED_NOTICE'
import json
from pathlib import Path

files = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
build = Path("wasm/build-npm.sh").read_text(encoding="utf-8")
npm = json.loads(Path("wasm/js/package.json").read_text(encoding="utf-8"))["files"]
capi = Path(".github/workflows/c-release.yml").read_text(encoding="utf-8")
for name in files:
    if f"{name}" not in build or f'"{name}"' not in json.dumps(npm):
        raise SystemExit(f"npm: {name} is not staged or not listed in wasm/js/package.json")
    if f"cp LICENSE-MIT LICENSE-APACHE NOTICE " not in capi:
        raise SystemExit("C archive: c-release.yml does not copy NOTICE with the licence files")
PY_STAGED_NOTICE
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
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
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || { echo 'Go module must use only the standard library'; exit 1; }
cargo build --offline --locked $J --release -p ricemath-expmath-capi
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || { echo "Go fixture copy $f differs from tests/fixtures/$(basename "$f")"; exit 1; }
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)

step "COBOL: build and run every test of cobol/ (GnuCOBOL 3 or later; a missing cobc is an error)"
require_tool cobc
cargo build --offline --locked $J --release -p ricemath-expmath-capi
bash cobol/run-tests.sh

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Ada: strict build, format, lint, SPARK silver, AUnit"
ada_checks() {
  export RICEMATH_ADA_BUILD="$PWD/target/ada"
  local gpr_dir gnatcheck_bin="$HOME/.local/opt/gnatcheck/gate-bin"
  for gpr_dir in /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
    GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$gpr_dir"
  done
  export GPR_PROJECT_PATH
  # The gnatcheck install lives outside the default PATH; put it first when it is there.
  if [ -d "$gnatcheck_bin" ]; then PATH="$gnatcheck_bin:$PATH"; export PATH; fi

  if ! command -v gprbuild >/dev/null 2>&1; then
    printf 'SKIPPED: %s\n' gnatformat gnatcheck gnatprove
    printf 'FAILED: gprbuild is missing\n' >&2
    printf 'FAILED: AUnit needs gprbuild\n' >&2
    return 1
  fi
  mkdir -p "$RICEMATH_ADA_BUILD"
  nice -n 10 gprbuild -p -P ada/ricemath_expmath.gpr -j2

  if command -v gnatformat >/dev/null 2>&1; then
    gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.adb
  else
    printf 'SKIPPED: gnatformat\n'
  fi
  if command -v gnatcheck >/dev/null 2>&1; then
    # A non-zero exit fails the gate; the findings are in gnatcheck.out in the object folder.
    if ! (cd "$RICEMATH_ADA_BUILD" && nice -n 10 gnatcheck \
      -P "$OLDPWD/ada/ricemath_expmath.gpr" -U \
      -rules -from="$OLDPWD/ada/gnatcheck.rules"); then
      cat "$RICEMATH_ADA_BUILD/obj/gnatcheck.out" 2>/dev/null || true
      printf 'FAILED: gnatcheck reported findings or an error\n' >&2
      return 1
    fi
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
  mkdir -p "$RICEMATH_ADA_BUILD/tests" "$RICEMATH_ADA_BUILD/bin"
  if ! command -v gprls >/dev/null 2>&1 || ! gprls -P ada/tests.gpr -s >/dev/null 2>&1; then
    printf 'FAILED: AUnit project aunit.gpr not found\n' >&2
    return 1
  fi
  rm -rf "$RICEMATH_ADA_BUILD/tests" "$RICEMATH_ADA_BUILD/bin/check_api"
  nice -n 10 gprbuild -p -P ada/tests.gpr -j2 check_api.adb -eI3
  local ada_log ada_status=0
  ada_log="$(mktemp)"
  "$RICEMATH_ADA_BUILD/bin/check_api" >"$ada_log" 2>&1 || ada_status=$?
  cat "$ada_log"
  rm -f "$ada_log"
  if [ "$ada_status" -ne 0 ]; then
    printf 'FAILED: AUnit tests, exit status %s\n' "$ada_status" >&2
    return 1
  fi
}
ada_checks

step "Ada: gate regression tests"
node --input-type=module <<'ADA_TESTS'
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const read = path => readFileSync(path, 'utf8');
const gate = read('tools/gate.sh');
const checks = gate.match(/^ada_checks\(\) \{[\s\S]*?^\}/m)[0];

test('Given no gprbuild, when the Ada gate runs, then it fails and names gprbuild and AUnit', () => {
  const result = spawnSync('/bin/bash', ['-c', `${checks}\nada_checks`], {
    cwd: process.cwd(), env: { PATH: '/nonexistent' }, encoding: 'utf8', timeout: 5000,
  });
  assert.notEqual(result.status, 0);
  assert.deepEqual(result.stdout.trim().split('\n'), [
    'gnatformat', 'gnatcheck', 'gnatprove',
  ].map(tool => 'SKIPPED: ' + tool));
  assert.match(result.stderr, /FAILED: gprbuild/);
  assert.match(result.stderr, /FAILED: AUnit/);
  assert.doesNotMatch(result.stdout, /SKIPPED: (?:gprbuild|AUnit)/);
});

test('Given crate metadata, when versions and license are read, then Ada matches Rust', () => {
  const cargo = read('Cargo.toml');
  const alire = read('ada/alire.toml');
  const version = cargo.match(/^version = "([^"]+)"/m)[1];
  assert.equal(alire.match(/^version = "([^"]+)"/m)[1], version);
  const spec = read('ada/src/ricemath_expmath.ads');
  assert.equal(spec.match(/Version\s*: constant String := "([^"]+)"/)[1], version);
  assert.match(alire, /^licenses = "MIT OR Apache-2.0"$/m);
});

test('Given a gate run, when Ada paths are inspected, then no build files exist', () => {
  const files = readdirSync('ada', { recursive: true, withFileTypes: true })
    .filter(entry => entry.isFile())
    .map(entry => entry.parentPath + '/' + entry.name);
  assert.ok(files.length > 0, 'Ada files are present');
  for (const file of files) {
    assert.doesNotMatch(file, /\.(?:o|ali|a|bexch|lexch|cgpr|spark|stdout|stderr)$/);
  }
});
ADA_TESTS

step "C library: the header is generated and valid C99"
python3 -I tools/gen_capi.py --check
printf '#include "ricemath_expmath.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-expmath-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: the header names equal the exported symbols"
sed -nE 's/^(int32_t |const char \*)(rm_expmath_[a-z0-9_]+)\(.*/\2/p' capi/include/ricemath_expmath.h | LC_ALL=C sort > target/capi/names.header
nm -D --defined-only target/release/libricemath_expmath_capi.so | awk '$3 ~ /^rm_expmath_/ { print $3 }' | LC_ALL=C sort > target/capi/names.library
test -s target/capi/names.header
diff -u target/capi/names.header target/capi/names.library

step "C library: no_std code on the host"
cargo rustc --offline --locked $J -p ricemath-expmath-capi --lib --crate-type rlib --no-default-features -- -D warnings

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-expmath-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_expmath_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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


step "Java: required JDK tools, Java 22 FFM binding, replay, and documentation"
for tool in javac java javadoc jar; do require_tool "$tool"; done
mkdir -p target/java target/java-doc
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/expmath/*.java java/src/test/java/com/ricemath/expmath/*.java
cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/java-replay.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.expmath.lib="$PWD/target/release/libricemath_expmath_capi.so" -cp target/java com.ricemath.expmath.BindingTest
javadoc -quiet -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/expmath/*.java

step "Java: bundled jar replay, platform diagnostic, cleanup, and Maven metadata"
node --test java/check-package.mjs
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) fail "unsupported Java gate architecture $(uname -m)" ;;
esac
java_resources="target/java-resources/native/linux-$java_arch"
mkdir -p "$java_resources" target/java-jar-test
cp target/release/libricemath_expmath_capi.so "$java_resources/"
# Recompile main classes separately so the tested distribution contains only the API.
mkdir -p target/java-main
javac --release 22 -Xlint:all -Werror -d target/java-main java/src/main/java/com/ricemath/expmath/*.java
jar --create --file target/ricemath-expmath.jar -C target/java-main . -C target/java-resources native
javac --release 22 -Xlint:all -Werror -cp target/ricemath-expmath.jar -d target/java-jar-test java/src/test/java/com/ricemath/expmath/*.java
(
  unset RICEMATH_EXPMATH_LIB JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS LD_LIBRARY_PATH DYLD_LIBRARY_PATH
  java --enable-native-access=ALL-UNNAMED -cp target/ricemath-expmath.jar:target/java-jar-test com.ricemath.expmath.BindingTest --replay
  java --enable-native-access=ALL-UNNAMED -cp target/ricemath-expmath.jar:target/java-jar-test com.ricemath.expmath.PackagingTest
)

step "C#: required .NET SDK, build without a package source, format, and replay (csharp/)"
require_tool dotnet
mkdir -p target/csharp
printf '<configuration><packageSources><clear /></packageSources></configuration>\n' > target/csharp/nuget.config
dotnet build csharp/tests/RiceMath.Expmath.Tests.csproj --configfile target/csharp/nuget.config -nologo -v q -warnaserror
dotnet format csharp/tests/RiceMath.Expmath.Tests.csproj --verify-no-changes --no-restore
cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/csharp-replay.tsv
RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so" dotnet target/csharp/bin/RiceMath.Expmath.Tests/Debug/net10.0/RiceMath.Expmath.Tests.dll target/csharp-replay.tsv

step "C#: pack the NuGet package, check its metadata, replay against the local package only (csharp/)"
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -m)" in aarch64|arm64) cs_rid=linux-arm64 ;; *) cs_rid=linux-x64 ;; esac
rm -rf target/csharp-native target/csharp-nupkg target/csharp-consumer target/csharp-packages
mkdir -p "target/csharp-native/$cs_rid/native" target/csharp-nupkg target/csharp-consumer
cp target/release/libricemath_expmath_capi.so "target/csharp-native/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.Expmath.csproj --configfile target/csharp/nuget.config -nologo -v q -c Release \
  -p:ExpmathVersion="$cs_version" -p:NativeDir="$PWD/target/csharp-native" -o target/csharp-nupkg
python3 -I - "$cs_version" "$cs_rid" <<'PY'
import re
import sys
import zipfile

version, rid = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(f"target/csharp-nupkg/RiceMath.Expmath.{version}.nupkg") as z:
    names = z.namelist()
    spec = z.read("RiceMath.Expmath.nuspec").decode()


def tag(name):
    m = re.search(rf"<{name}(?: [^>]*)?>([^<]*)</{name}>", spec)
    return m.group(1) if m else None


assert tag("id") == "RiceMath.Expmath", tag("id")
assert tag("version") == version, (tag("version"), version)
assert re.search(r'<license type="expression">MIT OR Apache-2\.0</license>', spec), "licence"
assert re.search(r"<readme>README\.md</readme>", spec), "readme"
assert re.search(r'<repository [^>]*url="https://github\.com/ricemath/ricemath-expmath"', spec), "repository"
assert tag("projectUrl") in ("https://ricemath.com", "https://ricemath.com/"), tag("projectUrl")
assert "<dependency " not in spec, "the package has a dependency"
assert f"runtimes/{rid}/native/libricemath_expmath_capi.so" in names, names
assert any(n.endswith("RiceMath.Expmath.xml") for n in names), "xml documentation"
PY
printf '<configuration><packageSources><clear /><add key="local" value="%s" /></packageSources></configuration>\n' "$PWD/target/csharp-nupkg" > target/csharp-consumer/nuget.config
cp csharp/tests/Program.cs target/csharp-consumer/Program.cs
cat > target/csharp-consumer/Consumer.csproj <<EOF
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <RestorePackagesPath>$PWD/target/csharp-packages</RestorePackagesPath>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="RiceMath.Expmath" Version="$cs_version" />
  </ItemGroup>
</Project>
EOF
dotnet build target/csharp-consumer/Consumer.csproj --configfile target/csharp-consumer/nuget.config -nologo -v q -warnaserror -o target/csharp-consumer/out
(
  unset RICEMATH_EXPMATH_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH
  dotnet target/csharp-consumer/out/Consumer.dll target/csharp-replay.tsv
)

step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r -d '' f; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_output"; exit 1; }
    if printf '%s\n' "$pod_output" | sed '/ pod syntax OK\.$/d' | grep -Eiq 'warning|error'; then
      printf '%s\n' "$pod_output"; exit 1
    fi
  fi
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0 | sort -z)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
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
'
while IFS= read -r -d '' f; do
  perlcritic --profile perl/.perlcriticrc "$f"
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0 | sort -z)

step "Perl: perltidy -st shows no change"
while IFS= read -r -d '' f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0 | sort -z)

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and passes outside the repository"
cpan_src=$(mktemp -d)
cpan_out=$(mktemp -d)
cp -R perl/. "$cpan_src/"
(
  cd "$cpan_src"
  perl Makefile.PL >/dev/null
  make distcheck
  make dist >/dev/null
  tar -xzf Math-RiceMath-Expmath-v0.1.2.tar.gz -C "$cpan_out"
)
(
  cd "$cpan_out/Math-RiceMath-Expmath-v0.1.2"
  perl Makefile.PL >/dev/null
  make test
)

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-expmath-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_expmath_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python
step "Python: public names are fully typed (pyright --verifytypes, 100 percent)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathexpmath --ignoreexternal
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python target/wheels
# Clear wheels left by an earlier run before the tests look at target/wheels; the wheel step below rebuilds it.
find target/wheels -maxdepth 1 -name 'pyrmathexpmath-*.whl' -delete
cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so" RICEMATH_EXPMATH_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyo3 package python/pyo3 (fmt, clippy, unit tests, build, pytest)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo test --offline --locked $J --quiet --manifest-path python/pyo3/Cargo.toml
cargo build --offline --locked $J --quiet --release --manifest-path python/pyo3/Cargo.toml
# python/pyo3/tests/conftest.py adds this folder to pyrmathexpmath.__path__ for _native_pyo3.
mkdir -p target/pyo3
cp python/pyo3/target/release/lib_native_pyo3.so target/pyo3/_native_pyo3.abi3.so
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_EXPMATH_PYO3_DIR="$PWD/target/pyo3" RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests

step "Python: wheel build (maturin, pyo3 abi3), fresh install and replay through pyo3"
# The licence files and NOTICE are copied into python/ for the build (tools/python/stage_licences.sh); the copies are not in git.
bash tools/python/stage_licences.sh
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
mkdir -p target/wheels target/wheel-run
find target/wheels -maxdepth 1 -name 'pyrmathexpmath-*.whl' -delete
# The ctypes layer needs its C library and header in the wheel (gitignored _lib/, listed in pyproject include).
mkdir -p python/pyrmathexpmath/_lib
cp capi/include/ricemath_expmath.h target/release/libricemath_expmath_capi.so python/pyrmathexpmath/_lib/
(cd python && PYTHONDONTWRITEBYTECODE=1 maturin build --quiet --release --offline --locked $J -o ../target/wheels)
wheels="$(find target/wheels -maxdepth 1 -name 'pyrmathexpmath-0.1.2-cp311-abi3-*.whl')"
test "$(printf '%s\n' "$wheels" | grep -c .)" -eq 1 || { echo "want exactly one pyrmathexpmath abi3 wheel: $wheels"; exit 1; }
python3 -I tools/python/check_wheel_licences.py target/wheels
python3 -I - "$wheels" <<'PY_WHEEL_LICENCES'
import sys
import zipfile
from pathlib import Path

# The wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE, byte for byte equal to the root files.
with zipfile.ZipFile(sys.argv[1]) as wheel:
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        members = [m for m in wheel.namelist() if m.endswith("/licenses/" + name)]
        if len(members) != 1:
            sys.exit(f"wheel: want one {name} under licenses/, found {members}")
        if wheel.read(members[0]) != Path(name).read_bytes():
            sys.exit(f"wheel: {members[0]} differs from the root {name}")
PY_WHEEL_LICENCES
# List the wheel once: piping the listing into `grep -q` closes the pipe early, and the
# BrokenPipeError of python3 -m zipfile then fails the step under pipefail.
wheel_list="$(python3 -m zipfile -l "$wheels")"
grep -q 'pyrmathexpmath/_native_pyo3\.abi3\.so' <<<"$wheel_list" || { echo "no pyo3 module in $wheels"; exit 1; }
grep -q 'pyrmathexpmath/_native\.py' <<<"$wheel_list" || { echo "no ctypes layer in $wheels"; exit 1; }
grep -q 'pyrmathexpmath/_lib/ricemath_expmath\.h' <<<"$wheel_list" || { echo "no ctypes header in $wheels"; exit 1; }
# A fresh virtual environment each run; pytest comes from the system site packages.
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$wheels"
(cd target/wheel-run && env -u RICEMATH_EXPMATH_LIB -u PYTHONPATH -u RICEMATH_EXPMATH_PYO3_DIR PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_EXPMATH_RESULTS="$PWD/../python/fixture_results.tsv" \
  "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . \
  "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py")
(cd target/wheel-run && env -u PYTHONPATH "$OLDPWD/target/wheel-venv/bin/python" -c \
  'import pathlib, sys, pyrmathexpmath; n = sys.modules["pyrmathexpmath._native_pyo3"]; assert "site-packages" in str(pathlib.Path(n.__file__)), n.__file__')

step "Python: keep.rs lists every exported C function; header copy equals the C header"
python3 -I tools/gen_keep.py --check
cmp capi/include/ricemath_expmath.h python/pyrmathexpmath/ricemath_expmath.h

step "Python: free-threaded feature checks with the normal Python"
cargo check --offline --locked $J --quiet --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml

step "Python: source package holds the Rust sources and no built library; install it with no C library"
mkdir -p target/sdist
find target/sdist -maxdepth 1 -name '*.tar.gz' -delete
# The script takes the licence copies out of python/ while maturin runs and puts them back on exit.
bash tools/python/build_sdist.sh target/sdist
python3 -I - target/sdist <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"want exactly one source package in {sys.argv[1]}: {archives}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
bad = [n for n in names if n.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    raise SystemExit(f"built files in the source package: {bad}")
need = ["Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
        "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs"]
missing = [n for n in need if n not in names]
if missing:
    raise SystemExit(f"missing from the source package: {missing}")
for prefix in ("src/", "capi/src/", "python/pyo3/src/"):
    if not any(n.startswith(prefix) and n.endswith(".rs") for n in names):
        raise SystemExit(f"no Rust source under {prefix}")
PY_SDIST
CARGO_NET_OFFLINE=true bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv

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
  if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
done

step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-expmath-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_expmath_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_EXPMATH_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "R: build the package against the C library and run testthat (r/)"
cargo build --offline --locked $J --release -p ricemath-expmath-capi
bash tools/r_check.sh

step "Fortran: build the module with fpm, run its tests and the README example (fortran/)"
cargo build --offline --locked $J --release -p ricemath-expmath-capi
cmp LICENSE-MIT fortran/LICENSE-MIT
cmp LICENSE-APACHE fortran/LICENSE-APACHE
mkdir -p target/fortran
(
  cd fortran
  export LD_LIBRARY_PATH="$PWD/../target/release"
  fpm test --flag "-std=f2018 -Wall -fcheck=bounds" --link-flag "-L$LD_LIBRARY_PATH"
  # Build first, so that the output of the run holds the example's lines only.
  fpm build --link-flag "-L$LD_LIBRARY_PATH"
  fpm run --example quickstart --link-flag "-L$LD_LIBRARY_PATH" >../target/fortran/example.actual
)
awk '
  $0 == "<!-- expected output of fortran/example/quickstart.f90 -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' fortran/README.md >target/fortran/example.expected
test -s target/fortran/example.expected
diff -u target/fortran/example.expected target/fortran/example.actual

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: no excel/tools/addin.mjs"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
while IFS= read -r -d '' file; do
  awk '
    /eslint-disable/ && $0 !~ /^[[:space:]]*\/\/ eslint-disable-next-line (@[a-zA-Z0-9_-]+\/)?([a-zA-Z0-9_-]+\/)?[a-zA-Z0-9_][a-zA-Z0-9_-]* -- [^[:space:]].*$/ {
      print FILENAME ":" FNR ": eslint-disable needs a named rule and -- <reason>"; bad = 1
    }
    END { exit bad }
  ' "$file"
done < <(find excel -type f \( -name '*.ts' -o -name '*.js' -o -name '*.mjs' \) -print0)
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: no excel/manifest.xml"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_EXPMATH_WASM="$PWD/target/wasm/ricemath_expmath_wasm.wasm" RICEMATH_EXPMATH_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: no excel/tools/addin.mjs"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-expmath-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-expmath-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_expmath_capi.a"
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_expmath.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-expmath-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_expmath.xll target/xll/fixture_results.tsv tests/fixtures

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
