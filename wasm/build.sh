#!/bin/sh
# Builds wasm/ricemath_agn.wasm (not in git). A missing Rust target is an error. Offline.
set -eu
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
export RUSTUP_AUTO_INSTALL=0
export PATH="$HOME/.cargo/bin:$PATH"
if ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    echo "wasm/build.sh: missing Rust target: wasm32-unknown-unknown (rustup target add wasm32-unknown-unknown)" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-agn-wasm --release --target wasm32-unknown-unknown
target_dir="${CARGO_TARGET_DIR:-target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_agn_wasm.wasm" wasm/ricemath_agn.wasm
echo "wasm/ricemath_agn.wasm: $(wc -c < wasm/ricemath_agn.wasm) bytes"
