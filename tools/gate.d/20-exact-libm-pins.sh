step "plain calls: the same bits on x86-64 and on ARM64 (tests/plain_api.rs)"
cargo test --offline --locked $J -p ricemath-expmath --test plain_api --test edge_inputs --test properties --test api_names
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo test --offline --locked $J -p ricemath-expmath --target aarch64-unknown-linux-gnu --test plain_api
