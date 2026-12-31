# Both float widths of the raw wasm ABI use the independent fresh points.
cargo build --offline --locked --release -p ricemath-spectral-core-wasm --target wasm32-unknown-unknown
node --test wasm/tests/raw_fresh.mjs wasm/tests/raw_surface.mjs
