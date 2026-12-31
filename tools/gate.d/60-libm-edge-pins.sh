# The native workspace tests include these; run the same pins and laws on ARM64.
step "ARM64: plain-call pins, edge inputs, laws and API names"
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$qemu_bin -L /usr/aarch64-linux-gnu" \
    nice -n 10 cargo test --offline --locked -j 2 -p ricemath-agn --features simd \
    --target aarch64-unknown-linux-gnu --release \
    --test plain_api --test edge_inputs --test properties --test api_names
