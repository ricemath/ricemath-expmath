#!/usr/bin/env bash
# Swift package gate: build the C library, replay the data, run the tests, run the page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "Swift gate error: $*" >&2; exit 1; }

cargo build --release --offline --locked -p ricemath-expmath-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_expmath_capi.so" ] || fail "target/release/libricemath_expmath_capi.so was not built"

# The same command as the Java step of tools/gate.sh, with its output in target/swift/.
mkdir -p target/swift
cargo run --offline --locked -j 2 --quiet -p ricemath-expmath-wasm --example fixture_results > target/swift/replay.tsv
[ -s target/swift/replay.tsv ] || fail "the replay data is empty"

link=(-Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")
out=$(swift test --package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors "${link[@]}" 2>&1) \
  || { echo "$out" | tail -60; fail "swift test failed"; }
echo "$out" | grep -E "^(replay|not in this package)|Executed [0-9]+ tests?" | tail -8 || true
count=$(echo "$out" | grep -oE "Executed [0-9]+ tests?" | tail -1 | grep -oE "[0-9]+" || true)
[ -n "${count:-}" ] && [ "$count" -gt 0 ] || fail "no XCTest test was executed"
if echo "$out" | grep -qE "skipped|warning:"; then
  echo "$out" | grep -E "skipped|warning:" | head
  fail "a test was skipped or the build has a warning"
fi
echo "Swift: $count tests executed"

# The example of the page: the code must be the example program, and its output must match the page.
swift build --package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors \
  --product RiceMathExpmathExample "${link[@]}"
python3 -I - "$PWD/swift/README.md" "$PWD/swift/Sources/RiceMathExpmathExample/main.swift" \
  "$PWD/target/swift/debug/RiceMathExpmathExample" <<'PY'
import re, subprocess, sys
page, source, binary = sys.argv[1:4]
text = open(page, encoding="utf-8").read()
part = text[text.index("\n## Complete example"):]
code = re.search(r"```swift\n(.*?)\n```", part, re.DOTALL)
want = re.search(r"Output:\n\n```text\n(.*?)\n```", part, re.DOTALL)
if not code or not want:
    sys.exit("Swift gate error: the page has no complete example or no output")
if code.group(1).strip() != open(source, encoding="utf-8").read().strip():
    sys.exit("Swift gate error: the example of the page differs from the example program")
got = subprocess.run([binary], capture_output=True, text=True, check=True).stdout
if got.strip() != want.group(1).strip():
    sys.exit("Swift gate error: the output of the example differs from the page:\n" + got)
print("Swift: the page example ran and its output agrees")
PY
