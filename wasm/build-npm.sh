#!/usr/bin/env bash
# Builds wasm/js/spectral_core.wasm for the npm package @ricemath/spectral-core.
# Run from any folder. It needs the Rust target wasm32-unknown-unknown.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown -p ricemath-spectral-core-wasm
cp target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm wasm/js/spectral_core.wasm
cp NOTICE wasm/js/NOTICE
node wasm/js/test.mjs wasm/js/spectral_core.wasm
