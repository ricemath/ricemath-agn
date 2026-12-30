#!/usr/bin/env bash
# Visual Basic: build the example and the tests over the C# assembly, run both.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

out="target/vb"
mkdir -p "$out/nosrc"
cargo build --release --offline --locked -p ricemath-agn-capi
capi_dir="$PWD/target/release"
test -f "$capi_dir/libricemath_agn_capi.so" || { echo "vb gate: libricemath_agn_capi.so missing" >&2; exit 1; }

# The replay data are the files of tests/data, read by the tests: the C# tests read them the same way.
for p in vb/example/Example.vbproj vb/tests/Ricemath.Agn.Vb.Tests.vbproj; do
    dotnet restore "$p" --nologo -p:RestoreSources="$PWD/$out/nosrc"
    dotnet build "$p" -c Release --no-restore -warnaserror --nologo
done

export RICEMATH_AGN_CAPI_DIR="$capi_dir"
dotnet "$out/bin/Ricemath.Agn.Vb.Tests/Release/net10.0/Ricemath.Agn.Vb.Tests.dll"
dotnet "$out/bin/Example/Release/net10.0/Ricemath.Agn.Vb.Example.dll"
echo "Visual Basic: tests and example passed"
