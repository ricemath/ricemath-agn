#!/bin/sh
# Builds excel-xll/build/ricemath_agn.xll (Windows, 64-bit) and the host test program.
# Needs: cargo with the target x86_64-pc-windows-gnu, x86_64-w64-mingw32-gcc.
set -eu
cd "$(dirname "$0")/.."
target_dir="${CARGO_TARGET_DIR:-target}"
out=excel-xll/build
mkdir -p "$out"
for tool in x86_64-w64-mingw32-gcc x86_64-w64-mingw32-objdump; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "excel-xll: missing tool: $tool" >&2
        exit 1
    fi
done
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-agn-capi --target x86_64-pc-windows-gnu
x86_64-w64-mingw32-gcc -std=c11 -O2 -Wall -Wextra -Werror -shared -Icapi/include \
    excel-xll/src/xll.c excel-xll/src/core.c excel-xll/generated/dispatch.c excel-xll/generated/exports.c \
    "$target_dir/x86_64-pc-windows-gnu/release/libricemath_agn_capi.a" \
    -static -static-libgcc -lsynchronization -lws2_32 -luserenv -lbcrypt -lntdll -Wl,--kill-at -o "$out/ricemath_agn.xll"
