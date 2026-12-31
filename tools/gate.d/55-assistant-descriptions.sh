# Descriptions for assistants: an entry for each Python function, true examples, a word search that finds them.
step "Assistant descriptions: self-test and check"
if have python3; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  PYRMATHSPECTRALCORE_LIB="$PWD/target/release/libricemath_spectral_core_capi.so" PYTHONPATH=python python3 tools/check_assistant.py pyrmathspectralcore --self-test
  PYRMATHSPECTRALCORE_LIB="$PWD/target/release/libricemath_spectral_core_capi.so" PYTHONPATH=python python3 tools/check_assistant.py pyrmathspectralcore
fi
