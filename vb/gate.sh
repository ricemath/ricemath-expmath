#!/usr/bin/env bash
# Visual Basic gate: build the C library, build the VB tests and the example, replay the data, run the page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

echo "== Visual Basic: C library and replay data"
cargo build --release --offline --locked -p ricemath-expmath-capi
lib="$PWD/target/release/libricemath_expmath_capi.so"
out=target/vb
mkdir -p "$out"
# The same command as the C# step of tools/gate.sh, with its own output file.
cargo run --offline --locked -j 2 --quiet -p ricemath-expmath-wasm --example fixture_results > "$out/replay.tsv"

echo "== Visual Basic: build with an empty package source"
rm -rf "$out/nosrc"
mkdir -p "$out/nosrc"
nosrc="$PWD/$out/nosrc"
for project in vb/tests/RiceMath.Expmath.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$project" -c Release -warnaserror -nologo -v q "-p:RestoreSources=$nosrc"
done

echo "== Visual Basic: tests"
RICEMATH_EXPMATH_LIB="$lib" dotnet "$out/bin/RiceMath.Expmath.Vb.Tests/Release/net10.0/RiceMath.Expmath.Vb.Tests.dll" \
  "$out/replay.tsv" vb/README.md

echo "== Visual Basic: example of the page"
python3 - "$out" <<'PY'
import re, sys
out = sys.argv[1]
text = open("vb/README.md", encoding="utf-8").read()
code = re.search(r"```vb\n(.*?)```", text, re.S)
shown = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.S)
if not code or not shown:
    sys.exit("error: Visual Basic: the page has no example or no output")
if code.group(1).strip() != open("vb/example/Program.vb", encoding="utf-8").read().strip():
    sys.exit("error: Visual Basic: the example of the page differs from vb/example/Program.vb")
open(out + "/expected.txt", "w", encoding="utf-8").write(shown.group(1))
PY
RICEMATH_EXPMATH_LIB="$lib" dotnet "$out/bin/Example/Release/net10.0/Example.dll" > "$out/actual.txt"
diff -u "$out/expected.txt" "$out/actual.txt"
echo "Visual Basic: ok"
