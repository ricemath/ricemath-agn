#!/usr/bin/env bash
# Builds the Kotlin package over the Java package, runs the tests and the examples of the page.
# Usage: bash kotlin/gate.sh
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
    command -v "$tool" >/dev/null 2>&1 || { echo "kotlin: missing tool: $tool (Java 22 or later)" >&2; exit 1; }
done
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "kotlin: kotlin-stdlib.jar is not in ../lib beside kotlinc" >&2; exit 1; }

python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-agn-capi
lib="$PWD/target/release/libricemath_agn_capi.so"
out=target/kotlin
mkdir -p "$out"
find "$out" -mindepth 1 -delete
mkdir -p "$out/java" "$out/main" "$out/test" "$out/examples" "$out/examples-classes"

javac --release 22 -Xlint:all -Werror -d "$out/java" java/src/com/ricemath/agn/*.java java/generated/com/ricemath/agn/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" kotlin/src/main/kotlin/com/ricemath/agn/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/test" kotlin/src/test/kotlin/*.kt

cp_all="$out/test:$out/main:$out/java:$stdlib"
run() {
    java --enable-native-access=ALL-UNNAMED -Dricemath.agn.library="$lib" -Dricemath.root="$PWD" "$@"
}
for test in coverage replay errors page; do
    run -cp "$cp_all" com.ricemath.agn.kotlin.TestMainKt "$test"
done

python3 -I tools/gen_kotlin.py --examples "$out/examples"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/examples-classes" "$out"/examples/ex*/Example.kt
for dir in "$out"/examples/ex*; do
    number="${dir##*/ex}"
    run -cp "$out/examples-classes:$cp_all" "ex${number}.ExampleKt" > "$dir/actual.txt"
    cmp "$dir/expected.txt" "$dir/actual.txt" || { echo "kotlin: the output of example $number differs from the page" >&2; exit 1; }
done
echo "kotlin: ok"
