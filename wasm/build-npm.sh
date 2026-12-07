#!/usr/bin/env bash
# Build the WebAssembly module and stage it with the licence files in wasm/js/ for `npm pack`.
# The copied files are git-ignored. Extra arguments go to cargo (for example --offline --locked).
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cargo build --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml" "$@"
target_dir=${CARGO_TARGET_DIR:-$root/target}
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_expmath_wasm.wasm" "$root/wasm/js/expmath.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
echo "staged in $root/wasm/js: expmath.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
