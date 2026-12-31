#!/bin/sh
# Builds the files of the npm package @ricemath/agn into wasm/js/: the wasm32-unknown-unknown module as
# ricemath_agn.wasm (through wasm/build.sh). The licence files of wasm/js/ are tracked copies.
# The .wasm copy is git-ignored. Usage: wasm/build-npm.sh
set -eu
cd "$(dirname "$0")/.."
sh wasm/build.sh
cp wasm/ricemath_agn.wasm wasm/js/ricemath_agn.wasm
echo "wasm/build-npm.sh: wrote wasm/js/ricemath_agn.wasm"
