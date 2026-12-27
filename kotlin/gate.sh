#!/usr/bin/env bash
# Kotlin package gate: build the C library, compile Java and Kotlin, replay the data, run the page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
  command -v "$tool" >/dev/null 2>&1 || { echo "error: Kotlin: $tool is not installed" >&2; exit 1; }
done
kotlin_home="$(dirname "$(readlink -f "$(command -v kotlinc)")")/.."
stdlib="$kotlin_home/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "error: Kotlin: kotlin-stdlib.jar is not in $kotlin_home/lib" >&2; exit 1; }
stdlib="$(readlink -f "$stdlib")"

echo "== Kotlin: C library, replay data, Java and Kotlin sources"
cargo build --release --offline --locked -p ricemath-expmath-capi
lib="$PWD/target/release/libricemath_expmath_capi.so"
out=target/kotlin
mkdir -p "$out/java" "$out/classes" "$out/example"
# The same command as the Java step of tools/gate.sh, with its own output file.
cargo run --offline --locked -j 2 --quiet -p ricemath-expmath-wasm --example fixture_results > "$out/replay.tsv"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/expmath/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/expmath/kotlin/*.kt kotlin/src/test/kotlin/*.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.expmath.lib="$lib" \
    -Dricemath.expmath.replay="$out/replay.tsv" \
    -cp "$out/java:$out/classes:$stdlib" "$@"
}
for name in coverage replay errors page; do
  echo "== Kotlin test: $name"
  run TestMainKt "$name"
done

echo "== Kotlin: example of the page"
run TestMainKt page "$out/example/Example.kt" "$out/example/expected.txt"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" "$out/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.expmath.lib="$lib" \
  -cp "$out/java:$out/classes:$out/example/classes:$stdlib" ExampleKt > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt"
echo "Kotlin: GATE OK"
