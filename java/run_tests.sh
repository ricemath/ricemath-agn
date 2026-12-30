#!/bin/sh
# Builds the Java package with the strict flags, makes the javadoc, and runs the test programs.
# Usage: sh java/run_tests.sh [LIBRARY_PATH]   (default: target/debug/libricemath_agn_capi.so)
set -eu
cd "$(dirname "$0")/.."
for tool in java javac javadoc; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "java: missing tool: $tool (Java 22 or later)" >&2
        exit 1
    fi
done
lib="${1:-${CARGO_TARGET_DIR:-target}/debug/libricemath_agn_capi.so}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 -I tools/gen_java.py --check
javac --release 22 -Xlint:all -Werror -d "$work/classes" java/src/com/ricemath/agn/*.java \
    java/generated/com/ricemath/agn/*.java
javadoc -quiet -Xdoclint:all -Werror -d "$work/doc" -sourcepath java/src:java/generated com.ricemath.agn
javac --release 22 -Xlint:all,-processing -Werror -cp "$work/classes" -d "$work/tests" java/test/com/ricemath/agn/*.java
for test in ReplayTest CoverageTest ErrorsTest ThreadsTest ConfigTest ReadmeTest; do
    java --enable-native-access=ALL-UNNAMED -Dricemath.agn.library="$lib" -Dricemath.root="$PWD" \
        -cp "$work/classes:$work/tests" "com.ricemath.agn.$test"
done
