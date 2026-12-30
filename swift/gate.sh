#!/usr/bin/env bash
# Builds the C library, builds the Swift package with warnings as errors, runs the XCTest tests,
# then runs the example and compares its output with the page swift/README.md.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
out="$PWD/target/swift"
mkdir -p "$out"
python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-agn-capi
lib="$PWD/target/release"
test -f "$lib/libricemath_agn_capi.so" || { echo "swift: no libricemath_agn_capi.so in target/release" >&2; exit 1; }
flags=(--package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors
    -Xlinker -L -Xlinker "$lib" -Xlinker -rpath -Xlinker "$lib")
# The replay data is tests/data of the repository; the Java step reads the same folder and writes nothing.
swift test "${flags[@]}" 2>&1 | tee "$out/test.log"
executed="$(grep -E 'Executed [0-9]+ tests?' "$out/test.log" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')"
if [ -z "$executed" ] || [ "$executed" -lt 1 ]; then echo "swift: no XCTest test was executed" >&2; exit 1; fi
if grep -Eq "with [1-9][0-9]* failures|error:|skipped" "$out/test.log"; then echo "swift: a test failed or was skipped" >&2; exit 1; fi
echo "swift: $executed XCTest tests ran"
swift build "${flags[@]}"
bin="$(swift build "${flags[@]}" --show-bin-path)"
# The example and its output come from the page.
python3 -I swift/check_page.py "$bin/RiceMathAgnExample" swift/README.md swift/Sources/RiceMathAgnExample/main.swift
